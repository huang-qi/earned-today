//! Translate SDL input to window actions and settings commands.
use super::App;
use crate::{
    catalog,
    gfx::cursor,
    ui::{
        menu::{self, MenuAction},
        Cmd, Settings,
    },
};
use sdl3_sys::everything::*;
use std::ffi::{CStr, CString};

impl App {
    fn form_cmd(&mut self, cmd: Cmd) {
        let Some(form) = &mut self.settings else {
            return;
        };
        match cmd {
            Cmd::Album => self.action(MenuAction::Album),
            Cmd::Import => {
                self.win.typing(false);
                form.open_appearance();
                form.library.pick_file(self.win.0);
            }
            Cmd::Submit => {
                if let Some(url) = catalog::submission_url().and_then(|s| CString::new(s).ok()) {
                    if !unsafe { SDL_OpenURL(url.as_ptr()) } {
                        form.library.notice = "无法打开投稿页，请到外观仓库的 Issues 投稿".into();
                    }
                }
            }
            Cmd::Cancel => {
                if form.can_cancel(&self.prefs) {
                    self.set_mode(false, None)
                }
            }
            Cmd::Save => {
                if let Some(p) = form.save() {
                    self.update(p)
                } else {
                    self.win.typing(form.focus.is_some())
                }
            }
            _ => {
                form.apply(cmd);
                self.win.typing(form.focus.is_some())
            }
        }
        self.dirty = true;
    }
    fn click(&mut self, x: f32, y: f32) {
        self.hover = None;
        if let Some(form) = &mut self.settings {
            if x < 320. {
                if form.picking() {
                    self.form_cmd(Cmd::Dismiss)
                } else {
                    use crate::ui::widget::{hit, Hit::*};
                    match hit(x, y) {
                        Play | Pile => form.interact(x, y),
                        Privacy => self.form_cmd(Cmd::Privacy),
                        Mini | Settings => self.form_cmd(Cmd::Tab(3)),
                        Items => self.form_cmd(Cmd::Tab(2)),
                        Album => self.form_cmd(Cmd::Album),
                        Pay => self.form_cmd(Cmd::Tab(1)),
                    }
                }
            } else if let Some(cmd) = form.hit(x - crate::ui::FORM_X, y) {
                self.form_cmd(cmd)
            }
        } else if self.menu {
            if let Some(action) = menu::hit(x, y, self.prefs.mini) {
                self.action(action)
            } else {
                self.set_mode(false, None)
            }
        } else if self.prefs.mini {
            if x >= 224. {
                self.action(MenuAction::ToggleMini)
            } else if x >= 194. {
                self.action(MenuAction::TogglePrivacy)
            } else {
                self.configure(1)
            }
        } else {
            use crate::ui::widget::{hit, pile_x, Hit::*};
            match hit(x, y) {
                Play => self.play = true,
                Privacy => self.action(MenuAction::TogglePrivacy),
                Mini => self.action(MenuAction::ToggleMini),
                Settings => self.configure(usize::from(self.prefs.demo)),
                Pay => self.configure(1),
                Items => self.configure(2),
                Album => {
                    if self.album.gift_button(&self.prefs) {
                        self.album
                            .command(&self.prefs, chrono::Local::now().naive_local(), "gift");
                    }
                    self.action(MenuAction::Album)
                }
                Pile if self.treasure.pile.bodies.is_empty() => self.play = true,
                Pile if !self.prefs.private && !self.prefs.reduced => {
                    self.treasure.pile.shake(pile_x(x))
                }
                _ => {}
            }
        }
        self.dirty = true;
    }
    pub(super) fn handle(&mut self, event: SDL_Event) {
        // Only read the active member of the tagged SDL event union.
        unsafe {
            match SDL_EventType(event.r#type) {
                SDL_EVENT_QUIT | SDL_EVENT_WINDOW_CLOSE_REQUESTED => self.quit = true,
                SDL_EVENT_WINDOW_MINIMIZED
                | SDL_EVENT_WINDOW_OCCLUDED
                | SDL_EVENT_WINDOW_HIDDEN => self.hidden = true,
                SDL_EVENT_WINDOW_SHOWN
                | SDL_EVENT_WINDOW_EXPOSED
                | SDL_EVENT_WINDOW_RESTORED
                | SDL_EVENT_WINDOW_FOCUS_GAINED => {
                    if self.hidden {
                        self.next_read = 0.;
                        self.reset = true;
                    }
                    self.hidden = false;
                    self.dirty = true
                }
                SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED | SDL_EVENT_WINDOW_DISPLAY_SCALE_CHANGED => {
                    self.dirty = true
                }
                SDL_EVENT_WINDOW_FOCUS_LOST => {
                    self.drag = None;
                    if self.menu {
                        self.set_mode(false, None)
                    }
                }
                SDL_EVENT_MOUSE_BUTTON_DOWN => {
                    let b = event.button;
                    if b.button == SDL_BUTTON_RIGHT as u8 && self.settings.is_none() {
                        self.set_mode(!self.menu, None)
                    } else if b.button == SDL_BUTTON_LEFT as u8 {
                        self.drag = Some((cursor(), self.win.pos(), b.x, b.y));
                        self.moved = false;
                    }
                }
                SDL_EVENT_WINDOW_MOUSE_LEAVE => {
                    self.dirty |= self.hover.take().is_some();
                }
                SDL_EVENT_MOUSE_MOTION => {
                    if self.drag.is_none()
                        && !self.menu
                        && self.settings.is_none()
                        && !self.prefs.mini
                    {
                        let x = event.motion.x;
                        let y = event.motion.y;
                        use crate::ui::widget::{hit, Hit::*};
                        let hint = match hit(x, y) {
                            Privacy => Some(if self.prefs.private {
                                "显示金额"
                            } else {
                                "隐藏金额"
                            }),
                            Mini => Some("迷你模式"),
                            Settings => Some("打开设置"),
                            Items => Some("查看战利品换算"),
                            Album => Some(if self.album.gift_button(&self.prefs) {
                                "领取并看图鉴"
                            } else {
                                "查看收工图鉴"
                            }),
                            _ => None,
                        };
                        self.dirty |= hint != self.hover;
                        self.hover = hint;
                    }
                    if let Some(((x, y), (a, b), start_x, start_y)) = self.drag {
                        if let Some(form) = self
                            .settings
                            .as_mut()
                            .filter(|f| f.bonus_at(start_x - crate::ui::FORM_X, start_y).is_some())
                        {
                            self.moved = true;
                            form.apply(Cmd::Bonus(Settings::bonus_percent(
                                event.motion.x - crate::ui::FORM_X,
                            )));
                            self.dirty = true;
                            return;
                        }
                        let (xx, yy) = cursor();
                        let dx = xx - x;
                        let dy = yy - y;
                        if self.moved || dx.abs() + dy.abs() >= 6 {
                            self.moved = true;
                            self.win.move_to((a + dx, b + dy));
                        }
                    }
                }
                SDL_EVENT_MOUSE_BUTTON_UP => {
                    let b = event.button;
                    if b.button == SDL_BUTTON_LEFT as u8 {
                        // SDL may report (0,0) on release after a focus transition.
                        let Some((_, _, mut x, mut y)) = self.drag.take() else {
                            return;
                        };
                        if x == 0. && y == 0. {
                            if b.x == 0. && b.y == 0. {
                                return;
                            }
                            (x, y) = (b.x, b.y);
                        }
                        // A short trackpad drag can deliver only the two button events.
                        if let Some(form) = self
                            .settings
                            .as_mut()
                            .filter(|f| f.bonus_at(x - crate::ui::FORM_X, y).is_some())
                        {
                            if b.x != 0. || b.y != 0. {
                                form.apply(Cmd::Bonus(Settings::bonus_percent(
                                    b.x - crate::ui::FORM_X,
                                )));
                            } else if !self.moved {
                                form.apply(Cmd::Bonus(Settings::bonus_percent(
                                    x - crate::ui::FORM_X,
                                )));
                            }
                            self.dirty = true;
                        } else if self.moved {
                            if self.settings.is_none() && !self.menu {
                                self.prefs.pos = Some(self.win.pos());
                                let _ = self.prefs.save();
                            }
                        } else {
                            self.click(x, y)
                        }
                    }
                }
                SDL_EVENT_MOUSE_WHEEL => {
                    if let Some(form) = self.settings.as_mut().filter(|f| f.picking()) {
                        let delta = event.wheel.integer_y;
                        if delta != 0 {
                            form.picker_key(-delta.signum());
                            self.dirty = true;
                        }
                    }
                }
                SDL_EVENT_KEY_DOWN => {
                    let k = event.key;
                    let modifier = k.r#mod.0 & (SDL_KMOD_GUI.0 | SDL_KMOD_CTRL.0) != 0;
                    if k.key == SDLK_Q && modifier {
                        self.quit = true
                    } else if let Some(form) = self.settings.as_mut().filter(|f| f.picking()) {
                        match k.key {
                            SDLK_ESCAPE => form.apply(Cmd::Dismiss),
                            SDLK_UP => form.picker_key(-1),
                            SDLK_DOWN => form.picker_key(1),
                            SDLK_RETURN | SDLK_KP_ENTER => form.picker_key(0),
                            _ => {}
                        }
                        self.dirty = true;
                    } else if k.key == SDLK_ESCAPE {
                        if self.settings.is_some() {
                            self.form_cmd(Cmd::Cancel)
                        } else if self.menu {
                            self.set_mode(false, None)
                        }
                    } else if modifier && self.settings.is_none() && k.key == SDLK_COMMA {
                        self.action(MenuAction::Settings)
                    } else if modifier && self.settings.is_none() && k.key == SDLK_G {
                        self.action(MenuAction::Album)
                    } else if modifier && self.settings.is_none() && k.key == SDLK_P {
                        self.action(MenuAction::TogglePrivacy)
                    } else if k.key == SDLK_RETURN || k.key == SDLK_KP_ENTER {
                        self.form_cmd(Cmd::Save)
                    } else if let Some(form) = &mut self.settings {
                        if k.key == SDLK_TAB {
                            form.move_focus(k.r#mod.0 & SDL_KMOD_SHIFT.0 != 0);
                            self.win.typing(form.focus.is_some());
                        }
                        if k.key == SDLK_BACKSPACE || k.key == SDLK_DELETE {
                            form.edit("")
                        }
                        if modifier && k.key == SDLK_A {
                            form.select_all()
                        }
                        if modifier && k.key == SDLK_V && form.focus.is_some() {
                            let ptr = SDL_GetClipboardText();
                            if !ptr.is_null() {
                                form.edit(&CStr::from_ptr(ptr).to_string_lossy());
                                SDL_free(ptr.cast());
                            }
                        }
                        self.dirty = true
                    }
                }
                SDL_EVENT_DROP_FILE => {
                    let path = event.drop.data;
                    if !path.is_null() {
                        let path = std::path::PathBuf::from(
                            CStr::from_ptr(path).to_string_lossy().as_ref(),
                        );
                        if self.settings.is_none() {
                            self.configure(0)
                        }
                        if let Some(form) = &mut self.settings {
                            self.win.typing(false);
                            form.open_appearance();
                            form.library.import_file(&path);
                        }
                        self.dirty = true;
                    }
                }
                SDL_EVENT_TEXT_INPUT => {
                    if let Some(form) = &mut self.settings {
                        if !event.text.text.is_null() {
                            form.edit(&CStr::from_ptr(event.text.text).to_string_lossy());
                            self.dirty = true;
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
