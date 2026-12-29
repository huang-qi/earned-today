//! Draw built-in scenes, imported animations and the collection tray.
use super::{Art, THEMES};
use crate::{
    gfx::{rect, Gfx},
    model::{grouped, Prefs, Reading},
    physics::Treasure,
};
use std::f32::consts::PI;

impl Art {
    pub fn draw(
        &self,
        g: &mut Gfx,
        t: f32,
        age: f32,
        v: &Reading,
        treasure: &Treasure,
        prefs: &Prefs,
    ) {
        let t = if prefs.private || prefs.reduced {
            0.
        } else {
            t
        };
        let family = self.choice.family;
        if let Some(custom) = &self.custom {
            let frame = custom
                .pack
                .manifest
                .animation(t, age, v.active(), treasure.show_bonus());
            g.image(self.scene(g), Some(frame), rect(12., 9., 296., 152.));
        } else if family == 0 {
            let frame = if age < 1.05 {
                160 + (age * 30.) as usize
            } else if !v.active() {
                192 + (t * 4.) as usize % 16
            } else {
                (t * 20.) as usize % 160
            };
            g.image(
                self.scene(g),
                Some(rect(
                    (frame % 16) as f32 * 148.,
                    (frame / 16) as f32 * 76.,
                    148.,
                    76.,
                )),
                rect(12., 9., 296., 152.),
            );
        } else {
            let n = if age < 0.40 {
                2.
            } else if !v.active() {
                1.
            } else {
                0.
            };
            g.image(
                self.scene(g),
                Some(rect(0., 304. * n, 592., 304.)),
                rect(12., 9., 296., 152.),
            );
            if n == 1. {
                let color = if self.night { 0xfff5cc } else { 0x446f68 };
                for i in 0..3 {
                    let u = (t / 2.6 + i as f32 / 3.) % 1.;
                    g.text(
                        147. + u * 29.,
                        52. - u * 36.,
                        "z",
                        11 + (u * 5.) as u16,
                        color,
                    );
                }
            } else if n == 2. {
                g.text(145., 36. - 40. * age, "♥", 20, 0xff644c);
            } else {
                let u = (t / 2.) % 1.;
                for i in 0..32 {
                    let a = i as f32 * PI / 16.;
                    g.translucent(
                        rect(
                            217. + (9. + 25. * u) * a.cos(),
                            102. + (3. + 7. * u) * a.sin(),
                            2.,
                            1.,
                        ),
                        0.5,
                        0xffffff,
                        ((1. - u) * 175.) as u8,
                    );
                }
                for (i, (x, y)) in [(175., 119.), (242., 123.), (266., 94.)]
                    .into_iter()
                    .enumerate()
                {
                    let r = 2.4 + 2.3 * (t * 3. + i as f32 * 2.).sin();
                    g.line(x - r, y, x + r, y, 1.4, 0xfff9cd);
                    g.line(x, y - r, x, y + r, 1.4, 0xfff9cd);
                }
            }
        }
    }
    pub fn tray(&self, g: &mut Gfx, v: &Reading, treasure: &Treasure, private: bool, age: f32) {
        let family = self.choice.family;
        let theme = &THEMES[family];
        let manifest = self.custom.as_ref().map(|c| &c.pack.manifest);
        use crate::ui::widget::{palette, ROW, SCALE, WELL_X, WELL_Y};
        let item = |k: usize| manifest.map_or(theme.items[k], |m| m.loot.levels[k].as_str());
        let [_, ink, muted, accent, _, _, _] = palette(self);
        if private {
            g.text(22., ROW + 5., "已隐藏收获", 13, muted);
            return;
        }
        let status = if treasure.preview {
            String::new()
        } else if age >= treasure.landing as f32
            && age < treasure.landing as f32 + 1.1
            && treasure.carry > 0
        {
            format!(
                "{}{}",
                if treasure.carry == 4 {
                    "存入"
                } else {
                    "合成"
                },
                item(treasure.carry)
            )
        } else if v.loot.total >= 10000 {
            format!("{} × {}", item(4), grouped(v.loot.total / 10000))
        } else if let Some(left) = v.next_seconds {
            if left < 60 {
                format!("下一枚 {left} 秒")
            } else {
                format!("下一枚 {}:{:02}", left / 60, left % 60)
            }
        } else {
            v.badge().unwrap_or(theme.bag).to_string()
        };
        g.fit(92., 210., &status, 12, muted, 111.);
        for i in 0..4 {
            let x = 32. + 43. * i as f32;
            self.reward(g, i, x, ROW, 21., 21.);
            g.text(x + 13., ROW + 5., &v.loot.digit(i).to_string(), 13, ink);
        }
        if treasure.pile.bodies.is_empty() {
            g.center(
                rect(28., WELL_Y, 264., 82.),
                if v.loot.total >= 10000 {
                    "已存入五级收藏"
                } else {
                    "点角色试玩"
                },
                12,
                accent,
            );
        }
        g.clip(Some(rect(23., 386., 274., 90.)));
        for b in &treasure.pile.bodies {
            let size = b.r * 2.1 * SCALE;
            self.reward(
                g,
                b.kind,
                WELL_X + b.x * SCALE,
                WELL_Y + b.y * SCALE,
                size,
                size,
            )
        }
        g.clip(None);
    }
}
