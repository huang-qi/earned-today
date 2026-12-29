//! Frame scheduling and the handoff between the idle stage and the full card.
use super::App;
use crate::{theme::is_night, ui};
use chrono::{Local, Timelike};

impl App {
    #[cfg(target_os = "macos")]
    fn draw_stage(&mut self, t: f64) {
        let pose = self
            .art
            .idle_clip()
            .map(|c| (t as f32 * c.fps as f32) as u32 % c.count);
        if !self.dirty && pose.is_some() && self.stage_pose == pose {
            return;
        }
        self.stage_pose = pose;
        self.g.canvas.begin_stage();
        self.art.draw(
            &mut self.g,
            self.art.clock(t),
            f32::INFINITY,
            &self.read,
            &self.treasure,
            &self.prefs,
        );
        self.g.canvas.end_stage();
    }

    pub(super) fn frame(&mut self, t: f64) -> f64 {
        let previous = (self.read.units, self.art.night);
        let read = t >= self.next_read || self.reset;
        if read {
            let now = Local::now().naive_local();
            let night = is_night(now.hour());
            if night != self.art.night {
                self.g.clear_labels();
                self.art.change_light(&self.g, night);
            }
            let reading = self.prefs.plan.read(now);
            self.album.sample(&self.prefs, now, reading.loot.total);
            let continuous = !self.reset
                && self.next_read > 0.
                && t - self.next_read < 0.35
                && !self.prefs.mini
                && !self.prefs.private
                && !self.prefs.reduced
                && reading.active();
            self.feedback
                .sample(self.read.units, reading.units, t, continuous);
            self.read = reading;
            self.next_read = t + 0.249;
        }
        let (w, h) = self.size();
        if self.prefs.mini
            && !self.dirty
            && !self.reset
            && !self.play
            && !self.menu
            && self.settings.is_none()
            && previous.1 == self.art.night
            && (self.prefs.private || self.prefs.demo || previous.0 == self.read.units)
        {
            return if self.read.active() && !self.prefs.private {
                0.5
            } else {
                1.
            };
        }
        #[cfg(target_os = "macos")]
        let _frame = self.g.canvas.frame_transaction();
        #[cfg(target_os = "macos")]
        let split = !(self.prefs.mini
            || self.prefs.reduced
            || self.prefs.private
            || self.settings.is_some()
            || self.menu)
            && self.read.active()
            && !self.treasure.active(t)
            && !self.play
            && !self.reset;
        #[cfg(target_os = "macos")]
        let changed = self.g.canvas.split(split);
        #[cfg(target_os = "macos")]
        if changed || !split || previous.1 != self.art.night {
            self.stage_pose = None;
        }
        #[cfg(target_os = "macos")]
        if split && !changed && !read && !self.dirty && !self.feedback.rolling() {
            self.draw_stage(t);
            return self.art.idle_interval(t, self.next_read);
        }
        self.g.begin(w, h);
        if let Some(form) = &mut self.settings {
            let interval = form.draw_preview(
                &mut self.g,
                &self.art,
                &self.album,
                Local::now().naive_local(),
                t,
            );
            self.g.column = ui::FORM_X;
            form.draw(&mut self.g, &self.art);
            self.g.column = 0.;
            self.g.finish();
            return interval;
        }
        if self.menu && self.prefs.mini {
            ui::menu::draw(&mut self.g, &self.prefs);
            self.g.finish();
            return 1.;
        }
        let animate = !(self.prefs.mini || self.prefs.reduced || self.prefs.private);
        if !(self.prefs.mini || self.prefs.private) {
            let visible = self.treasure.visible;
            self.treasure.update(
                self.read.loot,
                t,
                self.art.choice.family,
                self.reset,
                self.play,
                animate,
            );
            if animate
                && !self.reset
                && self.treasure.visible > visible
                && !self.treasure.preview
                && self.treasure.show_bonus()
            {
                self.album.record_bonus(&self.prefs);
            }
        }
        #[cfg(target_os = "macos")]
        if split && self.treasure.active(t) {
            self.g.canvas.split(false);
            self.stage_pose = None;
        }
        self.reset = false;
        self.play = false;
        ui::widget(
            &mut self.g,
            &self.art,
            &self.prefs,
            &self.read,
            &self.treasure,
            t,
            &mut self.feedback,
            &self.album,
            self.hover,
        );
        if self.menu {
            ui::menu::draw(&mut self.g, &self.prefs)
        }
        self.g.finish();
        #[cfg(target_os = "macos")]
        if self.g.canvas.split {
            self.draw_stage(t);
        }
        if self.menu || self.prefs.private {
            1.
        } else if animate && (self.treasure.active(t) || self.feedback.rolling()) {
            1. / 30.
        } else if !self.read.active() {
            if animate {
                self.art.rest_interval()
            } else {
                1.
            }
        } else if !animate {
            0.5
        } else {
            self.art.idle_interval(t, self.next_read)
        }
    }
}
