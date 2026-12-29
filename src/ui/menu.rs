//! The window menu and the native tray share commands, but have different layouts.
use super::{rect, Gfx, Prefs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Settings,
    Preview,
    Album,
    ToggleMini,
    TogglePrivacy,
    TogglePin,
    Recover,
    Quit,
}

use MenuAction::*;

const WINDOW: [MenuAction; 7] = [
    Settings,
    Preview,
    Album,
    ToggleMini,
    TogglePrivacy,
    TogglePin,
    Quit,
];
pub const TRAY: [MenuAction; 8] = [
    Settings,
    Preview,
    Album,
    ToggleMini,
    TogglePrivacy,
    TogglePin,
    Recover,
    Quit,
];

impl MenuAction {
    pub fn label(self) -> &'static str {
        match self {
            Settings => "设置",
            Preview => "试玩一次",
            Album => "收工图鉴",
            ToggleMini => "迷你模式",
            TogglePrivacy => "隐藏金额",
            TogglePin => "始终置顶",
            Recover => "找回挂件",
            Quit => "退出挂件",
        }
    }
    fn window_label(self, cfg: &Prefs) -> &'static str {
        match self {
            Self::Settings if cfg.demo => "设置工资",
            Self::TogglePrivacy if cfg.private => "显示金额",
            Self::ToggleMini if cfg.mini => "展开挂件",
            Self::TogglePin if cfg.pinned => "取消置顶",
            _ => self.label(),
        }
    }
}

const ROW: f32 = 34.;
const HEIGHT: f32 = ROW * WINDOW.len() as f32;
fn layout(mini: bool) -> (f32, f32, f32) {
    if mini {
        (4., 4., 224.)
    } else {
        (120., 152., 182.)
    }
}
pub fn draw(g: &mut Gfx, cfg: &Prefs) {
    let (x, y, w) = layout(cfg.mini);
    g.shape(rect(x, y, w, HEIGHT + 12.), 16., 0xfffcf4);
    for (i, action) in WINDOW.iter().enumerate() {
        let top = y + i as f32 * ROW;

        g.text(
            x + 16.,
            top + 29.,
            action.window_label(cfg),
            14,
            if *action == Quit { 0xab3827 } else { 0x28372f },
        );
        let key = match action {
            Settings => ",",
            TogglePrivacy => "P",
            Album => "G",
            _ => continue,
        };
        let prefix = if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        };
        g.fit(
            x + w - 64.,
            top + 28.,
            &format!("{prefix} {key}"),
            11,
            0x637068,
            58.,
        );
    }
}
pub fn hit(x: f32, y: f32, mini: bool) -> Option<MenuAction> {
    let (left, top, w) = layout(mini);
    let offset = y - (top + 7.);
    if !(left..=left + w).contains(&x) || !(0.0..HEIGHT).contains(&offset) {
        return None;
    }
    WINDOW.get((offset / ROW) as usize).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_actions_match_the_labels_in_both_sizes() {
        for (mini, x, y) in [(false, 120., 159.), (true, 4., 11.)] {
            assert_eq!(hit(x - 1., y, mini), None);
            assert_eq!(hit(x, y - 1., mini), None);
            for (i, expected) in [
                Settings,
                Preview,
                Album,
                ToggleMini,
                TogglePrivacy,
                TogglePin,
                Quit,
            ]
            .into_iter()
            .enumerate()
            {
                assert_eq!(hit(x + 10., y + i as f32 * 34. + 17., mini), Some(expected));
            }
            assert_eq!(hit(x, y + 238., mini), None);
        }
    }
}
