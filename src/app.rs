//! Application lifetime, preference changes and SDL event loop.
mod events;
mod frame;
mod tray;

use crate::{
    effects,
    gfx::{Gfx, Window},
    model::{Prefs, Reading},
    physics::Treasure,
    theme::{is_night, Art, Choice},
    ui::{menu::MenuAction, Settings, FULL, MINI, PANEL},
};
use chrono::{Local, Timelike};
use sdl3_sys::everything::*;
use std::time::Instant;
use tray::Tray;

struct App {
    // Drop the preview textures before the renderer and the SDL window.
    settings: Option<Settings>,
    art: Art,
    tray: Tray,
    album: crate::album::Album,
    g: Gfx,
    feedback: effects::Feedback,
    win: Window,
    prefs: Prefs,
    read: Reading,
    treasure: Treasure,
    next_read: f64,
    menu: bool,
    hover: Option<&'static str>,
    drag: Option<((i32, i32), (i32, i32), f32, f32)>,
    moved: bool,
    hidden: bool,
    quit: bool,
    dirty: bool,
    #[cfg(target_os = "macos")]
    stage_pose: Option<u32>,
    play: bool,
    reset: bool,
}
impl App {
    fn new(mut prefs: Prefs) -> Self {
        let win = Window::new();
        let g = Gfx::new(win.0);
        let now = Local::now().naive_local();
        let mut treasure = Treasure::default();
        let night = is_night(now.hour());
        let art = Art::open(&g, &prefs.skin, night, &mut treasure).unwrap_or_else(|_| {
            prefs.skin = "cat".into();
            Art::load(&g, Choice::default(), night)
        });
        treasure.set_bonus_chance(art.bonus_chance(&prefs));
        let read = prefs.plan.read(now);
        let tray = Tray::install(art.avatar_bytes());
        let album = crate::album::Album::new(&prefs, now, read.loot.total);
        let app = Self {
            art,
            tray,
            win,
            g,
            feedback: effects::Feedback::default(),
            prefs,
            read,
            treasure,
            next_read: 0.,
            menu: false,
            settings: None,
            album,
            hover: None,
            drag: None,
            moved: false,
            hidden: false,
            quit: false,
            dirty: true,
            #[cfg(target_os = "macos")]
            stage_pose: None,
            play: false,
            reset: true,
        };
        app.win.pin(app.prefs.pinned);
        app.win.place(app.size(), app.prefs.pos);
        app.win.raise();
        app
    }
    fn size(&self) -> (i32, i32) {
        if self.settings.is_some() {
            PANEL
        } else if self.menu && self.prefs.mini {
            (262, 258)
        } else if self.prefs.mini {
            MINI
        } else {
            FULL
        }
    }
    fn set_mode(&mut self, menu: bool, settings: Option<Settings>) {
        if self.settings.is_none() && !self.menu {
            self.prefs.pos = Some(self.win.pos());
        }
        if self.settings.is_some() && settings.is_none() {
            self.g.clear_labels();
        }
        self.menu = menu;
        self.settings = settings;
        self.drag = None;
        self.hover = None;
        self.win
            .typing(self.settings.as_ref().is_some_and(|f| f.focus.is_some()));
        self.win.place(self.size(), self.prefs.pos);
        self.dirty = true;
        self.next_read = 0.;
    }
    fn configure(&mut self, tab: usize) {
        self.set_mode(false, Some(Settings::new(&self.prefs, tab)));
        self.win.raise();
    }
    fn update(&mut self, mut p: Prefs) {
        let old = &self.prefs;
        let mut pos = old.pos.unwrap_or_else(|| self.win.pos());
        if old.mini != p.mini {
            let d = if p.mini { 1 } else { -1 };
            pos.0 += (FULL.0 - MINI.0) * d;
            pos.1 += (FULL.1 - MINI.1) * d;
        }
        // An installed role can be updated or rolled back without changing its key.
        let reload = old.skin != p.skin
            || self
                .settings
                .as_ref()
                .and_then(|s| s.library.selected.as_ref())
                .is_some_and(|s| s.key == p.skin && self.art.version() != Some(s.info.version));
        // Prepare the new role before committing either the preferences or the
        // live collision shapes. A failed import must leave the old role intact.
        let next = if reload {
            let mut next_treasure = Treasure::default();
            match Art::open(&self.g, &p.skin, self.art.night, &mut next_treasure) {
                Ok(art) => Some((art, next_treasure)),
                Err(err) => {
                    if let Some(form) = &mut self.settings {
                        form.open_appearance();
                        form.library.notice = err;
                    }
                    self.dirty = true;
                    return;
                }
            }
        } else {
            None
        };
        p.pos = Some(pos);
        if let Some(form) = &mut self.settings {
            if p.save().is_err() {
                form.error = "未能保存设置，请检查本机目录权限";
                self.dirty = true;
                return;
            }
        }
        if self.settings.is_some() || reload {
            self.g.clear_labels();
        }
        if let Some((art, treasure)) = next {
            self.art = art;
            self.treasure = treasure;
            self.tray.set_icon(self.art.avatar_bytes());
        }
        let now = Local::now().naive_local();
        self.album
            .sample(&self.prefs, now, self.prefs.plan.read(now).loot.total);
        let old = std::mem::replace(&mut self.prefs, p);
        self.album
            .configure(&self.prefs, now, self.prefs.plan.read(now).loot.total);
        self.album.refresh(&self.prefs, now);
        self.treasure
            .set_bonus_chance(self.art.bonus_chance(&self.prefs));
        self.win.pin(self.prefs.pinned);
        self.reset |= reload
            || old.plan != self.prefs.plan
            || old.reduced != self.prefs.reduced
            || old.mini != self.prefs.mini
            || old.private != self.prefs.private;
        if self.prefs.mini && !old.mini {
            self.art.release_scene();
            self.g.clear_labels();
        }
        let saved = self.settings.is_some();
        self.menu = false;
        self.settings = None;
        self.win.typing(false);
        self.win.place(self.size(), Some(pos));
        self.prefs.pos = Some(self.win.pos());
        if (!saved || self.prefs.pos != Some(pos)) && self.prefs.save().is_err() {
            eprintln!("设置保存失败");
        }
        self.next_read = 0.;
        self.dirty = true;
    }
    fn action(&mut self, action: MenuAction) {
        use MenuAction::*;

        if !self.menu && self.settings.is_none() && !matches!(action, Quit | Settings | Album) {
            self.prefs.pos = Some(self.win.pos());
        }
        if self.settings.is_some() && !matches!(action, Settings | Album | Quit) {
            self.win.raise();
            if let Some(form) = &mut self.settings {
                form.error = "请先保存或取消当前修改";
            }
            self.dirty = true;
            return;
        }
        let mut p = self.prefs.clone();
        match action {
            Quit => {
                self.quit = true;
                return;
            }
            Settings if self.settings.is_some() => return self.win.raise(),
            Settings => return self.configure(usize::from(self.prefs.demo)),
            Album => {
                if self.menu {
                    self.set_mode(false, None);
                }
                self.album.open(&self.prefs);
                return;
            }
            Preview => {
                p.mini = false;
                self.play = true;
            }
            ToggleMini => p.mini ^= true,
            TogglePrivacy => p.private ^= true,
            TogglePin => p.pinned ^= true,
            Recover => {
                self.set_mode(false, None);
                self.win.place(self.size(), None);
                p.pos = Some(self.win.pos());
                self.prefs.pos = p.pos;
                self.win.raise()
            }
        }
        self.update(p);
    }
}

pub fn run() {
    if std::env::args_os().any(|v| v == "--smoke-test") {
        App::new(Prefs::default()).frame(0.);
        return;
    }
    let mut app = App::new(Prefs::load());
    if std::env::args_os().any(|v| v == "--album") {
        app.album.open(&app.prefs);
    }
    let clock = Instant::now();
    let mut next = 0.;
    let mut event = SDL_Event::default();
    let stats = std::env::var_os("EARNED_FRAME_STATS").is_some();
    let mut sample = Vec::new();
    let mut stamp = 0.;
    let mut album_tick = 0.;
    while !app.quit {
        if let Some(form) = &mut app.settings {
            app.dirty |= form.library.poll();
        }
        #[cfg(target_os = "macos")]
        if app.album.poll(&app.prefs) {
            app.dirty = true;
        }
        if let Some(action) = tray::take_action() {
            app.action(action);
            if app.quit {
                break;
            }
        }
        let t = clock.elapsed().as_secs_f64();
        // The album can cover the SDL widget. Keep it current while the widget sleeps.
        if (app.hidden || app.menu) && t >= album_tick {
            let now = Local::now().naive_local();
            app.album
                .sample(&app.prefs, now, app.prefs.plan.read(now).loot.total);
            album_tick = t + 1.;
        }
        // Only the menu is static. Settings has a live, isolated widget.
        if !app.hidden && !app.dirty && app.menu && t >= next {
            app.dirty = is_night(Local::now().hour()) != app.art.night;
            next = t + 1.;
        }
        if !app.hidden && (app.dirty || t >= next) {
            let interval = app.frame(t);
            if stats && !app.menu && app.settings.is_none() {
                let presented = clock.elapsed().as_secs_f64();
                if stamp > 0. && presented - stamp < 0.30 {
                    sample.push(presented - stamp)
                } else {
                    sample.clear()
                }
                stamp = presented;
                if sample.len() == 100 {
                    sample.sort_by(f64::total_cmp);
                    eprintln!(
                        "scene {} fps {:.2} p50 {:.1}ms p95 {:.1}ms",
                        app.art.index,
                        100. / sample.iter().sum::<f64>(),
                        sample[50] * 1000.,
                        sample[95] * 1000.
                    );
                    sample.clear()
                }
            }
            // Idle clips supply a delay relative to the current time, not the previous deadline.
            let timed_pose = app.art.idle_clip().is_some()
                && !app.treasure.active(t)
                && !app.feedback.rolling()
                && app.read.active();
            next = if app.dirty || t - next > interval || timed_pose {
                t + interval
            } else {
                next + interval
            };
            app.dirty = false;
        }
        let wait = if app.settings.as_ref().is_some_and(|s| s.library.busy()) {
            80
        } else if app.hidden || app.menu {
            400
        } else {
            ((next - clock.elapsed().as_secs_f64()) * 1000.)
                .ceil()
                .clamp(1., 1000.) as i32
        };
        unsafe {
            if SDL_WaitEventTimeout(&mut event, wait) {
                app.handle(event);
                while SDL_PollEvent(&mut event) {
                    app.handle(event);
                }
            }
        }
    }
}
