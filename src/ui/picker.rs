//! Keep navigation separate from the choice that Save will apply.
use super::{rect, Action, Cmd, Gfx, Icon, Page, Settings, DARK, GRAY, TEAL};

const ROWS: usize = 8;
struct Row {
    label: Option<String>,
    count: usize,
    cmd: Cmd,
}

pub(super) struct Picker {
    rows: Vec<Row>,
    current: usize,
    cursor: usize,
}

impl Picker {
    fn new(form: &Settings) -> Self {
        let lib = &form.library;
        let mut current = lib.pos.family;
        let rows = if lib.page == Page::Mine {
            lib.groups
                .iter()
                .enumerate()
                .map(|(i, theme)| Row {
                    label: None,
                    count: theme.roles.len(),
                    cmd: Cmd::Family(i),
                })
                .collect()
        } else {
            lib.themes()
                .into_iter()
                .enumerate()
                .map(|(i, group)| {
                    if group.contains(&lib.cursor) {
                        current = i;
                    }
                    Row {
                        label: Some(lib.remote[group.start].theme.name.clone()),
                        count: group.len(),
                        cmd: Cmd::Library(Action::Browse(group.start)),
                    }
                })
                .collect()
        };
        Self {
            rows,
            current,
            cursor: current,
        }
    }

    fn shift(&mut self, step: i32) {
        self.cursor = self
            .cursor
            .saturating_add_signed(step as isize)
            .min(self.rows.len() - 1);
    }

    fn select(&self) -> Cmd {
        if self.cursor == self.current {
            Cmd::Dismiss
        } else {
            self.rows[self.cursor].cmd
        }
    }
}

impl Settings {
    pub fn picking(&self) -> bool {
        self.picker.is_some()
    }

    pub fn picker_key(&mut self, step: i32) {
        if let Some(picker) = self.picker.as_mut() {
            if step == 0 {
                let cmd = picker.select();
                self.apply(cmd);
            } else {
                picker.shift(step);
            }
        }
    }

    pub(super) fn open_picker(&mut self) {
        let picker = Picker::new(self);
        if !picker.rows.is_empty() && !self.library.busy() {
            self.picker = Some(picker);
        }
    }

    pub(super) fn theme_field(&mut self, g: &mut Gfx, label: &str, width: f32) {
        let x = 22.;
        let r = rect(x, 138., width, 33.);
        self.buttons.push((r, Cmd::Themes));
        g.shape(r, 9., if self.picking() { TEAL } else { 0xdeddd3 });
        g.shape(rect(x + 1., 139., width - 2., 31.), 8., 0xffffff);
        g.text(34., 160., "主题", 13, GRAY);
        g.fit(74., 160., label, 15, DARK, width - 86.);
        let cx = x + width - 18.;
        g.icon(Icon::Chevron(self.picking()), cx, 155., TEAL);
    }

    pub(super) fn draw_picker(&mut self, g: &mut Gfx) {
        let Some(picker) = &mut self.picker else {
            return;
        };
        self.buttons.clear();
        let page = picker.cursor / ROWS;
        let pages = picker.rows.len().div_ceil(ROWS);
        let first = page * ROWS;
        let h = if pages > 1 {
            ROWS as f32 * 30. + 48.
        } else {
            picker.rows.len() as f32 * 30. + 10.
        };
        g.translucent(rect(18., 173., 374., h + 7.), 15., 0x223b35, 28);
        g.shape(rect(22., 174., 366., h), 12., 0xccd9cf);
        g.shape(rect(23., 175., 364., h - 2.), 11., 0xffffff);
        for (i, row) in picker.rows.iter_mut().enumerate().skip(first).take(ROWS) {
            let y = 179. + (i - first) as f32 * 30.;
            let r = rect(27., y, 356., 30.);
            self.buttons.push((
                r,
                if i == picker.current {
                    Cmd::Dismiss
                } else {
                    row.cmd
                },
            ));
            if i == picker.cursor {
                g.shape(r, 8., 0xe6f4ed);
            }
            if i == picker.current {
                g.icon(Icon::Check, 43., y + 15., TEAL);
            }
            let label = row.label.get_or_insert_with(|| self.library.theme_label(i));
            g.fit(
                60.,
                y + 20.,
                label,
                14,
                if i == picker.current { TEAL } else { DARK },
                227.,
            );
            g.center(
                rect(291., y, 90., 30.),
                &format!("{} 个角色", row.count),
                12,
                GRAY,
            );
        }
        if pages > 1 {
            g.center(
                rect(144., 423., 122., 29.),
                &format!("{} / {pages}", page + 1),
                13,
                GRAY,
            );
            if page > 0 {
                self.button(
                    g,
                    rect(32., 423., 101., 29.),
                    "上一页",
                    false,
                    Cmd::ScrollThemes(-(ROWS as i32)),
                );
            }
            if page + 1 < pages {
                self.button(
                    g,
                    rect(277., 423., 101., 29.),
                    "下一页",
                    false,
                    Cmd::ScrollThemes(ROWS as i32),
                );
            }
        }
        self.buttons.push((rect(0., 0., 410., 476.), Cmd::Dismiss));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selecting_and_dismissing_never_changes_pay() {
        let mut form = Settings::new(&Default::default(), 0);
        let before = form.parse().unwrap();
        form.apply(Cmd::Themes);
        form.picker_key(1);
        form.apply(Cmd::Dismiss);
        assert!(!form.picking());
        assert_eq!(form.parse().unwrap().skin, before.skin);
        form.apply(Cmd::Themes);
        form.picker_key(999);
        form.picker_key(0);
        assert!(!form.picking());
        assert_eq!(form.library.pos.family, form.library.groups.len() - 1);
        assert_eq!(form.parse().unwrap().plan, before.plan);
    }

    #[test]
    fn large_libraries_group_roles_and_reach_the_last_page() {
        let mut form = Settings::new(&Default::default(), 0);
        let n = crate::theme::THEMES.len();
        form.library.groups = crate::library::owned::groups(
            (0..500)
                .map(|i| format!("local:theme{:03}:role{i}", i / 2))
                .collect(),
        );
        form.library.pos.family = n + 19;
        let mut picker = Picker::new(&form);
        assert_eq!(picker.current, n + 19);
        assert_eq!(picker.rows.len(), n + 250);
        assert_eq!(picker.rows[n + 19].count, 2);
        picker.shift(999);
        assert!(matches!(picker.select(), Cmd::Family(i) if i==n+249));
        picker.shift(-999);
        assert!(matches!(picker.select(), Cmd::Family(0)));
    }
}
