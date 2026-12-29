use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};
mod preferences;
pub use preferences::{appearances, Prefs};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Plan {
    pub amount: f64,
    pub annual: bool,
    pub all_day: bool,
    pub weekdays: Vec<u8>,
    pub start: u16,
    pub end: u16,
    pub lunch: bool,
    pub pause: u16,
    pub resume: u16,
    pub coin_cents: u64,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            amount: 17600.,
            annual: false,
            all_day: false,
            weekdays: (0..5).collect(),
            start: 540,
            end: 1080,
            lunch: true,
            pause: 720,
            resume: 780,
            coin_cents: 100,
        }
    }
}

pub fn hm(m: u16) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}
pub fn time_field(raw: &str) -> Option<u16> {
    if let Some((h, m)) = raw.split_once(':') {
        if !(1..=2).contains(&h.len()) || m.len() != 2 || m.contains(':') {
            return None;
        }
    }
    let s = raw.replace(':', "");
    if !(3..=4).contains(&s.len()) || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = s.parse::<u16>().ok()?;
    (n / 100 < 24 && n % 100 < 60).then_some(n / 100 * 60 + n % 100)
}
pub fn amount(raw: &str) -> Option<f64> {
    let s = raw
        .trim()
        .replace([',', '，', '¥', '￥'], "")
        .to_lowercase();
    if let Some(n) = s.strip_suffix(['w', '万']) {
        Some(n.parse::<f64>().ok()? * 10000.)
    } else {
        s.parse().ok()
    }
}
pub fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',')
        }
        out.push(ch)
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loot {
    pub total: u64,
    pub left: u64,
}
impl Loot {
    pub fn digit(self, i: usize) -> usize {
        (self.total / [1, 10, 100, 1000][i] % 10) as usize
    }
    pub fn convert(units: u64, base: u64) -> Self {
        let cents = units / 100;
        Self {
            total: cents / base,
            left: base - cents % base,
        }
    }
}
#[derive(Debug)]
pub struct Reading {
    pub units: u64,
    pub progress: f64,
    pub status: &'static str,
    pub hint: String,
    pub loot: Loot,
    pub next_seconds: Option<u64>,
}
impl Reading {
    // The action pose still uses the precise schedule state.
    pub fn badge(&self) -> Option<&'static str> {
        match self.status {
            "全天均摊" => None,
            "上班中" | "午休中" => Some(self.status),
            _ => Some("休息中"),
        }
    }
    pub fn active(&self) -> bool {
        matches!(self.status, "上班中" | "全天均摊")
    }
}
impl Plan {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(self.amount > 0. && self.amount <= 999999999.) {
            return Err("工资范围为 0 到 999999999 元，请输入正数");
        }
        if !matches!(self.coin_cents, 10 | 100 | 1000) {
            return Err("请选择有效的面值");
        }
        if self.all_day {
            return Ok(());
        }
        if !self.weekdays.iter().any(|&d| d < 7) {
            return Err("请至少选择一个工作日");
        }
        if self.start >= self.end || self.end >= 1440 {
            return Err("下班应晚于上班，暂不支持跨夜班");
        }
        if self.lunch
            && !(self.start < self.pause && self.pause < self.resume && self.resume < self.end)
        {
            return Err("请把午休起止时间设在工作时段内");
        }
        Ok(())
    }
    // Both the draft and the live widget use the same monthly divisor.
    fn paid_days(&self, day: NaiveDate) -> u64 {
        let first = day.with_day(1).unwrap();
        let days = (28..=31)
            .rev()
            .find(|&d| first.with_day(d).is_some())
            .unwrap();
        if self.all_day {
            return days as u64;
        }
        let start = first.weekday().num_days_from_monday();
        (0..days)
            .filter(|i| self.weekdays.contains(&(((start + i) % 7) as u8)))
            .count() as u64
    }
    pub fn estimate(&self, day: NaiveDate) -> String {
        let count = self.paid_days(day);
        let monthly = if self.annual {
            self.amount / 12.
        } else {
            self.amount
        };
        let daily = monthly / count as f64;
        let hours = if self.all_day {
            24.
        } else {
            let pause = if self.lunch {
                self.resume - self.pause
            } else {
                0
            };
            (self.end - self.start - pause) as f64 / 60.
        };
        let interval = hours * 36. * self.coin_cents as f64 / daily;
        let pace = if daily * 100. < self.coin_cents as f64 {
            "日均不足一枚".to_string()
        } else if interval < 1. {
            "每秒多枚".to_string()
        } else if interval < 60. {
            format!("约 {:.1} 秒一枚", interval)
        } else {
            format!("约 {:.1} 分钟一枚", interval / 60.)
        };
        format!("本月 {count} 天  ·  日均 ¥{daily:.2}  ·  {pace}")
    }
    pub fn read(&self, now: NaiveDateTime) -> Reading {
        self.read_time(now, false)
    }
    // Include the final millisecond of an all-day plan when closing a day.
    pub fn closing_loot(&self, day: NaiveDate) -> u64 {
        self.read_time(day.and_hms_opt(23, 59, 59).unwrap(), true)
            .loot
            .total
    }
    fn read_time(&self, now: NaiveDateTime, closing: bool) -> Reading {
        let minute = now.hour() as u16 * 60 + now.minute() as u16;
        let ms = if closing {
            86_400_000
        } else {
            now.num_seconds_from_midnight() as u64 * 1000 + now.nanosecond() as u64 / 1_000_000
        };
        let count = self.paid_days(now.date());
        let mut elapsed = ms;
        let mut duration = 86_400_000u64;
        let (status, hint) = if self.all_day {
            ("全天均摊", "全天均摊".into())
        } else if !self
            .weekdays
            .contains(&(now.weekday().num_days_from_monday() as u8))
        {
            elapsed = 0;
            ("休息日", "今天休息".into())
        } else {
            duration = (self.end - self.start) as u64 * 60000;
            elapsed = ms.saturating_sub(self.start as u64 * 60000).min(duration);
            if self.lunch {
                let gap = (self.resume - self.pause) as u64 * 60000;
                duration -= gap;
                elapsed -= ms.saturating_sub(self.pause as u64 * 60000).min(gap);
            }
            if minute < self.start {
                ("未上班", format!("{} 开工", hm(self.start)))
            } else if minute >= self.end {
                ("已下班", "今天收工啦".into())
            } else if self.lunch && (self.pause..self.resume).contains(&minute) {
                ("午休中", format!("{} 继续", hm(self.resume)))
            } else {
                let left = self.end - minute;
                ("上班中", format!("距下班 {}:{:02}", left / 60, left % 60))
            }
        };
        // Use integer arithmetic at the display precision, including high salaries.
        let income = (self.amount * 10000.).round() as u128;
        let divisor = duration as u128 * count as u128 * if self.annual { 12 } else { 1 };
        let units = (income * elapsed as u128 / divisor) as u64;
        let loot = Loot::convert(units, self.coin_cents);
        let next_seconds = if income > 0 && matches!(status, "全天均摊" | "上班中") {
            // Invert the integer calculation so the clock and drop agree at the boundary.
            let threshold = (loot.total as u128 + 1) * self.coin_cents as u128 * 100;
            let due = (threshold * divisor).div_ceil(income);
            let before_break = if self.all_day {
                duration - 1
            } else if self.lunch && minute < self.pause {
                (self.pause - self.start) as u64 * 60000
            } else {
                duration
            };
            (due <= before_break as u128).then(|| ((due as u64) - elapsed).div_ceil(1000))
        } else {
            None
        };
        Reading {
            units,
            progress: elapsed as f64 / duration as f64,
            status,
            hint,
            loot,
            next_seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(d: u32, h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 4, d)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap()
    }
    #[test]
    fn countdown_stops_at_breaks_and_matches_the_next_coin() {
        let mut p = Plan::default();
        assert_eq!(p.read(at(1, 9, 0)).next_seconds, Some(36));
        assert_eq!(
            p.read(at(1, 9, 0) + chrono::Duration::milliseconds(35999))
                .next_seconds,
            Some(1)
        );
        assert_eq!(
            p.read(at(1, 9, 0) + chrono::Duration::seconds(36))
                .loot
                .total,
            1
        );
        assert_eq!(p.read(at(1, 12, 10)).next_seconds, None);
        assert_eq!(p.read(at(5, 9, 0)).next_seconds, None);
        assert!(p.estimate(at(1, 9, 0).date()).contains("日均 ¥800.00"));
        p.amount = 17500.;
        assert_eq!(
            p.read(at(1, 11, 59) + chrono::Duration::seconds(59))
                .next_seconds,
            None
        );
        p.all_day = true;
        p.amount = 2592000.;
        assert_eq!(
            p.read(at(1, 23, 59) + chrono::Duration::seconds(59))
                .next_seconds,
            None
        );
    }
    #[test]
    fn shift() {
        let plan = Plan::default();
        for (h, m, amount, status) in [
            (8, 59, 0, "未上班"),
            (9, 0, 0, "上班中"),
            (12, 0, 300, "午休中"),
            (12, 59, 300, "午休中"),
            (13, 0, 300, "上班中"),
            (15, 0, 500, "上班中"),
            (18, 0, 800, "已下班"),
            (23, 59, 800, "已下班"),
        ] {
            let r = plan.read(at(1, h, m));
            assert_eq!((r.units, r.status), (amount * 10000, status));
        }
    }
    #[test]
    fn badge_follows_schedule_only() {
        let p = Plan::default();
        for (day, hour, badge) in [
            (1, 8, "休息中"),
            (1, 9, "上班中"),
            (1, 12, "午休中"),
            (1, 13, "上班中"),
            (1, 18, "休息中"),
            (5, 11, "休息中"),
        ] {
            assert_eq!(p.read(at(day, hour, 0)).badge(), Some(badge));
        }
        assert!(Plan { all_day: true, ..p }
            .read(at(5, 11, 0))
            .badge()
            .is_none());
    }
    #[test]
    fn weekend_midnight_and_lunch() {
        assert_eq!(Plan::default().read(at(5, 12, 0)).units, 0);
        let p = Plan {
            all_day: true,
            ..Default::default()
        };
        assert_eq!(p.read(at(5, 12, 0)).units, 2_933_333);
        assert_eq!(p.read(at(6, 0, 0)).units, 0);
        assert_eq!(
            Plan {
                lunch: false,
                ..Default::default()
            }
            .read(at(1, 12, 0))
            .units,
            2_666_666
        );
    }
    #[test]
    fn months() {
        for year in [2024, 2026] {
            for month in 1..=12 {
                for annual in [true, false] {
                    for all_day in [true, false] {
                        let p = Plan {
                            annual,
                            all_day,
                            amount: if annual { 211200. } else { 17600. },
                            weekdays: vec![2, 3, 5],
                            ..Default::default()
                        };
                        let sum: u64 = (1..=31)
                            .filter_map(|d| NaiveDate::from_ymd_opt(year, month, d))
                            .map(|d| p.read(d.and_hms_milli_opt(23, 59, 59, 999).unwrap()).units)
                            .sum();
                        assert!((175999960..=176000000).contains(&sum));
                    }
                }
            }
        }
    }
    #[test]
    fn validate_and_parse() {
        assert_eq!(amount("1.8万"), Some(18000.));
        assert_eq!(amount("1W"), Some(10000.));
        assert_eq!(amount("￥36，000"), Some(36000.));
        assert_eq!(time_field("9:30"), Some(570));
        assert_eq!(time_field("930"), Some(570));
        assert_eq!(time_field("10:2"), None);
        assert_eq!(time_field("2400"), None);
        for plan in [
            Plan {
                start: 1100,
                ..Default::default()
            },
            Plan {
                amount: 0.,
                ..Default::default()
            },
            Plan {
                weekdays: vec![],
                ..Default::default()
            },
            Plan {
                resume: 720,
                ..Default::default()
            },
        ] {
            assert!(plan.validate().is_err())
        }
    }
    #[test]
    fn high_salary_and_decimal() {
        let r = Plan {
            amount: 999999999.,
            weekdays: vec![0],
            coin_cents: 10,
            ..Default::default()
        }
        .read(
            NaiveDate::from_ymd_opt(2026, 2, 2)
                .unwrap()
                .and_hms_opt(18, 0, 0)
                .unwrap(),
        );
        assert_eq!(r.units, 2_499_999_997_500);
        assert_eq!(r.loot.total, 2_499_999_997);
        assert_eq!((r.loot.total / 10000, r.loot.left), (249999, 5));
        assert_eq!([0, 1, 2, 3].map(|i| r.loot.digit(i)), [7, 9, 9, 9]);
    }
}
