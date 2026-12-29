//! Settings draft, editing, command handling and shared controls.
pub mod menu;
mod owned;
mod panel;
mod picker;
mod preview;
pub(crate) mod widget;

use crate::{
    gfx::{rect, Gfx, Icon, Rect},
    library::{Action, Library, Page},
    model::{amount, hm, time_field, Prefs},
    theme::{Art, SKINS, THEMES},
};
pub use widget::widget;

pub const FULL: (i32, i32) = (320, 492);
pub const MINI: (i32, i32) = (262, 66);
pub const FORM_X: f32 = 500.;
pub const PANEL: (i32, i32) = (910, 492);

#[derive(Clone, Copy, PartialEq)]
pub enum Cmd {
    Tab(usize),
    Import,
    Submit,
    Themes,
    Dismiss,
    ScrollThemes(i32),
    Library(Action),
    Period,
    Mode(bool),
    Day(u8),
    Edit(usize),
    Lunch,
    Family(usize),
    Role(usize),
    Bonus(u8),
    Pin,
    Privacy,
    Detail,
    Album,
    Coin(u64),
    Reduced,
    Chime,
    Cancel,
    Save,
}
const DARK: u32 = 0x1e2a32;
const GRAY: u32 = 0x686a61;
const TEAL: u32 = 0x246765;
const BONUS_START: f32 = 172.;
const BONUS_WIDTH: f32 = 172.;
const BONUS_Y: f32 = 366.;
const ROLES_PER_PAGE: usize = 3;

pub struct Settings {
    pub library: Library,
    preview: preview::Preview,
    picker: Option<picker::Picker>,
    thumbnail: [Option<owned::Card>; ROLES_PER_PAGE],
    prefs: Prefs,
    tab: usize,
    inputs: [String; 5],
    pub focus: Option<usize>,
    selected: bool,
    buttons: Vec<(Rect, Cmd)>,
    confirm_discard: bool,
    pub error: &'static str,
}
impl Settings {
    pub fn new(p: &Prefs, tab: usize) -> Self {
        let s = &p.plan;
        let inputs = [
            if p.demo {
                String::new()
            } else {
                s.amount.to_string()
            },
            hm(s.start),
            hm(s.end),
            hm(s.pause),
            hm(s.resume),
        ];
        Self {
            library: Library::new(&p.skin),
            preview: preview::Preview::default(),
            picker: None,
            thumbnail: std::array::from_fn(|_| None),
            prefs: p.clone(),
            tab,
            inputs,
            focus: (tab == 1).then_some(0),
            selected: tab == 1,
            buttons: vec![],
            confirm_discard: false,
            error: "",
        }
    }
    fn button(&mut self, g: &mut Gfx, r: Rect, text: &str, selected: bool, cmd: Cmd) {
        self.buttons.push((r, cmd));
        if selected {
            g.shape(r, if matches!(cmd, Cmd::Day(_)) { 15. } else { 8. }, DARK)
        } else if matches!(cmd, Cmd::Day(_)) {
            g.shape(r, 15., 0xeeeFEB)
        } else {
            g.shape(r, 9., 0xe2e0d6);
            g.shape(rect(r.x + 1., r.y + 1., r.w - 2., r.h - 2.), 8., 0xffffff);
        }
        let c = if selected { 0xffffff } else { DARK };
        g.center(r, text, 14, c);
    }
    fn input_box(&mut self, g: &mut Gfx, i: usize, r: Rect) {
        let focused = self.focus == Some(i);
        self.buttons.push((r, Cmd::Edit(i)));
        g.shape(r, 9., if focused { TEAL } else { 0xdeddd3 });
        g.shape(rect(r.x + 1., r.y + 1., r.w - 2., r.h - 2.), 8., 0xffffff);
        let s = &self.inputs[i];
        let content = if i == 0 && self.prefs.private && !s.is_empty() {
            "••••••"
        } else if i == 0 && s.is_empty() {
            "请输入工资，如 1.8万"
        } else {
            s
        };
        let width = g.width(content, 16).min(r.w - 22.);
        if focused && self.selected {
            g.shape(
                rect(r.x + 8., r.y + 6., width + 4., r.h - 12.),
                4.,
                0xc9ebdf,
            )
        }
        if focused && (!self.selected || s.is_empty()) {
            g.line(
                r.x + 10. + if s.is_empty() { 0. } else { width },
                r.y + 9.,
                r.x + 10. + if s.is_empty() { 0. } else { width },
                r.y + r.h - 9.,
                1.5,
                TEAL,
            )
        }
        g.fit(
            r.x + 10.,
            r.y + r.h / 2. + 6.,
            content,
            16,
            if s.is_empty() { 0x93998e } else { DARK },
            r.w - 22.,
        );
    }
    fn option(&mut self, g: &mut Gfx, y: f32, text: &str, on: bool, cmd: Cmd) {
        self.buttons.push((rect(22., y, 366., 35.), cmd));
        g.text(24., y + 23., text, 14, DARK);
        g.shape(
            rect(344., y + 6., 43., 24.),
            12.,
            if on { TEAL } else { 0xd3d6cf },
        );
        g.dot(if on { 375. } else { 356. }, y + 18., 9., 0xffffff);
    }
    pub fn open_appearance(&mut self) {
        self.picker = None;
        self.tab = 0;
        self.focus = None;
        self.error = "";
    }

    fn has_cards(&self) -> bool {
        crate::album::actor(self.library.current().key()).is_some()
    }

    fn bonus_theme(&self) -> Option<&str> {
        if self.tab != 0 {
            return None;
        }
        if self.library.page != Page::Mine {
            return None;
        }
        let s = self.library.selected.as_ref()?;
        s.info.clips.bonus.map(|_| s.info.theme.id.as_str())
    }

    pub fn bonus_percent(x: f32) -> u8 {
        ((x - BONUS_START) / BONUS_WIDTH * 100.)
            .round()
            .clamp(0., 100.) as u8
    }

    pub fn bonus_at(&self, x: f32, y: f32) -> Option<u8> {
        ((BONUS_START - 8.0..=BONUS_START + BONUS_WIDTH + 8.0).contains(&x)
            && (y - BONUS_Y).abs() <= 14.
            && !self.picking()
            && self.bonus_theme().is_some())
        .then(|| Self::bonus_percent(x))
    }

    pub fn hit(&self, x: f32, y: f32) -> Option<Cmd> {
        if let Some(value) = self.bonus_at(x, y) {
            return Some(Cmd::Bonus(value));
        }
        self.buttons
            .iter()
            .find(|(r, _)| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)
            .map(|b| b.1)
    }
    pub fn apply(&mut self, cmd: Cmd) {
        if let Cmd::ScrollThemes(step) = cmd {
            self.picker_key(step);
            return;
        }
        self.picker = None;
        if cmd == Cmd::Dismiss {
            return;
        }
        if cmd == Cmd::Themes {
            self.open_picker();
            return;
        }
        self.confirm_discard = false;
        self.error = "";
        self.focus = None;
        if let Cmd::Bonus(percent) = cmd {
            if let Some(id) = self.bonus_theme().map(str::to_owned) {
                self.prefs.set_bonus_chance(&id, f64::from(percent) / 100.);
            }
            return;
        }
        let p = &mut self.prefs;
        match cmd {
            Cmd::Tab(i) => {
                self.tab = i;
                if i == 1 {
                    self.focus = Some(0);
                    self.selected = true;
                }
            }
            Cmd::Library(action) => self.library.act(action, &p.skin),
            Cmd::Period => {
                p.plan.annual ^= true;
                self.focus = Some(0);
                self.selected = true;
            }
            Cmd::Mode(all) => p.plan.all_day = all,
            Cmd::Day(i) => {
                let days = &mut p.plan.weekdays;
                if days.contains(&i) {
                    days.retain(|&x| x != i)
                } else {
                    days.push(i);
                    days.sort()
                }
            }
            Cmd::Edit(i) => {
                self.focus = Some(i);
                self.selected = true
            }
            Cmd::Lunch => p.plan.lunch ^= true,
            Cmd::Family(i) => self.library.select_family(i, &p.skin),
            Cmd::Role(i) => self.library.select_role(i, &p.skin),
            Cmd::Pin => p.pinned ^= true,
            Cmd::Privacy => p.private ^= true,
            Cmd::Detail => p.detail ^= true,
            Cmd::Coin(c) => p.plan.coin_cents = c,
            Cmd::Reduced => p.reduced ^= true,
            Cmd::Chime => p.chime ^= true,
            _ => {}
        }
    }
    pub fn move_focus(&mut self, backwards: bool) {
        if self.tab != 1 {
            return;
        }
        let n = if self.prefs.plan.all_day {
            1
        } else if self.prefs.plan.lunch {
            5
        } else {
            3
        };
        let next = match self.focus {
            Some(i) if backwards => (i + n - 1) % n,
            Some(i) => (i + 1) % n,
            None if backwards => n - 1,
            None => 0,
        };
        self.apply(Cmd::Edit(next));
    }

    pub fn edit(&mut self, text: &str) {
        let Some(i) = self.focus else { return };
        self.confirm_discard = false;
        let s = &mut self.inputs[i];
        let mut value = if self.selected {
            String::new()
        } else {
            s.clone()
        };
        if text.is_empty() {
            value.pop();
            if i > 0 && value.ends_with(':') {
                value.pop();
            }
        } else {
            for ch in text.trim().chars() {
                let ch = match ch {
                    '０'..='９' => char::from(b'0' + (ch as u32 - '０' as u32) as u8),
                    '：' => ':',
                    '．' => '.',
                    c => c,
                };
                if i == 0 {
                    if !ch.is_ascii_digit() && !"wW万.,，¥￥".contains(ch)
                        || value.chars().count() >= 18
                    {
                        self.error = "请只输入金额，如 18000 或 1.8万";
                        return;
                    }
                    value.push(ch);
                } else if ch == ':' && (1..=2).contains(&value.len()) {
                    if value.len() == 1 {
                        value.insert(0, '0');
                    }
                    value.push(':');
                } else if ch.is_ascii_digit() && value.len() < 5 {
                    if value.len() == 2 {
                        if value.as_str() > "23" {
                            value.insert(0, '0');
                        }
                        value.insert(2, ':');
                    }
                    value.push(ch);
                } else {
                    self.error = "时间请用 0930 或 09:30";
                    return;
                }
            }
        }
        if !text.is_empty() && text.trim().is_empty() {
            return;
        }
        *s = value;
        self.selected = false;
        self.error = "";
    }
    fn estimate(&self) -> Option<String> {
        if self.prefs.private {
            return None;
        }
        let p = self.parse().ok()?;
        let summary = p.plan.estimate(chrono::Local::now().date_naive());
        Some(if p.demo {
            format!("示例 · {summary}")
        } else {
            summary
        })
    }
    pub fn select_all(&mut self) {
        self.selected = true
    }
    fn parse(&self) -> Result<Prefs, &'static str> {
        let mut p = self.prefs.clone();
        if let Some(selected) = &self.library.selected {
            p.skin = selected.key.clone();
        } else if let Some(choice) = self.library.builtin() {
            p.skin = SKINS[choice.scene(false)].id.into();
        } else {
            return Err("外观已失效，请重新导入");
        }
        if !(p.demo && self.inputs[0].is_empty()) {
            p.plan.amount = amount(&self.inputs[0]).ok_or("请输入有效工资")?;
            p.demo = false;
        }
        if !p.plan.all_day {
            for (i, field) in [
                &mut p.plan.start,
                &mut p.plan.end,
                &mut p.plan.pause,
                &mut p.plan.resume,
            ]
            .into_iter()
            .enumerate()
            {
                if i >= 2 && !p.plan.lunch {
                    break;
                }
                *field = time_field(&self.inputs[i + 1]).ok_or("请填写有效的时分，如 09:30")?;
            }
        }
        p.plan.validate()?;
        Ok(p)
    }
    pub fn can_cancel(&mut self, current: &Prefs) -> bool {
        if self.confirm_discard || self.parse().as_ref() == Ok(current) {
            return true;
        }
        self.confirm_discard = true;
        self.error = "还有未保存的修改。再按一次放弃，或保存。";
        false
    }
    pub fn save(&mut self) -> Option<Prefs> {
        self.confirm_discard = false;
        if self.tab == 1 && self.inputs[0].trim().is_empty() {
            self.error = "先填写工资，想继续看示例可点取消";
            self.focus = Some(0);
            return None;
        }
        match self.parse() {
            Err(e) => {
                self.error = e;
                self.tab = if self.library.selected.is_none() && self.library.builtin().is_none() {
                    0
                } else {
                    1
                };
                if self.tab == 1 {
                    let plan = &self.prefs.plan;
                    self.focus = if amount(&self.inputs[0])
                        .is_none_or(|v| !(0. < v && v <= 999999999.))
                    {
                        Some(0)
                    } else if !plan.all_day {
                        let mut fields = 1..=if plan.lunch { 4 } else { 2 };
                        fields
                            .find(|&i| time_field(&self.inputs[i]).is_none())
                            .or_else(|| {
                                if plan.weekdays.is_empty() {
                                    None
                                } else if time_field(&self.inputs[1]) >= time_field(&self.inputs[2])
                                {
                                    Some(2)
                                } else {
                                    Some(3)
                                }
                            })
                    } else {
                        None
                    };
                    self.selected = true;
                }
                None
            }
            Ok(p) => Some(p),
        }
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;

    fn install_bonus_role(role: &str) -> String {
        use crate::pack;
        let mut manifest: serde_json::Value =
            serde_json::from_slice(include_bytes!("../examples/rabbit/manifest.json")).unwrap();
        manifest["role"]["id"] = role.into();
        manifest["clips"]["bonus"] = serde_json::json!({"start": 24, "count": 4, "fps": 8});
        let zip = pack::tests::bundle(&manifest.to_string(), None);
        let (key, package) = pack::install(&crate::model::appearances(), "local", &zip).unwrap();
        assert_eq!(key, pack::key("local", &package.manifest).unwrap());
        key
    }

    #[test]
    fn bonus_slider_respects_bounds_and_edits_only_the_draft() {
        let current = Prefs {
            skin: install_bonus_role("rabbit"),
            ..Prefs::default()
        };
        let mut form = Settings::new(&current, 0);
        let id = "demo.forest";
        assert_eq!(Settings::bonus_percent(-1.), 0);
        assert_eq!(Settings::bonus_percent(410.), 100);
        assert_eq!(form.bonus_at(BONUS_START, BONUS_Y), Some(0));
        assert_eq!(form.bonus_at(BONUS_START + BONUS_WIDTH, BONUS_Y), Some(100));
        assert_eq!(form.bonus_at(189., BONUS_Y), Some(10));
        assert_eq!(form.bonus_at(258., BONUS_Y), Some(50));
        assert_eq!(form.bonus_at(258., 402.), None);
        form.apply(form.hit(258., BONUS_Y).unwrap());
        assert_eq!(form.parse().unwrap().bonus_chance(id), 0.5);
        assert_eq!(current.bonus_chance(id), 0.1);
        form.apply(Cmd::Themes);
        assert_eq!(form.bonus_at(258., BONUS_Y), None);
        form.apply(Cmd::Dismiss);
        form.apply(Cmd::Tab(1));
        assert_eq!(form.bonus_at(258., BONUS_Y), None);
        form.apply(Cmd::Tab(0));
        form.apply(Cmd::Library(Action::NextSource));
        assert!(form.bonus_theme().is_none());
        assert_eq!(form.parse().unwrap().skin, "forest");
        assert_eq!(form.parse().unwrap().bonus_chance(id), 0.5);
    }

    #[test]
    fn bonus_setting_follows_theme_across_installed_roles() {
        let rabbit = install_bonus_role("rabbit");
        let visitor = install_bonus_role("visitor");
        let mut form = Settings::new(
            &Prefs {
                skin: rabbit.clone(),
                ..Prefs::default()
            },
            0,
        );
        assert!(form.has_cards());
        form.apply(Cmd::Bonus(23));
        form.apply(Cmd::Role(2));
        assert_eq!(form.parse().unwrap().skin, visitor);
        assert!(!form.has_cards());
        assert_eq!(form.prefs.bonus_chance(form.bonus_theme().unwrap()), 0.23);
        form.apply(Cmd::Bonus(31));
        form.apply(Cmd::Role(0));
        assert_eq!(form.parse().unwrap().skin, rabbit);
        assert_eq!(form.prefs.bonus_chance(form.bonus_theme().unwrap()), 0.31);
    }

    #[test]
    fn builtin_roles_have_cards_and_no_bonus_slider() {
        for (base, second) in [("forest", "autumn"), ("cat", "fox")] {
            let p = Prefs {
                skin: base.into(),
                ..Prefs::default()
            };
            let mut panel = Settings::new(&p, 0);
            assert!(panel.has_cards());
            assert!(panel.bonus_theme().is_none());
            panel.apply(Cmd::Role(1));
            assert_eq!(panel.parse().unwrap().skin, second);
            assert!(panel.has_cards());
            assert!(panel.bonus_theme().is_none());
            panel.apply(Cmd::Role(0));
            assert_eq!(panel.parse().unwrap(), p);
        }
    }

    #[test]
    fn changing_themes_restores_the_saved_role_and_keeps_pay() {
        let original = Prefs {
            skin: "autumn".into(),
            ..Prefs::default()
        };
        let mut panel = Settings::new(&original, 0);
        let note = panel.library.builtin().unwrap().note();
        panel.apply(Cmd::Family(1));
        assert_ne!(panel.library.builtin().unwrap().note(), note);
        panel.apply(Cmd::Role(1));
        panel.apply(Cmd::Tab(2));
        assert_eq!(panel.parse().unwrap().skin, "fox");
        panel.apply(Cmd::Family(0));
        assert_eq!(panel.parse().unwrap(), original);
    }

    #[test]
    fn salary_keyboard_and_preview_preserve_the_original() {
        let saved = Prefs::default();
        let mut f = Settings::new(&saved, 1);
        assert_eq!(f.focus, Some(0));
        f.edit("１．８万");
        assert_eq!(f.parse().unwrap().plan.amount, 18000.);
        f.move_focus(false);
        f.edit("930");
        assert_eq!(f.parse().unwrap().plan.start, 570);
        f.select_all();
        f.edit("9：30");
        assert_eq!(f.inputs[1], "09:30");
        f.edit("");
        f.edit("");
        f.edit(":45");
        assert_eq!(f.inputs[1], "09:45");
        f.move_focus(true);
        f.edit("-10");
        assert_eq!(f.parse().unwrap().plan.amount, 18000.);
        f.apply(Cmd::Lunch);
        f.move_focus(true);
        assert_eq!(f.focus, Some(2));
        f.apply(Cmd::Mode(true));
        f.move_focus(true);
        assert_eq!(f.focus, Some(0));
        assert!(f.estimate().unwrap().contains("日均"));
        f.prefs.private = true;
        assert!(f.estimate().is_none());
        assert!(saved.demo);
    }

    #[test]
    fn correcting_and_discarding_a_draft() {
        let prefs = Prefs::default();
        let mut f = Settings::new(&prefs, 1);
        assert!(f.save().is_none());
        assert!(f.can_cancel(&prefs));
        f.edit("1.8万");
        f.apply(Cmd::Edit(2));
        f.edit("6:0");
        f.apply(Cmd::Tab(2));
        assert!(f.save().is_none());
        assert_eq!(f.focus, Some(2));
        f.edit("18:00");
        assert!(!f.can_cancel(&prefs));
        f.apply(Cmd::Tab(1));
        assert!(!f.can_cancel(&prefs));
        assert!(f.can_cancel(&prefs));
        assert_eq!(f.save().unwrap().plan.amount, 18000.);
    }
    #[test]
    fn errors_return_to_amount_tab() {
        let mut panel = Settings::new(&Prefs::default(), 0);
        panel.apply(Cmd::Edit(0));
        panel.edit("0");
        panel.apply(Cmd::Tab(2));
        assert!(panel.save().is_none());
        assert_eq!(panel.tab, 1);
    }
}
