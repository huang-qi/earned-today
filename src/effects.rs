//! Shared by built-in and imported roles. Never writes to the earnings model.
mod tone;
use crate::ui::widget::{palette, HIT_Y, LAND};
use crate::{
    gfx::{rect, Color, Gfx},
    model::{grouped, Prefs, Reading},
    physics::Treasure,
    theme::Art,
};
use serde::{de::Error, Deserialize, Deserializer};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    #[default]
    Arcade,
    Soft,
    Mechanical,
    Pixel,
    Minimal,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Effects {
    pub preset: Preset,
    #[serde(deserialize_with = "accent")]
    accent: Option<Color>,
    #[serde(deserialize_with = "intensity")]
    intensity: f32,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            preset: Preset::default(),
            accent: None,
            intensity: 0.75,
        }
    }
}
fn accent<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    let s = String::deserialize(d)?;
    let hex = s
        .strip_prefix('#')
        .filter(|x| x.len() == 6 && x.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| D::Error::custom("expected #RRGGBB"))?;
    u32::from_str_radix(hex, 16)
        .map(Some)
        .map_err(D::Error::custom)
}
fn intensity<'de, D: Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
    let n = f64::deserialize(d)?;
    if !(0.0..=1.0).contains(&n) {
        return Err(D::Error::custom("intensity outside 0..1"));
    }
    Ok(n as f32)
}

#[derive(Default)]
pub struct Feedback {
    roll: Option<(u64, f64)>,
    last_hit: Option<f64>,
    tone: Option<tone::Chime>,
}

impl Feedback {
    // Smallest two decimal places stay live. Roll only the digits that changed
    // in the primary display, and never replay missed earnings after a pause.
    pub fn sample(&mut self, before: u64, after: u64, now: f64, continuous: bool) {
        self.roll = (continuous && after / 100 > before / 100).then_some((before / 100, now));
    }
    pub fn rolling(&self) -> bool {
        self.roll.is_some()
    }

    pub fn draw(
        &mut self,
        g: &mut Gfx,
        art: &Art,
        cfg: &Prefs,
        v: &Reading,
        treasure: &Treasure,
        now: f64,
    ) {
        let [paper, ink, muted, accent, _, _, _] = palette(art);
        let style = art.effects();
        let power = if cfg.reduced || cfg.private || cfg.mini {
            0.
        } else {
            style.intensity
        };
        if power == 0. || !cfg.chime {
            self.tone = None;
        }
        if power == 0. {
            self.roll = None;
        }
        g.text(21., 270., "¥", 28, ink);
        if cfg.private {
            g.text(53., 269., "••••••", 31, ink);
            return;
        }
        let land = treasure.landing as f32;
        let launch = (land - 0.56).max(0.);
        let age = (now - treasure.start) as f32;
        let u = (age - launch) / (land - launch);
        let hit = (age - launch) - (land - launch) * 0.50;
        let gain = power * (1. + 0.12 * treasure.carry as f32).min(1.35);
        let shine = style.accent.unwrap_or(accent);
        let preset = style.preset;
        let pulse = if (0.0..0.36).contains(&hit) {
            preset.pulse(hit / 0.36) * gain
        } else {
            0.
        };
        let digits = format!("{}.{:02}", grouped(v.units / 10000), v.units / 100 % 100);
        let mut size = 46;
        while size > 9 && g.width(&digits, size) > if cfg.detail { 188. } else { 231. } {
            size -= 1;
        }
        let baseline = 270. - pulse * 2.;

        let main_size = size;

        let mut x = 47.;
        let mut pos = digits.bytes().filter(u8::is_ascii_digit).count();
        let mut moving = false;
        let sweep = 47. + g.width(&digits, size) * (1. - hit / 0.36);
        let flash = power > 0. && preset != Preset::Minimal && (0.0..0.36).contains(&hit);
        for c in digits.chars() {
            let size = if pos <= 2 {
                (main_size as f32 * 0.76) as u16
            } else {
                main_size
            };
            let big = (size as f32 * (1. + 0.065 * pulse)).round() as u16;
            let slot = g.width("0", size);
            let shift = (slot - g.width("0", big)) * 0.5;
            let mut buf = [0; 4];
            let text = c.encode_utf8(&mut buf);
            if !c.is_ascii_digit() {
                x = g.text(x, baseline, text, size, ink);
                continue;
            }
            pos -= 1;
            let turn = self
                .roll
                .and_then(|(old, start)| digit_turn(old, c, pos, (now - start) as f32));
            if let Some((from, progress)) = turn {
                let f = preset.ease(progress);
                moving = true;
                let h = big as f32 * 0.91;
                g.clip(Some(rect(x, baseline - h + 2., slot + 1., h)));
                g.text(
                    x + shift,
                    baseline - f * h,
                    from.encode_utf8(&mut [0; 4]),
                    big,
                    ink,
                );
                g.text(x + shift, baseline + (1. - f) * h, text, big, ink);
                g.clip(None);
                // Feather the two edges of this wheel, keeping the center sharp.
                for i in 0..3 {
                    let alpha = [190, 108, 42][i];
                    let step = i as f32;
                    for top in [baseline - h + 2. + step, baseline + 1. - step] {
                        g.translucent(rect(x, top, slot, 1.), 0., paper, alpha);
                    }
                }
            } else {
                g.text(x + shift, baseline, text, big, ink);
                if flash && (sweep - x).abs() < slot + 8. {
                    let w = 14. * power;
                    g.clip(Some(rect(sweep - w * 0.5, 222., w, 54.)));
                    g.text(x + shift, baseline, text, big, shine);
                    g.clip(None);
                }
            }
            x += slot;
        }
        if !moving {
            self.roll = None;
        }
        let end = if cfg.detail {
            g.text(
                x + 2.,
                baseline,
                &format!("{:02}", v.units % 100),
                20,
                muted,
            )
        } else {
            x
        };
        if power == 0. {
            return;
        }
        let target = (end + 8.).min(277.);
        if treasure.dropping && (0.0..1.0).contains(&u) {
            let (cx, cy) = flight(art.release_point(), target, u);
            let h = 24. - 10. * u;
            art.reward(
                g,
                0,
                cx.clamp(13., 307.),
                cy.max(13.),
                h * (0.35 + 0.65 * (4. * PI * u).cos().abs()),
                h,
            );
        }
        if (0.0..0.36).contains(&hit) {
            if self.last_hit != Some(treasure.start) {
                self.last_hit = Some(treasure.start);
                if cfg.chime && hit < 0.12 {
                    if self.tone.is_none() {
                        self.tone = tone::Chime::open();
                    }
                    if let Some(tone) = &self.tone {
                        tone.play(preset, gain);
                    }
                }
            }
            preset.burst(g, target, hit / 0.36, shine, gain);
        }
    }
}

// Position zero is the cent. Leading digits slide in from a blank slot.
fn digit_turn(prev: u64, c: char, pos: usize, elapsed: f32) -> Option<(char, f32)> {
    let div = 10_u64.pow(pos as u32);
    let old = if pos > 2 && prev < div {
        ' '
    } else {
        char::from(b'0' + (prev / div % 10) as u8)
    };
    let dt = elapsed - pos.min(4) as f32 * 0.018;
    (old != c && dt < 0.135).then_some((old, (dt / 0.135).max(0.)))
}

fn flight((x, y): (f32, f32), target: f32, u: f32) -> (f32, f32) {
    // Pass the controls at the right edge, then strike the trailing digits.
    if u < 0.32 {
        let t = u / 0.32;
        (x + (306. - x) * t * (2. - t), y + (HIT_Y - 19. - y) * t * t)
    } else if u < 0.5 {
        let t = (u - 0.32) / 0.18;
        (306. + (target - 306.) * t * t, HIT_Y - 19. + 19. * t)
    } else {
        let t = 2. * u - 1.;
        // Curve around the progress text without leaving the card.
        let x = if t < 0.40 {
            302. - (302. - target) * (1. - t / 0.40).powi(2)
        } else {
            302. - (302. - LAND.0) * ((t - 0.40) / 0.60).powi(2)
        };
        (x, HIT_Y + (LAND.1 - HIT_Y) * t)
    }
}

impl Preset {
    fn ease(self, t: f32) -> f32 {
        match self {
            Self::Arcade => 1. - (1. - t).powi(3),
            Self::Mechanical => (t * 1.18).min(1.),
            Self::Pixel => (t * 4.).floor() / 4.,
            Self::Soft | Self::Minimal => t * t * (3. - 2. * t),
        }
    }

    fn pulse(self, t: f32) -> f32 {
        match self {
            Self::Arcade => (2.5 * PI * t - 0.6).sin() * (1. - t).powi(2) * 1.6,
            Self::Soft => (PI * t).sin() * 0.55,
            Self::Mechanical => (4. * PI * t).sin() * (1. - t).powi(3),
            Self::Pixel => {
                if t < 0.30 {
                    1.
                } else if t < 0.50 {
                    -0.3
                } else {
                    0.
                }
            }
            Self::Minimal => 0.,
        }
    }

    fn burst(self, g: &Gfx, x: f32, t: f32, c: Color, gain: f32) {
        let count = match self {
            Self::Arcade => 6,
            Self::Soft => 4,
            Self::Mechanical => 3,
            Self::Pixel => 5,
            Self::Minimal => return,
        };
        let alpha = (220. * (1. - t) * gain) as u8;
        let radius = (1. - (1. - t).powi(3)) * 19. + 4.;
        for i in 0..count {
            let a = (i as f32 / (count - 1) as f32 - 0.50) * PI;
            let (mut dx, mut dy) = (x + radius * a.cos(), HIT_Y + radius * a.sin());
            let r = if self == Self::Soft { 2. } else { 1.5 };
            if self == Self::Pixel {
                dx = (dx / 3.).round() * 3.;
                dy = (dy / 3.).round() * 3.;
            }
            let rounded = if self == Self::Pixel { 0. } else { r };
            g.translucent(rect(dx - r, dy - r, 2. * r, 2. * r), rounded, c, alpha);
            if self == Self::Arcade && i % 2 == 0 {
                g.translucent(rect(dx - 0.5, dy - 4., 1., 8.), 0., c, alpha);
                g.translucent(rect(dx - 4., dy - 0.5, 8., 1.), 0., c, alpha);
            }
        }
    }
}

impl From<Preset> for Effects {
    fn from(preset: Preset) -> Self {
        Self {
            preset,
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_defaults_and_limits() {
        let json = include_str!("../examples/rabbit/manifest.json");
        let mut data: serde_json::Value = serde_json::from_str(json).unwrap();
        data.as_object_mut().unwrap().remove("effects");
        let old = serde_json::from_value::<crate::pack::Manifest>(data.clone()).unwrap();
        assert_eq!(old.effects.preset, Preset::Arcade);
        let partial: Effects = serde_json::from_str(r#"{"preset":"pixel"}"#).unwrap();
        assert_eq!(partial.preset, Preset::Pixel);
        assert_eq!(partial.intensity, 0.75);
        assert!(partial.accent.is_none());
        for p in ["arcade", "soft", "mechanical", "pixel", "minimal"] {
            data["effects"] = serde_json::json!({"preset":p, "accent":"#FFD56A","intensity":0.7});
            let e = serde_json::from_value::<crate::pack::Manifest>(data.clone())
                .unwrap()
                .effects;
            assert_eq!(e.accent, Some(0xffd56a));
            assert_eq!(e.intensity, 0.7);
            assert_eq!(e.preset.ease(0.), 0.);
            assert_eq!(e.preset.ease(1.), 1.);
        }
        for bad in [
            r##"{"accent":"#ffa"}"##,
            r#"{"preset":"custom"}"#,
            r#"{"intensity":1.1}"#,
            r#"{"script":"x"}"#,
        ] {
            assert!(serde_json::from_str::<Effects>(bad).is_err());
        }
    }

    #[test]
    fn roll_carry_and_restart() {
        let mut feedback = Feedback::default();
        feedback.sample(999999, 1000000, 4., true);
        assert!(feedback.rolling());
        assert_eq!(digit_turn(9999, '1', 4, 0.01), Some((' ', 0.)));
        assert_eq!(digit_turn(9999, '0', 0, 0.).unwrap().0, '9');
        assert!(digit_turn(9999, '0', 0, 0.04).unwrap().1 > 0.);
        assert!(digit_turn(9999, '0', 3, 0.04).unwrap().1 == 0.);
        assert!(digit_turn(9999, '0', 3, 0.22).is_none());
        for (a, b, run) in [(30000, 0, true), (1, 8000, false), (105, 115, true)] {
            feedback.sample(a, b, 5., run);
            assert!(!feedback.rolling());
        }
    }

    #[test]
    fn coin_passes_controls_and_hits_amount_before_tray() {
        let start = (218., 88.);
        assert_eq!(flight(start, 180., 0.), start);
        let (x, y) = flight(start, 180., 0.30);
        assert!(x > 289. && (180.0..HIT_Y).contains(&y));
        assert_eq!(flight(start, 180., 0.5), (180., HIT_Y));
        let (x, y) = flight(start, 180., 1.);
        assert!((x - LAND.0).abs() < 0.001 && (y - LAND.1).abs() < 0.001);
    }
}
