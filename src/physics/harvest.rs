//! Timing, bonus draws and reconciliation of real and preview rewards.
use super::Pile;
use crate::model::Loot;

pub struct Treasure {
    pub pile: Pile,
    pub visible: u64,
    pub preview: bool,
    pub carry: usize,
    pub start: f64,
    pub dropping: bool,
    pub landing: f64,
    earn_end: f64,
    bonus_end: Option<f64>,
    bonus_chance: f64,
    bonus: bool,
    pending_bonus: bool,
    random_state: u64,
    last: f64,
    total: u64,
}
impl Default for Treasure {
    fn default() -> Self {
        Self {
            pile: Pile::default(),
            visible: 0,
            preview: false,
            carry: 0,
            start: f64::NEG_INFINITY,
            dropping: false,
            landing: 0.96,
            earn_end: 1.1,
            bonus_end: None,
            bonus_chance: 0.1,
            bonus: false,
            pending_bonus: false,
            random_state: unsafe { sdl3_sys::everything::SDL_GetPerformanceCounter() },
            last: -10.,
            total: 0,
        }
    }
}
impl Treasure {
    pub fn set_timing(&mut self, landing: f64, earn: f64, bonus: f64) {
        // Treat a change of actor like a resume. A pending preview must not
        // continue with the next actor's timing, even with identical loot.
        self.last = f64::NEG_INFINITY;
        self.landing = landing;
        self.earn_end = earn.max(landing);
        self.bonus_end = (bonus > 0.).then_some((earn + bonus).max(landing));
    }
    pub fn set_bonus_chance(&mut self, chance: f64) {
        self.bonus_chance = chance.clamp(0., 1.);
    }
    fn roll_bonus(&mut self, count: u64) -> bool {
        // Coalesced coins share one scene. Its chance is the complement
        // of every independent coin missing, even for very large batches.
        let chance = self.bonus_chance;
        if count == 0 || chance == 0. || self.bonus_end.is_none() {
            return false;
        }
        if chance == 1. {
            return true;
        }
        // SDL only mutates this instance's private state. The sample is in [0, 1).
        let sample = unsafe { sdl3_sys::everything::SDL_randf_r(&mut self.random_state) };
        f64::from(sample) < 1. - (1. - chance).powf(count as f64)
    }
    pub fn show_bonus(&self) -> bool {
        self.bonus_end.is_some() && self.bonus
    }
    fn clip_end(&self) -> f64 {
        if self.show_bonus() {
            self.bonus_end.unwrap_or(self.earn_end)
        } else {
            self.earn_end
        }
    }
    fn carry_level(&self, total: u64) -> usize {
        [10, 100, 1000, 10000]
            .iter()
            .filter(|&&k| total / k > self.visible / k)
            .count()
    }
    pub fn active(&self, now: f64) -> bool {
        self.pile.active
            || self.dropping
            || now - self.start < self.clip_end()
            || (self.preview && now - self.start < self.landing + 0.91)
    }
    // Always settle real income before a trial, even when both start on this frame.
    pub fn update(
        &mut self,
        loot: Loot,
        now: f64,
        family: usize,
        reset: bool,
        preview: bool,
        animate: bool,
    ) {
        let changed = self.pile.family != family;
        self.pile.family = family;
        self.sync(loot, now, reset || changed, false, animate);
        if preview && animate && loot.total == self.visible {
            self.sync(loot, now, false, true, true);
        }
    }

    fn sync(&mut self, loot: Loot, now: f64, reset: bool, play: bool, animate: bool) {
        let dt = now - self.last;
        self.last = now;
        let old = self.total;
        self.total = loot.total;
        if reset || dt > 4. || loot.total < old || !animate {
            self.bonus = false;
            self.pending_bonus = false;
            if reset
                || self.visible != loot.total
                || self.active(now)
                || self.preview
                || self.dropping
            {
                self.pile.restore(loot);
                self.visible = loot.total;
                self.start = f64::NEG_INFINITY;
                self.preview = false;
                self.dropping = false;
                self.carry = 0;
            }
            return;
        }
        // Keep the result for real earnings separate from the preview's draw.
        if loot.total > old && !self.pending_bonus {
            self.pending_bonus = self.roll_bonus(loot.total - old);
        }
        let age = now - self.start;
        // Convert an airborne trial only while its flight is still in progress.
        // No trial token is ever promoted after it has entered the pile.
        if self.preview && self.dropping && age < self.landing && loot.total > self.visible {
            self.preview = false;
            self.bonus = self.pending_bonus;
            self.carry = self.carry_level(loot.total);
        }
        if self.preview && (age >= self.landing + 0.89 || play) {
            // A temporary item expires independently of the optional final scene.
            // Never turn a late preview into a real deposit after a pause.
            self.pile.remove_trial();
            self.dropping = false;
            if play || age >= self.clip_end() {
                self.preview = false;
                self.bonus = false;
            }
        }
        if self.dropping && age >= self.landing {
            self.dropping = false;
            if self.preview {
                self.pile.add(0, true, true)
            } else {
                // An additional coin may have crossed a decimal boundary in flight.
                self.carry = self.carry_level(loot.total);
                self.bonus = std::mem::take(&mut self.pending_bonus);
                self.pile.align(loot, loot.total == self.visible + 1);
                self.visible = loot.total
            }
        }
        if play || (loot.total > self.visible && age >= 2.5_f64.max(self.clip_end())) {
            self.start = now;
            self.preview = play;
            self.bonus = if play {
                self.roll_bonus(1)
            } else {
                self.pending_bonus
            };
            self.dropping = true;
            self.carry = if play {
                0
            } else {
                self.carry_level(loot.total)
            };
        }
        self.pile.step(dt as f32)
    }
}

#[cfg(test)]
mod transitions {
    use super::*;
    fn at(n: u64) -> Loot {
        Loot {
            total: n,
            left: 100,
        }
    }
    #[test]
    fn real_income_during_trial_lands_once_even_with_repeated_clicks() {
        for trial_first in [true, false] {
            let mut t = Treasure::default();
            t.set_timing(0.96, 1.1, 0.8);
            t.update(at(9), 0., 1, true, false, true);
            t.set_bonus_chance(0.);
            if trial_first {
                t.update(at(9), 0.1, 1, false, true, true);
            }
            t.set_bonus_chance(1.);
            t.update(at(10), 0.2, 1, false, true, true);
            let start = if trial_first { 0.1 } else { 0.2 };
            t.set_bonus_chance(0.);
            for i in 3..10 {
                t.update(at(10), i as f64 / 10., 1, false, true, true)
            }
            assert_eq!(t.start, start);
            assert!(!t.preview && t.show_bonus());
            t.update(at(10), start + 0.97, 1, false, false, true);
            assert_eq!(
                (
                    t.visible,
                    t.carry,
                    t.pile.bodies.len(),
                    t.pile.bodies[0].kind
                ),
                (10, 1, 1, 1)
            );
        }
    }
    #[test]
    fn switching_family_resets_real_loot_before_a_trial() {
        let mut t = Treasure::default();
        t.set_timing(0.9, 1.2, 1.);
        t.set_bonus_chance(1.);
        t.update(at(8), 0., 0, true, false, true);
        t.update(at(10), 0.2, 1, false, true, true);
        assert_eq!((t.visible, t.carry, t.pile.bodies.len()), (10, 0, 1));
        assert!(t.preview && t.show_bonus());
        t.update(at(10), 1.2, 1, false, false, true);
        assert_eq!(t.pile.bodies.len(), 2);
        t.update(at(10), 2.6, 1, false, false, true);
        assert_eq!((t.visible, t.pile.bodies.len()), (10, 1));
        assert!(!t.preview && !t.show_bonus());
        t.update(at(11), 2.7, 1, false, true, false);
        assert!(!t.preview && !t.dropping);
        assert_eq!(t.visible, 11);
    }

    #[test]
    fn switching_characters_stops_the_previous_preview() {
        let mut t = Treasure::default();
        t.set_timing(0.9, 1.2, 2.);
        t.sync(at(8), 0., true, false, true);
        t.sync(at(8), 0.1, false, true, true);
        t.sync(at(8), 1.05, false, false, true);
        assert_eq!(t.pile.bodies.len(), 9);
        t.set_timing(1., 1.5, 2.5);
        t.sync(at(8), 1.10, false, false, true);
        assert!(!t.active(1.10) && !t.preview && !t.show_bonus());
        assert_eq!(t.pile.bodies.len(), 8);
    }

    #[test]
    fn carry_and_preview() {
        for level in 1..=4 {
            let mut t = Treasure::default();
            let amount = 10_u64.pow(level);
            t.sync(at(amount - 1), 0., true, false, true);
            t.sync(at(amount), 0.1, false, false, true);
            assert_eq!(t.carry, level as usize);
            for i in 1..=115 {
                t.sync(at(amount), 0.1 + i as f64 / 30., false, false, true);
            }
            assert_eq!(t.visible, amount);
            t.sync(at(amount), 4., false, true, true);
            for i in 1..=120 {
                t.sync(at(amount), 4. + i as f64 / 30., false, false, true);
            }
            assert_eq!(t.visible, amount);
            assert_eq!(t.pile.bodies.len(), if level == 4 { 0 } else { 1 });
            assert!(!t.active(8.));
        }
    }
    #[test]
    fn batch_and_rollover() {
        let mut t = Treasure::default();
        t.sync(at(0), 0., true, false, true);
        for i in 1..=100 {
            t.sync(at(10007 * i), i as f64 / 30., false, false, true);
            assert!(t.pile.bodies.len() <= 36);
        }
        assert!(t.start > 2.5 && t.start < 2.6);
        t.sync(at(1999999999), 12., false, false, true);
        assert_eq!(t.pile.bodies.len(), 36);
        t.sync(at(0), 12.1, false, false, true);
        assert!(t.pile.bodies.is_empty());
    }
    #[test]
    fn bonus_and_decimal_carry_are_independent() {
        for (from, chance, expected, level) in [
            (8, 1., true, 0),
            (9, 0., false, 1),
            (99, 0., false, 2),
            (99, 1., true, 2),
        ] {
            let mut t = Treasure::default();
            t.set_timing(1.66, 2., 2.5);
            t.set_bonus_chance(chance);
            t.sync(at(from), 0., true, false, true);
            assert!(!t.show_bonus());
            t.sync(at(from + 1), 0.1, false, false, true);
            assert_eq!(t.show_bonus(), expected);
            // A change of preference cannot reroll an existing coin.
            t.set_bonus_chance(1. - chance);
            t.sync(at(from + 1), 1.8, false, false, true);
            assert_eq!(t.show_bonus(), expected);
            assert_eq!((t.visible, t.carry), (from + 1, level));
        }
    }
    #[test]
    fn one_in_ten_is_a_chance_not_a_schedule() {
        let mut t = Treasure::default();
        t.set_timing(1.66, 2., 2.5);
        t.set_bonus_chance(0.1);
        t.random_state = 222;
        let mut hits = 0;
        let mut away_from_ten = false;
        for i in 1..=10_000 {
            if t.roll_bonus(1) {
                hits += 1;
                away_from_ten |= i % 10 != 0;
            }
        }
        assert!(away_from_ten && (850..1150).contains(&hits), "{hits}");
        eprintln!("10% sample: {hits}/10000");
    }

    #[test]
    fn batch_probability_and_repeated_frames_use_a_single_draw() {
        let mut t = Treasure::default();
        t.set_timing(1.66, 2., 2.5);
        t.set_bonus_chance(0.1);
        t.random_state = 42;
        let mut seed = t.random_state;
        for n in [1, 2, 10, 25, 1_000_000] {
            let sample = unsafe { sdl3_sys::everything::SDL_randf_r(&mut seed) };
            let expected = f64::from(sample) < 1. - 0.9_f64.powi(n);
            assert_eq!(t.roll_bonus(n as u64), expected);
            assert_eq!(t.random_state, seed);
        }
        t.sync(at(7), 0., true, false, true);
        t.sync(at(9), 0.1, false, false, true);
        let after_roll = t.random_state;
        assert_ne!(after_roll, seed);
        for i in 1..=100 {
            t.sync(at(9), 0.1 + i as f64 / 30., false, false, true);
        }
        assert_eq!(t.random_state, after_roll);
    }
    #[test]
    fn no_bonus_on_restoration_or_without_optional_clip() {
        let mut t = Treasure::default();
        t.set_bonus_chance(1.);
        t.sync(at(9), 0., true, false, true);
        t.sync(at(10), 0.1, false, false, true);
        assert!(!t.show_bonus());
        t.sync(at(10), 0.2, false, true, true);
        assert!(!t.show_bonus());
        t.set_timing(1.66, 2., 2.5);
        t.sync(at(20), 1., true, false, true);
        t.sync(at(21), 1.1, false, false, true);
        assert!(t.show_bonus());
        t.sync(at(22), 1.2, false, false, false);
        assert!(!t.show_bonus());
        t.sync(at(40), 6., false, false, true);
        assert_eq!(t.visible, 40);
        assert!(!t.show_bonus());
        t.sync(at(0), 6.1, false, false, true);
        assert!(!t.show_bonus());
    }
    #[test]
    fn additional_coin_in_flight_can_unlock_extra_scene() {
        let mut t = Treasure::default();
        t.set_timing(1.66, 2., 2.5);
        t.set_bonus_chance(0.);
        t.sync(at(8), 0., true, false, true);
        t.sync(at(9), 0.1, false, false, true);
        assert!(!t.show_bonus());
        t.set_bonus_chance(1.);
        t.sync(at(10), 1.8, false, false, true);
        t.set_bonus_chance(0.);
        assert_eq!((t.visible, t.carry), (10, 1));
        assert!(t.active(4.55));
        t.sync(at(11), 4.55, false, false, true);
        assert_eq!(t.start, 0.1);
        t.sync(at(11), 4.61, false, false, true);
        assert!(!t.show_bonus());
        assert_eq!(t.start, 4.61);
    }
    #[test]
    fn preview_draws_once_per_click_at_the_current_chance() {
        let mut t = Treasure::default();
        t.set_timing(1.66, 2., 2.5);
        t.sync(at(9), 0., true, false, true);
        t.random_state = 42;
        let mut seed = t.random_state;
        for (i, chance) in [0., 1., 0.1, 0.52, 0.32, 0.5, 0.].into_iter().enumerate() {
            let now = i as f64 + 0.1;
            t.set_bonus_chance(chance);
            let expected = chance == 1.
                || (chance > 0.
                    && f64::from(unsafe { sdl3_sys::everything::SDL_randf_r(&mut seed) }) < chance);
            t.sync(at(9), now, false, true, true);
            assert!(t.preview);
            assert_eq!(t.show_bonus(), expected);
            t.set_bonus_chance(1. - chance);
            t.sync(at(9), now + 0.5, false, false, true);
            assert_eq!(t.show_bonus(), expected);
            assert_eq!(t.random_state, seed);
            assert_eq!(t.visible, 9);
        }
    }
    #[test]
    fn preview_does_not_consume_a_pending_bonus() {
        let mut t = Treasure::default();
        t.set_timing(1.66, 2., 2.5);
        t.sync(at(9), 0., true, false, true);
        t.set_bonus_chance(1.);
        t.sync(at(10), 0.1, false, false, true);
        t.set_bonus_chance(0.);
        t.sync(at(10), 0.2, false, true, true);
        assert!(t.preview && !t.show_bonus());
        t.sync(at(10), 2.9, false, false, true);
        assert!(!t.preview && t.show_bonus());
        t.sync(at(10), 4.6, false, false, true);
        assert_eq!((t.visible, t.pile.bodies.len(), t.carry), (10, 1, 1));
    }
    #[test]
    fn preview_finishes_its_tail_without_consuming_the_tenth_coin() {
        for skip in [false, true] {
            let mut t = Treasure::default();
            t.set_timing(1.66, 2., 2.5);
            t.set_bonus_chance(1.);
            t.sync(at(9), 0., true, false, true);
            t.sync(at(9), 0.1, false, true, true);
            assert!(t.show_bonus());
            t.set_bonus_chance(0.);
            if !skip {
                t.sync(at(9), 1.8, false, false, true);
                assert_eq!(t.pile.bodies.len(), 10);
            }
            t.sync(at(10), 3.2, false, false, true);
            assert!(t.preview && t.show_bonus() && t.active(4.5));
            assert_eq!((t.visible, t.pile.bodies.len()), (9, 9));
            t.sync(at(10), 4.7, false, false, true);
            assert!(!t.preview && !t.show_bonus());
            t.sync(at(10), 6.4, false, false, true);
            assert_eq!(
                (t.visible, t.pile.bodies.len(), t.pile.bodies[0].kind),
                (10, 1, 1)
            );
            t.sync(at(11), 6.5, true, false, true);
            assert!(!t.show_bonus());
        }
    }
}

#[cfg(test)]
mod timing_tests {
    use super::*;

    #[test]
    fn custom_drop_and_preview_obey_the_pack_frame() {
        let mut t = Treasure::default();
        let loot = Loot { total: 25, left: 1 };
        t.set_timing(1.6, 2.0, 0.);
        t.sync(loot, 0., true, false, true);
        t.sync(loot, 0.1, false, true, true);
        t.sync(loot, 1.6, false, false, true);
        assert!(t.dropping);
        assert_eq!(t.pile.bodies.len(), 7);
        t.sync(loot, 1.71, false, false, true);
        assert!(!t.dropping);
        assert_eq!(t.pile.bodies.len(), 8);
        t.sync(loot, 2.8, false, false, true);
        assert_eq!(t.pile.bodies.len(), 7);
        assert_eq!(t.visible, 25);
    }
}
