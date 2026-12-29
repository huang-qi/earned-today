use super::*;
use crate::library::{Selection, Source};

pub(super) struct Card {
    key: String,
    revision: u64,
    night: bool,
    image: Option<crate::gfx::Texture>,
    name: String,
    caption: String,
}

impl Card {
    fn new(g: &Gfx, src: &Source, lib: &Library, night: bool) -> Self {
        let key = src.key();
        let mut card = Self {
            key: key.into(),
            revision: lib.revision,
            night,
            image: None,
            name: String::new(),
            caption: String::new(),
        };
        match src {
            Source::Builtin(choice) => {
                let i = choice.scene(night);
                let skin = &SKINS[i];
                card.name = THEMES[choice.family].roles[choice.role].name.into();
                let scene = skin.name.split(" · ").next().unwrap();
                card.caption = if lib.groups[choice.family].roles[choice.role].len() > 1 {
                    format!("内置 · {scene}")
                } else {
                    scene.into()
                };
                card.image = Some(g.scene_texture(skin.thumbnail, false, night));
            }
            Source::Package(_) => {
                let other;
                let (info, preview) = if let Some(Selection { info, preview, .. }) =
                    lib.selected.as_ref().filter(|s| s.key == key)
                {
                    (info, preview)
                } else {
                    let Ok(data) = crate::pack::card(&crate::model::appearances(), key) else {
                        card.name = "无法读取外观".into();
                        card.caption = src.label().into();
                        return card;
                    };
                    other = data;
                    (&other.0, &other.1)
                };
                card.name = info.role.name.clone();
                card.caption = format!("{} · v{}", src.label(), info.version);
                card.image = Some(g.scene_texture(preview, false, night));
            }
        }
        card
    }

    fn draw(&self, g: &mut Gfx, r: Rect, columns: usize, selected: bool) {
        let (x, y, w) = (r.x, r.y, r.w);
        let color = if selected { TEAL } else { DARK };
        g.shape(r, 12., if selected { TEAL } else { 0xdddcd4 });
        let pad = if selected { 2. } else { 1. };
        g.shape(
            rect(x + pad, y + pad, w - 2. * pad, r.h - 2. * pad),
            11.,
            if selected { 0xeaf6ed } else { 0xffffff },
        );
        let size = match columns {
            1 => 183.,
            2 => 126.,
            _ => 106.,
        };
        let left = if columns == 1 {
            x + 13.
        } else {
            x + (w - size) / 2.
        };
        if let Some(tex) = &self.image {
            g.image(tex, None, rect(left, y + 7., size, size * 152. / 296.));
        }
        if columns == 1 {
            g.fit(x + 207., y + 49., &self.name, 17, color, w - 220.);
            g.fit(x + 207., y + 72., &self.caption, 12, GRAY, w - 220.);
        } else {
            let top = y + if columns == 2 { 73. } else { 62. };
            g.center(rect(x + 4., top, w - 8., 21.), &self.name, 14, color);
            g.center(
                rect(x + 4., top + 20., w - 8., 16.),
                &self.caption,
                11,
                GRAY,
            );
        }
        if selected {
            let cx = x + w - 16.;
            g.dot(cx, y + 16., 9., TEAL);
            g.icon(Icon::Check, cx, y + 16., 0xffffff);
        }
    }
}

impl Settings {
    pub(super) fn owned(&mut self, g: &mut Gfx, night: bool) {
        let pos = self.library.pos;
        self.theme_field(g, &self.library.theme_label(pos.family), 366.);
        let count = self.library.groups[pos.family].roles.len();
        let pages = count.div_ceil(ROLES_PER_PAGE);
        let page = pos.role / ROLES_PER_PAGE;
        if pages == 1 {
            g.text(23., 197., "角色", 14, DARK);
            if let Some(s) = &self.library.selected {
                g.fit(62., 196., &s.info.author, 12, GRAY, 94.);
            }
        } else {
            g.center(
                rect(53., 175., 68., 30.),
                &format!("{} / {pages}", page + 1),
                13,
                GRAY,
            );
            for (x, symbol, to) in [
                (22., "<", (page + pages - 1) % pages),
                (122., ">", (page + 1) % pages),
            ] {
                self.button(
                    g,
                    rect(x, 175., 30., 28.),
                    symbol,
                    false,
                    Cmd::Role(to * ROLES_PER_PAGE),
                );
            }
        }
        let several = self.library.groups[pos.family].roles[pos.role].len() > 1;
        let package = self.library.builtin().is_none();
        if several {
            self.button(
                g,
                rect(163., 175., 85., 28.),
                "切换来源",
                false,
                Cmd::Library(Action::NextSource),
            );
        }
        if package {
            if self.library.previous {
                self.button(
                    g,
                    rect(255., 175., 54., 28.),
                    "回退",
                    false,
                    Cmd::Library(Action::Rollback),
                );
            }
            self.button(
                g,
                rect(315., 175., 73., 28.),
                if self.library.confirm {
                    "确认移除"
                } else {
                    "移除"
                },
                false,
                Cmd::Library(Action::Remove),
            );
        } else if !several {
            let schedule = "自动切换  ·  06:00 日间 / 18:00 夜间";
            let width = g.width(schedule, 12);
            g.text(387. - width, 197., schedule, 12, GRAY);
        }
        let start = page * ROLES_PER_PAGE;
        let columns = (count - start).min(ROLES_PER_PAGE);
        let w = 375. / columns as f32 - 9.;
        for (col, slot) in self.thumbnail.iter_mut().enumerate() {
            if col >= columns {
                *slot = None;
                continue;
            }
            let i = start + col;
            let selected = pos.role == i;
            let copies = &self.library.groups[pos.family].roles[i];
            let source = if selected {
                &copies[pos.copy]
            } else {
                copies
                    .iter()
                    .find(|s| s.key() == self.prefs.skin)
                    .unwrap_or(&copies[0])
            };
            let r = rect(22. + col as f32 * (w + 9.), 208., w, 110.);
            self.buttons.push((r, Cmd::Role(i)));
            if slot.as_ref().is_none_or(|v| {
                v.key != source.key() || v.night != night || v.revision != self.library.revision
            }) {
                *slot = Some(Card::new(g, source, &self.library, night));
            }
            slot.as_ref().unwrap().draw(g, r, columns, selected);
        }
    }
}
