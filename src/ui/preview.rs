//! Isolated settings preview. Never sample the ledger or persist a draft.
use super::{widget, Art, Gfx, Settings};
use crate::{album::Album, effects::Feedback, physics::Treasure};
use chrono::NaiveDateTime;

#[derive(Default)]
pub(super) struct Preview {
    art: Option<Art>,
    key: Option<(String, Option<u32>)>,
    loot: Treasure,
    feedback: Feedback,
    play: bool,
    plan: Option<crate::model::Plan>,
}

impl Settings {
    pub fn interact(&mut self, x: f32, y: f32) {
        if matches!(widget::hit(x, y), widget::Hit::Pile)
            && !self.preview.loot.pile.bodies.is_empty()
        {
            if !self.prefs.private && !self.prefs.reduced {
                self.preview.loot.pile.shake(widget::pile_x(x))
            }
        } else {
            self.preview.play = true
        }
    }

    pub fn draw_preview(
        &mut self,
        g: &mut Gfx,
        current: &Art,
        album: &Album,
        now: NaiveDateTime,
        t: f64,
    ) -> f64 {
        let mut p = self.parse().unwrap_or_else(|_| self.prefs.clone());
        p.mini = false;
        let key = (
            p.skin.clone(),
            self.library.selected.as_ref().map(|s| s.info.version),
        );
        let v = &mut self.preview;
        let changed = v.key.as_ref() != Some(&key);
        if changed {
            v.loot = Treasure::default();
            v.art = Art::open(g, &p.skin, current.night, &mut v.loot).ok();
            v.key = Some(key);
        }
        if let Some(a) = &mut v.art {
            if a.night != current.night {
                a.change_light(g, current.night)
            }
        }
        let art = v.art.as_ref().unwrap_or(current);
        let reading = p.plan.read(now);
        v.loot.set_bonus_chance(art.bonus_chance(&p));
        let animate = !p.reduced && !p.private;
        let reset = changed || v.plan.as_ref() != Some(&p.plan);
        if reset {
            v.plan = Some(p.plan.clone())
        }
        v.loot
            .update(reading.loot, t, art.choice.family, reset, v.play, animate);
        v.play = false;
        widget(
            g,
            art,
            &p,
            &reading,
            &v.loot,
            t,
            &mut v.feedback,
            album,
            None,
        );
        if !animate {
            1.
        } else if v.loot.active(t) {
            1. / 30.
        } else if reading.active() {
            art.idle_interval(t, t + 0.5).max(1. / 15.)
        } else {
            art.rest_interval()
        }
    }
}
