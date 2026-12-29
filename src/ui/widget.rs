//! Shared shell. The animation atlas remains in its original 296 x 152 space.
use crate::{
    gfx::{rect, Gfx, Icon},
    model::{grouped, Prefs, Reading},
    physics::Treasure,
    theme::Art,
};

pub const HIT_Y: f32 = 253.;
pub const ROW: f32 = 362.;
pub const WELL_Y: f32 = 390.;
pub const WELL_X: f32 = 26.;
pub const SCALE: f32 = (320. - 2. * WELL_X) / crate::physics::W;
pub const LAND: (f32, f32) = (
    WELL_X + crate::physics::ENTRY_X * SCALE,
    WELL_Y + 7. * SCALE,
);
pub fn pile_x(x: f32) -> f32 {
    ((x - WELL_X) / SCALE).clamp(0., crate::physics::W)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Play,
    Privacy,
    Mini,
    Settings,
    Pay,
    Items,
    Album,
    Pile,
}
pub fn hit(x: f32, y: f32) -> Hit {
    use Hit::*;
    if y < 181. {
        Play
    } else if y < 225. && x >= 211. {
        if x < 241. {
            Privacy
        } else if x < 271. {
            Mini
        } else {
            Settings
        }
    } else if y < ROW - 22. {
        Pay
    } else if y < ROW + 22. {
        if x < 194. {
            Items
        } else if x < 242. {
            Play
        } else {
            Album
        }
    } else {
        Pile
    }
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |s: u32| {
        ((((a >> s) & 255) as f32 * (1. - t) + ((b >> s) & 255) as f32 * t).round() as u32) << s
    };
    channel(0) | channel(8) | channel(16)
}
pub fn palette(art: &Art) -> [u32; 7] {
    let [_, _, _, accent, tint, _, _] = art.colors();
    if art.night {
        [
            0x192731, 0xfff9eb, 0xb5c5ca, 0x8ad6c7, 0x273e48, 0x3c4c54, 0x273a42,
        ]
    } else {
        let strong = if (accent >> 16) + ((accent >> 8) & 255) + (accent & 255) > 430 {
            0x226a61
        } else {
            accent
        };
        [
            0xfcfbf7,
            0x172526,
            0x586562,
            strong,
            mix(tint, 0xe5f2e9, 0.76),
            0xe3e5df,
            0xd6e8e1,
        ]
    }
}

pub fn widget(
    g: &mut Gfx,
    art: &Art,
    cfg: &Prefs,
    v: &Reading,
    treasure: &Treasure,
    now: f64,
    feedback: &mut crate::effects::Feedback,
    album: &crate::album::Album,
    hover: Option<&str>,
) {
    let [paper, ink, muted, accent, tint, track, well] = palette(art);
    if cfg.mini {
        g.shape(rect(5., 6., 252., 56.), 28., paper);
        g.image(&art.avatar, None, rect(10., 10., 48., 48.));
        let s = if cfg.demo {
            "点击设置工资".into()
        } else if cfg.private {
            "¥ ••••••".into()
        } else {
            let mut value = format!("¥ {}.{:02}", grouped(v.units / 10000), v.units / 100 % 100);
            if cfg.detail {
                value.push_str(&format!("{:02}", v.units % 100))
            }
            value
        };
        g.fit(64., 41., &s, 19, ink, 132.);
        g.icon(
            if cfg.private { Icon::Hidden } else { Icon::Eye },
            209.,
            34.,
            muted,
        );
        g.icon(Icon::Expand, 239., 34., muted);
        return;
    }
    g.backdrop((art.index, art.night), |g| {
        g.shape(rect(1., 1., 318., 490.), 20., paper);
        let sky = if art.night {
            0x273d56
        } else {
            mix(tint, 0xc9dfd6, 0.45)
        };
        g.shape(rect(1., 1., 318., 177.), 20., sky);
        for i in 0..78 {
            let y = 22. + i as f32 * 2.;
            g.shape(rect(1., y, 318., 2.), 0., mix(sky, paper, i as f32 / 77.));
        }
        g.shape(rect(22., 339., 276., 1.), 0., track);
        g.shape(rect(21., 385., 278., 92.), 13., track);
        let start = mix(well, paper, 0.72);
        g.shape(rect(22., 386., 276., 90.), 12., start);
        g.shape(rect(22., 448., 276., 28.), 12., well);
        for i in 0..32 {
            g.shape(
                rect(22., 398. + 2. * i as f32, 276., 2.),
                0.,
                mix(start, well, i as f32 / 31.),
            );
        }
        for (w, h) in [(80., 10.), (43., 5.)] {
            for i in 0..54 {
                let a = std::f32::consts::TAU * i as f32 / 54.;
                g.translucent(
                    rect(234. + w * 0.5 * a.cos(), 412. + h * 0.5 * a.sin(), 1.7, 0.9),
                    0.45,
                    0xffffff,
                    if art.night { 38 } else { 146 },
                );
            }
        }
    });
    let t = if cfg.private || cfg.reduced {
        0.
    } else {
        art.clock(now)
    };
    let age = if cfg.private || cfg.reduced {
        f32::INFINITY
    } else {
        (now - treasure.start) as f32
    };
    #[cfg(target_os = "macos")]
    let separate = g.canvas.split;
    #[cfg(not(target_os = "macos"))]
    let separate = false;
    if !separate {
        art.draw(g, t, age, v, treasure, cfg)
    }
    g.text(
        22.,
        211.,
        if cfg.demo {
            "示例工资"
        } else {
            "今天已赚"
        },
        14,
        ink,
    );
    g.icon(
        if cfg.private { Icon::Hidden } else { Icon::Eye },
        226.,
        205.,
        muted,
    );
    g.icon(Icon::Shrink, 256., 205., muted);
    g.icon(Icon::Gear, 286., 205., muted);
    if cfg.demo && !cfg.private {
        g.fit(22., 301., "点击金额设置工资，开始收获  ›", 14, accent, 270.);
    } else {
        let mut line = hover.unwrap_or(&v.hint);
        if !cfg.private && hover.is_none() && treasure.preview {
            line = "试玩不计入收入"
        }
        g.fit(
            22.,
            303.,
            line,
            13,
            if hover.is_some() { accent } else { muted },
            212.,
        );
        let pct = format!("{}%", (v.progress * 100.) as u32);
        g.text(298. - g.width(&pct, 13), 303., &pct, 13, muted);
    }
    g.shape(rect(22., 316., 276., 4.), 2., track);
    if v.progress > 0. {
        g.shape(
            rect(22., 316., (276. * v.progress as f32).max(4.), 4.),
            2.,
            accent,
        )
    }
    art.tray(g, v, treasure, cfg.private, age);
    if !cfg.private && !cfg.reduced {
        g.center(rect(192., ROW - 14., 48., 28.), "投一枚", 12, accent);
    }
    if album.gift_button(cfg) {
        g.shape(rect(242., ROW - 13., 57., 26.), 8., 0xffdf9a);
        g.center(rect(242., ROW - 13., 57., 26.), "开工礼物", 12, 0x634113);
    } else {
        let label = album.label(cfg.private);
        if matches!(label.as_str(), "存档异常" | "新卡入藏") {
            g.center(rect(241., ROW - 14., 60., 28.), &label, 12, accent)
        } else {
            g.icon(Icon::Book, 258., ROW, ink);
            g.text(271., ROW + 5., "图鉴", 13, ink);
        }
    }
    feedback.draw(g, art, cfg, v, treasure, now);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contact_and_hit_regions_agree() {
        assert_eq!(hit(226., 205.), Hit::Privacy);
        assert_eq!(hit(256., 205.), Hit::Mini);
        assert_eq!(hit(286., 205.), Hit::Settings);
        assert_eq!(hit(224., ROW), Hit::Play);
        assert_eq!(hit(267., ROW), Hit::Album);
        assert_eq!(hit(LAND.0, LAND.1), Hit::Pile);
        assert!((pile_x(LAND.0) - crate::physics::ENTRY_X).abs() < 0.01);
    }
}
