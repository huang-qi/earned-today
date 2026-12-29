//! All unlocks are decided here. The gallery can ask for a gift, never choose its result.
use super::{Collected, Ledger, DECK, SIZE, STEP};
use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const GRADES: [usize; SIZE] = [
    0, 0, 1, 1, 2, 0, 0, 1, 1, 2, 0, 0, 1, 1, 2, 0, 0, 1, 2, 3, 0, 0, 1, 2, 3, 0, 0, 1, 2, 3,
];
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Rewards {
    pub started: String,
    pub claimed: String,
    pub stamps: u8,
    pub wish: Option<String>,
    pub payday: u32,
    pub spring: Vec<String>,
    pub paid: u64,
    pub early: bool,
    pub settled: String,
    pub dry: BTreeMap<String, u8>,
    pub months: BTreeMap<String, Month>,
    pub moments: BTreeMap<String, Moment>,
    pub last_moment: Option<String>,
    pub visited: String,
    pub used: BTreeSet<String>,
    pub seconds: u64,
    pub serial: u64,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Month {
    pub visits: u32,
    pub gifts: u32,
    pub cards: u32,
    pub bonus: u32,
    pub roles: BTreeMap<String, u32>,
}
#[derive(Serialize, Deserialize)]
pub(super) struct Moment {
    pub date: String,
    pub actor: String,
}
fn roll(seed: &mut u64, n: usize) -> usize {
    unsafe { sdl3_sys::everything::SDL_rand_r(seed, n as i32) as usize }
}
fn daily(p: usize) -> Option<usize> {
    match p {
        0..=4 => Some(3),
        5..=24 => Some(2),
        25..=84 => Some(1),
        85..=229 => Some(0),
        _ => None,
    }
}
fn premium(p: usize, dry: u8) -> usize {
    if dry >= 5 || p < 50 {
        3
    } else if p < 350 {
        2
    } else {
        1
    }
}
impl Rewards {
    pub fn month(&mut self, day: NaiveDate) -> &mut Month {
        self.months
            .entry(day.format("%Y-%m").to_string())
            .or_default()
    }
    pub fn moment(&mut self, name: &str, day: NaiveDate, actor: &str) {
        let id = match name {
            "payday" => format!("{name}-{}", day.format("%Y-%m")),
            "may" | "national" | "year" | "return" | "holiday" | "anniversary" => {
                format!("{name}-{}", day.year())
            }
            _ => name.to_owned(),
        };
        if !self.moments.contains_key(&id) {
            self.moments.insert(
                id.clone(),
                Moment {
                    date: day.to_string(),
                    actor: actor.into(),
                },
            );
            self.last_moment = Some(id);
        }
    }
    // Only actual use creates visits, calendar souvenirs and playtime.
    pub fn visit(&mut self, day: NaiveDate, actor: &str) -> bool {
        let today = day.to_string();
        if self.visited > today {
            return false;
        }
        let new_role = !self.used.contains(actor);
        if new_role {
            self.used.insert(actor.into());
            if DECK.keys().all(|key| self.used.contains(key)) {
                self.moment("cast", day, actor);
            }
        }
        if self.visited == today {
            return new_role;
        }
        if self.started.is_empty() {
            self.started = today.clone()
        }
        self.visited = today.clone();
        let m = self.month(day);
        m.visits += 1;
        *m.roles.entry(actor.into()).or_default() += 1;
        if self.started.get(5..) == today.get(5..) && self.started != today {
            self.moment("anniversary", day, actor)
        }
        match (day.month(), day.day()) {
            (5, 1) => self.moment("may", day, actor),
            (9, 30) => self.moment("national", day, actor),
            (12, 31) => self.moment("year", day, actor),
            _ => {}
        }
        self.calendar(day, actor);
        true
    }
    pub fn calendar(&mut self, day: NaiveDate, actor: &str) {
        if self.payday != 0
            && (day.day() == self.payday
                || (day.day() < self.payday && day.succ_opt().is_some_and(|d| d.day() == 1)))
        {
            self.moment("payday", day, actor)
        }
        for (i, key) in ["holiday", "return"].iter().enumerate() {
            if self.spring.get(i) == Some(&day.to_string()) {
                self.moment(key, day, actor)
            }
        }
    }
}
impl Ledger {
    pub(super) fn gift(&mut self, day: NaiveDate, role: &str, seed: &mut u64) -> bool {
        let r = &mut self.rewards;
        let today = day.to_string();
        if r.claimed >= today || r.visited > today || !DECK.contains_key(role) {
            return false;
        }
        let first = r.claimed.is_empty();
        r.claimed = today;
        r.month(day).gifts += 1;
        if first {
            self.draw(role, day, 0, "首次开工", seed)
        } else if let Some(g) = daily(roll(seed, 1000)) {
            self.draw(role, day, g, "开工礼物", seed)
        } else {
            r.stamps += 1;
            if r.stamps >= 3 {
                r.stamps = 0;
                self.draw(role, day, 0, "集齐三枚印章", seed)
            }
        }
        true
    }
    fn draw(&mut self, role: &str, day: NaiveDate, grade: usize, source: &str, seed: &mut u64) {
        let Some(spec) = DECK.get(role) else { return };
        let mut pools: [Vec<String>; 4] = Default::default();
        let mut missing = false;
        for (i, g) in GRADES.iter().enumerate() {
            let id = format!("{}.{:02}", spec.uid, i + 1);
            if !self.cards.contains_key(&id) {
                pools[*g].push(id);
                missing = true
            }
        }
        // Prefer a higher grade. If none remain, fill the highest gap instead.
        let actual = (grade..4)
            .chain((0..grade).rev())
            .find(|&g| !pools[g].is_empty())
            .unwrap_or(grade);
        if !missing {
            for (i, &g) in GRADES.iter().enumerate() {
                if g == actual {
                    pools[g].push(format!("{}.{:02}", spec.uid, i + 1))
                }
            }
        }
        let pool = &pools[actual];
        let id = pool[roll(seed, pool.len())].clone();
        let date = day.to_string();
        let r = &mut self.rewards;
        if actual == 3 {
            r.dry.insert(role.into(), 0);
            r.moment("lucky", day, role);
        }
        if missing {
            r.serial = r.serial.max(self.cards.len() as u64) + 1;
            r.month(day).cards += 1;
        }
        let value = self.cards.entry(id.clone()).or_insert_with(|| Collected {
            first: date.clone(),
            latest: date.clone(),
            count: 0,
            source: source.into(),
            serial: r.serial,
        });
        value.latest = date;
        value.count += 1;
        self.last = Some(id);
        self.issued += 1;
    }
    fn advanced(&mut self, actor: &str, day: NaiveDate, early: bool, seed: &mut u64) {
        let target = self
            .rewards
            .wish
            .as_deref()
            .filter(|k| DECK.contains_key(*k))
            .unwrap_or(actor)
            .to_string();
        let dry = self.rewards.dry.entry(target.clone()).or_default();
        let grade = premium(roll(seed, 1000), *dry);
        let source = if *dry >= 5 {
            "第六次高级保底"
        } else if early {
            "五级战利品"
        } else {
            "五日收获"
        };
        *dry = (*dry + 1).min(5);
        self.draw(&target, day, grade, source, seed)
    }
    pub(super) fn credit(
        &mut self,
        units: u64,
        role: Option<&str>,
        day: NaiveDate,
        seed: &mut u64,
    ) {
        let Some(actor) = role.filter(|key| DECK.contains_key(*key)) else {
            return;
        };
        self.balance += units;
        if self.balance >= STEP {
            self.balance %= STEP;
            self.rewards.moment("vault", day, actor);
            if !self.rewards.early && self.rewards.settled < day.to_string() {
                self.advanced(actor, day, true, seed);
                self.rewards.early = true;
            }
        }
    }
    pub(super) fn close_day(&mut self, day: NaiveDate, role: Option<&str>, seed: &mut u64) -> bool {
        let Some(actor) = role.filter(|key| DECK.contains_key(*key)) else {
            return false;
        };
        if self.rewards.settled >= day.to_string() {
            return false;
        }
        self.rewards.settled = day.to_string();
        self.rewards.paid += 1;
        if self.rewards.paid == 100 {
            self.rewards.moment("hundred", day, actor)
        }
        if day.weekday() == Weekday::Mon {
            self.rewards.moment("monday", day, actor)
        }
        if self.rewards.paid % 5 == 0 {
            if !self.rewards.early {
                self.advanced(actor, day, false, seed)
            }
            self.rewards.early = false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_tables() {
        let mut daily_counts = [0; 5];
        let mut high = [0; 4];
        for p in 0..1000 {
            daily_counts[daily(p).unwrap_or(4)] += 1;
            high[premium(p, 0)] += 1;
            assert_eq!(premium(p, 5), 3)
        }
        assert_eq!(daily_counts, [145, 60, 20, 5, 770]);
        assert_eq!(high, [0, 650, 300, 50]);
        assert_eq!(
            [0, 1, 2, 3].map(|g| GRADES.iter().filter(|&&x| x == g).count()),
            [12, 9, 6, 3]
        );
    }
    #[test]
    fn cast_moment_requires_each_featured_role() {
        let mut r = Rewards::default();
        let day = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        for role in ["cat", "fox", "forest", "forest"] {
            r.visit(day, role);
            assert!(!r.moments.contains_key("cast"));
        }
        r.visit(day, "autumn");
        assert_eq!(r.moments["cast"].actor, "autumn");
    }
    #[test]
    fn grade_and_completion() {
        let mut l = Ledger::default();
        let mut seed = 1;
        let day = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        for _ in 0..30 {
            l.draw("cat", day, 0, "开工礼物", &mut seed)
        }
        assert_eq!(l.cards.len(), 30);
        assert_eq!(l.rewards.serial, 30);
        l.draw("cat", day.succ_opt().unwrap(), 3, "开工礼物", &mut seed);
        let c = &l.cards[l.last.as_ref().unwrap()];
        assert_eq!(
            (c.count, c.first.as_str(), c.latest.as_str()),
            (2, "2026-12-01", "2026-12-02")
        );
        assert_eq!(l.rewards.month(day).cards, 30)
    }
}
