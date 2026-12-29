//! Local collection and desktop integration. UI previews never advance the ledger.
use crate::model::{self, Plan, Prefs};
mod rewards;
use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::PathBuf,
    sync::LazyLock,
};

const PRINTS: &[(&str, &str, &str, &str)] = include!(concat!(env!("OUT_DIR"), "/print_sources.rs"));
const STEP: u64 = 10_000;
const SIZE: usize = 30;
const PAGE: &str = include_str!(concat!(env!("OUT_DIR"), "/album.html"));
#[derive(Deserialize)]
struct Role {
    uid: String,
}
static DECK: LazyLock<BTreeMap<String, Role>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../resources/album/index.json")).unwrap());

pub(crate) fn actor(skin: &str) -> Option<String> {
    // Unknown skins can use a display fallback, but never earn its cards.
    if DECK.contains_key(skin) {
        return Some(skin.to_owned());
    }
    let (source, id) = skin.split_once(':')?;
    if !matches!(source, "local" | "github") {
        return None;
    }
    let identity = id.split_once(':')?;
    DECK.iter()
        .find(|(_, role)| role.uid.rsplit_once('.') == Some(identity))
        .map(|(k, _)| k.clone())
}
#[derive(Debug, Serialize, Deserialize)]
struct Collected {
    first: String,
    latest: String,
    count: u64,
    #[serde(default)]
    serial: u64,
    #[serde(default)]
    source: String,
}
#[derive(Serialize, Deserialize)]
struct Cursor {
    day: String,
    high: u64,
    plan: String,
    role: Option<String>,
}
#[derive(Default, Serialize, Deserialize)]
struct Ledger {
    cursor: Option<Cursor>,
    balance: u64,
    #[serde(default)]
    rewards: rewards::Rewards,
    cards: BTreeMap<String, Collected>,
    last: Option<String>,
    #[serde(skip)]
    issued: u64,
}

impl Ledger {
    // Store a checkpoint at day, plan and role boundaries and every award. The
    // high-water mark recovers intervening partial progress on the next launch.
    fn advance(
        &mut self,
        plan: &Plan,
        role: Option<&str>,
        now: NaiveDateTime,
        total: u64,
        hash: &str,
        seed: &mut u64,
    ) -> bool {
        let date = now.date();
        let mut save = false;
        if let Some(mut cursor) = self.cursor.take() {
            let Ok(mut day) = cursor.day.parse::<NaiveDate>() else {
                self.cursor = Some(cursor);
                return false;
            };
            if date < day {
                self.cursor = Some(cursor);
                return false;
            }
            if cursor.plan == hash {
                while day < date {
                    let closing = plan.closing_loot(day);
                    self.credit(
                        closing.saturating_sub(cursor.high),
                        cursor.role.as_deref(),
                        day,
                        seed,
                    );
                    if plan.all_day
                        || plan
                            .weekdays
                            .contains(&(day.weekday().num_days_from_monday() as u8))
                    {
                        self.close_day(day, cursor.role.as_deref(), seed);
                    }
                    cursor.high = 0;
                    day = day.succ_opt().unwrap();
                    save = true;
                }
                let delta = total.saturating_sub(cursor.high);
                if delta > 0 {
                    self.credit(delta, cursor.role.as_deref(), date, seed);
                    cursor.high = total;
                }
                if !plan.all_day
                    && plan
                        .weekdays
                        .contains(&(date.weekday().num_days_from_monday() as u8))
                    && now.num_seconds_from_midnight() >= u32::from(plan.end) * 60
                {
                    save |= self.close_day(date, cursor.role.as_deref(), seed);
                }
                // An appearance change must not lower today's high-water mark
                // after the clock moved backwards.
                if !save && cursor.role.as_deref() != role {
                    cursor.role = role.map(str::to_owned);
                    self.cursor = Some(cursor);
                    return true;
                }
                if !save {
                    self.cursor = Some(cursor);
                    return false;
                }
            }
        }
        // Starting or changing a schedule after closing must not manufacture a paid day.
        if !plan.all_day
            && now.num_seconds_from_midnight() >= u32::from(plan.end) * 60
            && self.rewards.settled < date.to_string()
        {
            self.rewards.settled = date.to_string();
        }
        self.cursor = Some(Cursor {
            day: date.to_string(),
            high: total,
            plan: hash.to_owned(),
            role: role.map(str::to_owned),
        });
        true
    }
}
fn path() -> PathBuf {
    model::appearances().with_file_name("album.json")
}
fn save(book: &Ledger) -> io::Result<()> {
    let file = path();
    fs::create_dir_all(file.parent().unwrap())?;
    let temp = file.with_extension("json.tmp");
    let mut opts = fs::OpenOptions::new();
    opts.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&temp)?;
    f.write_all(&serde_json::to_vec(book)?)?;
    f.sync_all()?;
    drop(f);
    fs::rename(temp, file)
}

pub struct Album {
    sent_cards: std::cell::Cell<Option<usize>>,
    ledger: Ledger,
    role: Option<String>,
    hash: String,
    seed: u64,
    blocked: bool,
    retry_since: Option<std::time::Instant>,
    fresh: Option<std::time::Instant>,
    tick: std::time::Instant,
    pending_stats: bool,
    available: bool,
    reveal: Option<bool>,
}
impl Album {
    pub fn new(prefs: &Prefs, now: NaiveDateTime, total: u64) -> Self {
        let state = match fs::read(path()) {
            Ok(bytes) => serde_json::from_slice(&bytes).ok(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Some(Ledger::default()),
            Err(_) => None,
        };
        let mut a = Self {
            sent_cards: std::cell::Cell::new(None),
            blocked: state.is_none(),
            ledger: state.unwrap_or_default(),
            role: None,
            hash: String::new(),
            seed: unsafe { sdl3_sys::everything::SDL_GetPerformanceCounter() },
            retry_since: None,
            fresh: None,
            tick: std::time::Instant::now(),
            pending_stats: false,
            available: false,
            reveal: None,
        };
        // Stable chronological numbers for pre-0.12 cards. Leave ownership and dates intact.
        let mut legacy: Vec<_> = a
            .ledger
            .cards
            .iter_mut()
            .filter(|(_, c)| c.serial == 0)
            .collect();
        legacy.sort_by_key(|(_, c)| c.first.clone());
        for (_, card) in legacy {
            a.ledger.rewards.serial += 1;
            card.serial = a.ledger.rewards.serial;
            card.source = "五级战利品".into();
            a.pending_stats = true;
        }
        a.configure(prefs, now, total);
        a
    }
    pub fn configure(&mut self, prefs: &Prefs, now: NaiveDateTime, total: u64) {
        self.role = actor(&prefs.skin);
        self.hash = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&prefs.plan).unwrap())
        );
        self.sample(prefs, now, total);
    }
    pub fn sample(&mut self, prefs: &Prefs, now: NaiveDateTime, total: u64) {
        if self.blocked || prefs.demo {
            self.tick = std::time::Instant::now();
            return;
        }
        let day = now.date();
        let r = &mut self.ledger.rewards;
        let mut changed = false;
        if let Some(role) = self.role.as_deref() {
            if self
                .ledger
                .cursor
                .as_ref()
                .is_none_or(|c| c.day <= day.to_string())
            {
                changed = r.visit(day, role);
                let elapsed = self.tick.elapsed().as_secs();
                if elapsed >= 60 {
                    self.tick = std::time::Instant::now();
                    r.seconds += elapsed.min(65);
                    if r.seconds >= 360000 {
                        r.moment("hours", day, role)
                    }
                    self.pending_stats = true;
                    changed = true;
                }
            }
        } else {
            self.tick = std::time::Instant::now()
        }
        self.available = self.role.is_some()
            && r.claimed < day.to_string()
            && self
                .ledger
                .cursor
                .as_ref()
                .is_none_or(|c| c.day <= day.to_string());
        let old = self.ledger.balance;
        let serial = self.ledger.issued;
        let saved = self.ledger.advance(
            &prefs.plan,
            self.role.as_deref(),
            now,
            total,
            &self.hash,
            &mut self.seed,
        );
        let saved = saved || changed;
        let gained = self.ledger.issued != serial;
        let was_unsaved = self.retry_since.is_some();
        let retry = self
            .retry_since
            .is_some_and(|last| last.elapsed().as_secs() >= 15);
        if saved || gained || retry {
            self.flush();
            if gained && !prefs.private && !prefs.mini && !prefs.reduced {
                self.fresh = Some(std::time::Instant::now())
            }
        }
        if saved
            || gained
            || old != self.ledger.balance
            || was_unsaved != self.retry_since.is_some()
        {
            self.refresh(prefs, now)
        }
    }
    fn flush(&mut self) {
        self.retry_since = save(&self.ledger).err().map(|_| std::time::Instant::now());
        self.pending_stats = self.retry_since.is_some();
    }
    pub fn record_bonus(&mut self, prefs: &Prefs) {
        if !self.blocked && !prefs.demo && self.role.is_some() {
            self.ledger
                .rewards
                .month(chrono::Local::now().date_naive())
                .bonus += 1;
            self.pending_stats = true;
        }
    }
    pub fn gift_ready(&self, prefs: &Prefs) -> bool {
        self.available
            && !self.blocked
            && self.retry_since.is_none()
            && !prefs.demo
            && !prefs.private
    }
    fn target(&self) -> Option<&str> {
        self.ledger
            .rewards
            .wish
            .as_deref()
            .filter(|id| DECK.contains_key(*id))
            .or(self.role.as_deref())
    }
    pub fn command(&mut self, prefs: &Prefs, now: NaiveDateTime, cmd: &str) {
        if self.blocked || prefs.demo || prefs.private || self.retry_since.is_some() {
            return;
        }
        self.sample(prefs, now, prefs.plan.read(now).loot.total);
        let Some(role) = self.role.as_deref() else {
            return;
        };
        let day = now.date();
        if self.retry_since.is_some()
            || self
                .ledger
                .cursor
                .as_ref()
                .is_some_and(|c| c.day > day.to_string())
        {
            return;
        }
        let target = self.target().unwrap_or(role).to_owned();
        let r = &mut self.ledger.rewards;
        if cmd == "gift" {
            let before = self.ledger.issued;
            if !self.ledger.gift(day, &target, &mut self.seed) {
                return;
            }
            self.available = false;
            self.reveal = Some(before != self.ledger.issued);
        } else if let Some(key) = cmd.strip_prefix("wish:") {
            if key.is_empty() {
                r.wish = None
            } else if DECK.contains_key(key) {
                r.wish = Some(key.into())
            } else {
                return;
            }
        } else if let Some(key) = cmd.strip_prefix("dates:") {
            let Some((pay, dates)) = key.split_once(':') else {
                return;
            };
            let Ok(n) = pay.parse::<u32>() else { return };
            if n > 31 {
                return;
            }
            if dates.is_empty() {
                r.spring.clear()
            } else {
                let Some((leave, back)) = dates.split_once(',') else {
                    return;
                };
                let (Ok(leave), Ok(back)) = (leave.parse::<NaiveDate>(), back.parse::<NaiveDate>())
                else {
                    return;
                };
                if leave >= back {
                    return;
                }
                r.spring = vec![leave.to_string(), back.to_string()];
            }
            r.payday = n;
            r.calendar(day, role);
        } else if cmd == "finish"
            && !prefs.plan.all_day
            && now.num_seconds_from_midnight() / 60 == u32::from(prefs.plan.end)
            && prefs
                .plan
                .weekdays
                .contains(&(day.weekday().num_days_from_monday() as u8))
        {
            if r.moments.contains_key("exit") {
                return;
            }
            r.moment("exit", day, role);
        } else {
            return;
        }
        self.flush();
        if self.retry_since.is_some() {
            self.reveal = None
        }
        if window::visible() {
            self.refresh(prefs, now);
            self.reveal = None;
        }
    }
    pub fn gift_button(&self, prefs: &Prefs) -> bool {
        self.gift_ready(prefs) && !self.has_fresh_card()
    }
    fn has_fresh_card(&self) -> bool {
        self.fresh.is_some_and(|v| v.elapsed().as_secs() < 3)
    }
    pub fn label(&self, private: bool) -> String {
        if private {
            return "图鉴".into();
        }
        if self.blocked || self.retry_since.is_some() {
            return "存档异常".into();
        }
        if self.has_fresh_card() {
            return "新卡入藏".into();
        }
        if self.available {
            return "开工礼物".into();
        }
        if self.ledger.cards.is_empty() {
            "收工图鉴".into()
        } else {
            format!("图鉴 {} 张", self.ledger.cards.len())
        }
    }
    // Forecast on the same daily floors as the ledger. Stop after one quarter
    // rather than implying a precise date far beyond the current schedule.
    fn projected_day(&self, prefs: &Prefs, now: NaiveDateTime) -> Option<NaiveDate> {
        if prefs.private
            || prefs.demo
            || self.role.is_none()
            || self.blocked
            || self.retry_since.is_some()
        {
            return None;
        }
        let mut left = STEP - self.ledger.balance % STEP;
        let mut day = now.date();
        let mut paid = prefs.plan.read(now).loot.total;
        if let Some(cursor) = &self.ledger.cursor {
            if cursor.day.parse::<NaiveDate>().ok()? > day {
                return None;
            }
            paid = paid.max(cursor.high);
        }
        for _ in 0..90 {
            let available = prefs.plan.closing_loot(day).saturating_sub(paid);
            if available >= left {
                return Some(day);
            }
            left -= available;
            day = day.succ_opt()?;
            paid = 0;
        }
        None
    }
    // A view opens with a full snapshot. Frequent balance updates reuse it
    // until another unique card arrives or the user switches privacy.
    fn owned_prints(&self, hidden: bool) -> Option<BTreeMap<&'static str, &'static str>> {
        if hidden {
            self.sent_cards.set(None);
            return None;
        }
        let count = self.ledger.cards.len();
        if self.sent_cards.replace(Some(count)) == Some(count) {
            return None;
        }
        Some(
            PRINTS
                .iter()
                .filter_map(|&(key, role, no, data)| {
                    let id = format!("{}.{no}", DECK.get(role)?.uid);
                    self.ledger.cards.contains_key(&id).then_some((key, data))
                })
                .collect(),
        )
    }
    fn state(&self, prefs: &Prefs, now: NaiveDateTime) -> String {
        let secret = prefs.private;
        serde_json::json!({
            "prints":self.owned_prints(secret),
            "actor": self.role,
            "grades":rewards::GRADES,
            "target": if secret {self.role.as_deref()}else{self.target()},
            "ready":self.gift_ready(prefs),
            "revealGift":!secret && self.reveal.is_some(),
            "wonCard": !secret && self.reveal==Some(true),
            "rewards":(!secret && !prefs.demo).then_some(&self.ledger.rewards),
            "day": now.date().to_string(),
            "private": secret,
            "reduced":prefs.reduced,
            "demo": prefs.demo,
            "projected": self.projected_day(prefs,now).map(|d|d.to_string()),
            "balance": (!secret).then_some(self.ledger.balance),
            "cards": (!secret).then_some(&self.ledger.cards),
            "last": (!secret).then_some(&self.ledger.last),
            "error": self.blocked || self.retry_since.is_some(),
            "canReveal": !secret && !prefs.demo
        })
        .to_string()
    }
    pub fn open(&mut self, prefs: &Prefs) {
        let now = chrono::Local::now().naive_local();
        self.sample(prefs, now, prefs.plan.read(now).loot.total);
        self.sent_cards.set(None);
        let state = self.state(prefs, now);
        window::open(PAGE, &state);
        self.reveal = None;
    }
    pub fn refresh(&self, prefs: &Prefs, now: NaiveDateTime) {
        if window::visible() {
            window::update(&self.state(prefs, now))
        }
    }
}
impl Drop for Album {
    fn drop(&mut self) {
        if self.pending_stats && !self.blocked {
            self.flush()
        }
    }
}
#[cfg(any(target_os = "macos", test))]
fn snapshot_cents(prefs: &Prefs, now: NaiveDateTime) -> Option<u64> {
    (!prefs.private && !prefs.demo).then(|| prefs.plan.read(now).units / 100)
}
#[cfg(target_os = "macos")]
impl Album {
    pub fn poll(&mut self, prefs: &Prefs) -> bool {
        window::poll_amount(prefs);
        if let Some(cmd) = window::command() {
            self.command(prefs, chrono::Local::now().naive_local(), &cmd);
            return true;
        }
        false
    }
}

#[cfg(target_os = "macos")]
mod window {
    use std::ffi::{c_char, CString};
    extern "C" {
        fn album_open(html: *const c_char, state: *const c_char);
        fn album_update(state: *const c_char);
        fn album_visible() -> bool;
        fn album_take_command(dst: *mut u8, capacity: usize) -> bool;
        fn album_take_amount_request() -> u32;
        fn album_amount(request: u32, cents: i64);
    }
    pub(super) fn command() -> Option<String> {
        let mut bytes = [0u8; 96];
        if !unsafe { album_take_command(bytes.as_mut_ptr(), bytes.len()) } {
            return None;
        }
        let n = bytes.iter().position(|&b| b == 0)?;
        String::from_utf8(bytes[..n].to_vec()).ok()
    }
    pub(super) fn poll_amount(prefs: &crate::model::Prefs) {
        let request = unsafe { album_take_amount_request() };
        if request != 0 {
            let cents = super::snapshot_cents(prefs, chrono::Local::now().naive_local());
            unsafe { album_amount(request, cents.map_or(-1, |n| n as i64)) }
        }
    }
    pub fn open(page: &str, state: &str) {
        let html = CString::new(page).unwrap();
        let data = CString::new(state).unwrap();
        unsafe { album_open(html.as_ptr(), data.as_ptr()) }
    }
    pub fn visible() -> bool {
        unsafe { album_visible() }
    }
    pub fn update(state: &str) {
        let data = CString::new(state).unwrap();
        unsafe { album_update(data.as_ptr()) }
    }
}
#[cfg(not(target_os = "macos"))]
mod window {
    pub fn open(page: &str, state: &str) {
        let file = super::path().with_file_name("album-view.html");
        let Ok(mut value) = serde_json::from_str::<serde_json::Value>(state) else {
            return;
        };
        value["canReveal"] = false.into();
        let html = page.replace("__STATE__", &value.to_string().replace('<', "\\u003c"));
        if std::fs::create_dir_all(file.parent().unwrap()).is_err()
            || std::fs::write(&file, html).is_err()
        {
            return;
        }
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer.exe")
            .arg(&file)
            .spawn();
        #[cfg(not(windows))]
        let _ = std::process::Command::new("xdg-open").arg(&file).spawn();
    }
    pub fn visible() -> bool {
        false
    }
    pub fn update(_: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    fn at(day: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, day)
            .unwrap()
            .and_time(NaiveTime::from_hms_opt(12, 0, 0).unwrap())
    }
    fn prefs() -> Prefs {
        let mut p = Prefs {
            skin: "cat".into(),
            demo: false,
            ..Prefs::default()
        };
        p.plan.all_day = true;
        p.plan.amount = 24800.;
        p
    }

    #[test]
    fn salary_stays_out_of_the_window_until_requested() {
        let mut p = prefs();
        let a = Album::new(&p, at(4), 400);
        let state: serde_json::Value = serde_json::from_str(&a.state(&p, at(4))).unwrap();
        assert!(state.get("amount").is_none());
        assert_eq!(snapshot_cents(&p, at(4)), Some(40000));
        p.private = true;
        assert_eq!(snapshot_cents(&p, at(4)), None);
        p.private = false;
        p.demo = true;
        assert_eq!(snapshot_cents(&p, at(4)), None);
    }
    #[test]
    fn every_card_has_one_stable_identity() {
        let index: serde_json::Value =
            serde_json::from_str(include_str!("../resources/album/index.json")).unwrap();
        let mut ids = std::collections::BTreeSet::new();
        for (key, spec) in DECK.iter() {
            assert!(PAGE.contains(&format!("'{key}':'data:image/webp;base64,")));
            let cards = index[key]["cards"].as_array().unwrap();
            assert_eq!(cards.len(), SIZE);
            for (i, c) in cards.iter().enumerate() {
                assert_eq!(c["id"], format!("{}.{:02}", spec.uid, i + 1));
                assert_eq!(c["layout"], i);
                assert!(ids.insert(c["id"].as_str().unwrap()));
            }
        }
        assert_eq!(ids.len(), 120);
        for s in &crate::theme::SKINS {
            assert_eq!(actor(s.id).as_deref(), Some(s.id))
        }
        assert_eq!(actor("forest"), actor("github:demo.forest:rabbit"));
        assert_eq!(actor("fox"), actor("local:legacy.pond:fox"));
        assert!(actor("local:legacy:pond.cat").is_none());
    }
    #[test]
    fn unlisted_appearances_do_not_collect_fallback_rewards() {
        let mut p = prefs();
        p.skin = "local:other:new".into();
        let mut a = Album::new(&p, at(1), 0);
        assert!(!a.gift_ready(&p));
        a.command(&p, at(1), "gift");
        p.skin = "unknown".into();
        a.configure(&p, at(2), 400);
        a.sample(&p, at(17), 0);
        assert!(a.ledger.cards.is_empty());
        assert_eq!(a.ledger.balance, 0);
        assert_eq!(a.ledger.rewards.paid, 0);
    }
    #[test]
    fn no_history_then_cross_day_unlock_and_restart() {
        let p = prefs();
        // 800 units/day. 12 days + 400 units on day 13.
        let mut a = Album::new(&p, at(1), 0);
        a.sample(&p, at(13), 399);
        assert_eq!(a.ledger.balance, 9999);
        a.sample(&p, at(13), 400);
        let id = a.ledger.last.clone().unwrap();
        assert!(id.starts_with("legacy.pond.cat."));
        assert_eq!(a.ledger.cards[&id].first, "2026-12-13");
        assert_eq!(a.ledger.balance, 0);
        let b = Album::new(&p, at(13), 401);
        assert_eq!((b.ledger.cards.len(), b.ledger.balance), (3, 1));
        let c = Album::new(&p, at(15), 20);
        assert_eq!(c.ledger.balance, 1220);
    }
    #[test]
    fn switching_roles_after_a_clock_rollback_does_not_pay_again() {
        let mut p = prefs();
        let mut a = Album::new(&p, at(1), 100);
        a.sample(&p, at(1), 240);
        p.skin = "fox".into();
        a.configure(&p, at(1), 190);
        a.sample(&p, at(1), 240);
        assert_eq!(a.ledger.balance, 140);
    }

    #[test]
    fn estimate_follows_calendar_and_stays_private() {
        let mut p = prefs();
        let mut a = Album::new(&p, at(1), 400);
        assert_eq!(a.projected_day(&p, at(1)), Some(at(13).date()));
        a.ledger.balance = 9601;
        assert_eq!(a.projected_day(&p, at(1)), Some(at(1).date()));
        p.plan.all_day = false;
        p.plan.amount = 23000.;
        a.configure(&p, at(4), p.plan.read(at(4)).loot.total);
        a.ledger.balance = 9100;
        assert_eq!(a.projected_day(&p, at(4)), Some(at(7).date()));
        p.private = true;
        assert_eq!(a.projected_day(&p, at(4)), None);
    }
    #[test]
    fn offline_credit_uses_the_date_earned() {
        let p = prefs();
        let mut a = Album::new(&p, at(1), 0);
        a.sample(&p, at(17), 40);
        let mut dates = a
            .ledger
            .cards
            .values()
            .map(|c| c.first.as_str())
            .collect::<Vec<_>>();
        dates.sort();
        assert_eq!(dates, ["2026-12-05", "2026-12-10", "2026-12-13"]);
        assert_eq!(a.ledger.balance, 2840);
    }
    #[test]
    fn settings_preview_and_clock_changes_cannot_issue_history() {
        let mut p = prefs();
        p.demo = true;
        let mut a = Album::new(&p, at(1), 400);
        a.sample(&p, at(17), 50000);
        assert!(a.ledger.cursor.is_none());
        p.demo = false;
        a.configure(&p, at(17), 400);
        a.sample(&p, at(17), 430);
        a.sample(&p, at(17), 190);
        a.sample(&p, at(16), 500);
        a.sample(&p, at(17), 430);
        p.plan.coin_cents = 10;
        a.configure(&p, at(17), 4300);
        assert_eq!(a.ledger.balance, 30);
        p.skin = "fox".into();
        a.configure(&p, at(17), 4300);
        a.sample(&p, at(17), 14270);
        assert!(a
            .ledger
            .last
            .as_ref()
            .unwrap()
            .starts_with("legacy.pond.fox."));
        p.private = true;
        let s: serde_json::Value = serde_json::from_str(&a.state(&p, at(17))).unwrap();
        for key in ["cards", "last", "balance", "amount", "projected"] {
            assert!(s[key].is_null())
        }
        assert_eq!(a.label(true), "图鉴");
    }
    #[test]
    fn premium_is_advanced_once_and_restarts_at_five() {
        let mut l = Ledger::default();
        let mut seed = 912;
        for d in 1..=10 {
            l.credit(300003, Some("autumn"), at(d).date(), &mut seed);
            l.close_day(at(d).date(), Some("autumn"), &mut seed);
            assert!(!l.close_day(at(d).date(), Some("autumn"), &mut seed));
            assert_eq!(l.cards.len(), if d <= 5 { 1 } else { 2 });
        }
        assert_eq!(l.balance, 30);
        assert!(!l.rewards.early);
        assert_eq!(l.rewards.paid, 10);
    }
    #[test]
    fn real_gift_once_per_date_with_wish_and_rollback() {
        let mut p = prefs();
        let mut a = Album::new(&p, at(1), 0);
        a.command(&p, at(1), "wish:fox");
        a.command(&p, at(1), "gift");
        let id = a.ledger.last.as_ref().unwrap();
        assert!(id.starts_with("legacy.pond.fox."));
        assert_eq!(a.ledger.cards[id].source, "首次开工");
        drop(a);
        let mut b = Album::new(&p, at(1), 400);
        b.command(&p, at(1), "gift");
        assert_eq!(b.ledger.rewards.month(at(1).date()).gifts, 1);
        b.command(&p, at(3), "gift");
        b.command(&p, at(2), "gift");
        assert_eq!(b.ledger.rewards.month(at(1).date()).gifts, 2);
        p.private = true;
        b.command(&p, at(4), "gift");
        assert_eq!(b.ledger.rewards.claimed, "2026-12-03");
        let value: serde_json::Value = serde_json::from_str(&b.state(&p, at(4))).unwrap();
        assert!(value["rewards"].is_null());
    }
    #[test]
    fn old_album_keeps_identity_dates_count_and_balance_after_migration() {
        let p = prefs();
        fs::create_dir_all(path().parent().unwrap()).unwrap();
        let old = serde_json::json!({"cursor":null,"balance":9999,
            "cards":{"legacy.pond.cat.01":{"first":"2026-08-03","latest":"2026-11-04","count":4}},
            "last":"legacy.pond.cat.01"});
        fs::write(path(), old.to_string()).unwrap();
        let mut a = Album::new(&p, at(1), 400);
        assert_eq!(a.ledger.balance, 9999);
        a.sample(&p, at(1), 401);
        assert_eq!(a.ledger.cards.len(), 2);
        drop(a);
        let b = Album::new(&p, at(1), 401);
        let c = &b.ledger.cards["legacy.pond.cat.01"];
        assert_eq!(
            (&*c.first, &*c.latest, c.count, c.serial),
            ("2026-08-03", "2026-11-04", 4, 1)
        );
        assert_eq!(b.ledger.balance, 0);
        assert_eq!(b.ledger.rewards.months["2026-12"].cards, 1);
        assert!(b.ledger.rewards.early);
    }
    #[test]
    fn calendar_short_month_anniversary_and_rollback() {
        let mut r = rewards::Rewards::default();
        let day = NaiveDate::from_ymd_opt(2026, 2, 28).unwrap();
        r.payday = 31;
        assert!(r.visit(day, "fox"));
        assert!(!r.visit(day, "fox"));
        r.visit(day, "cat");
        r.visit(day.pred_opt().unwrap(), "cat");
        assert_eq!(r.month(day).visits, 1);
        assert_eq!(r.moments["payday-2026-02"].actor, "fox");
        r.visit(day.with_year(2027).unwrap(), "cat");
        assert!(r.moments.contains_key("anniversary-2027"));
        assert_eq!(r.moments.len(), 3);
    }
    #[test]
    fn friday_closes_once_then_skip_weekend() {
        let mut p = prefs();
        p.plan.all_day = false;
        p.plan.amount = 100.;
        let close = |d| at(d).date().and_hms_opt(18, 0, 0).unwrap();
        let mut a = Album::new(&p, at(4), 0);
        for day in 4..=10 {
            a.sample(&p, close(day), 0);
            a.sample(&p, close(day), 0);
        }
        assert_eq!(a.ledger.rewards.paid, 5);
        assert_eq!(a.ledger.cards.len(), 1);
        assert!(a.ledger.rewards.moments.contains_key("monday"));
        a.command(&p, close(10), "finish");
        assert!(a.ledger.rewards.moments.contains_key("exit"));
        assert_eq!(a.ledger.rewards.month(at(10).date()).bonus, 0);
    }
    #[test]
    fn stamps_have_a_bound_and_survive_a_gap() {
        let mut l = Ledger::default();
        let mut seed = 11;
        for i in 1..=12 {
            let d = at(i * 2).date();
            let n = l.cards.len();
            let s = l.rewards.stamps;
            assert!(l.gift(d, "cat", &mut seed));
            assert!(!l.gift(d, "fox", &mut seed));
            assert!(l.rewards.stamps < 3);
            if s == 2 {
                assert_eq!(l.cards.len(), n + 1)
            }
            if i == 1 {
                assert_eq!(l.cards.len(), 1)
            }
        }
        assert!(l.cards.len() >= 4);
        assert_eq!(l.rewards.month(at(1).date()).gifts, 12)
    }
    #[test]
    fn sixth_premium_is_per_wish_role() {
        let mut l = Ledger::default();
        let mut seed = 851;
        l.rewards.dry.insert("fox".to_owned(), 5);
        l.rewards.wish = Some("fox".to_owned());
        l.credit(STEP, Some("cat"), at(1).date(), &mut seed);
        let key = l.last.as_ref().unwrap();
        assert!(key.starts_with("legacy.pond.fox."));
        assert_eq!(
            rewards::GRADES[key.rsplit('.').next().unwrap().parse::<usize>().unwrap() - 1],
            3
        );
        assert_eq!(l.rewards.dry["fox"], 0);
        assert!(l.rewards.moments.contains_key("lucky"));
    }

    #[test]
    fn each_actor_has_a_four_grade_edition_and_only_owned_art_is_sent() {
        use std::collections::BTreeSet;
        let mut ids = BTreeSet::new();
        for role in DECK.keys() {
            let mut grades = BTreeSet::new();
            for &(key, actor, no, url) in PRINTS {
                if actor != role {
                    continue;
                }
                assert!(ids.insert(key));
                let i = no.parse::<usize>().unwrap() - 1;
                grades.insert(rewards::GRADES[i]);
                assert!(url.starts_with("data:image/"));
            }
            assert_eq!(grades.len(), 4, "{role}");
        }
        assert_eq!(ids.len(), 20);
        assert_eq!(PRINTS.len(), ids.len());
        let p = prefs();
        let mut a = Album::new(&p, at(1), 0);
        assert!(a.owned_prints(false).unwrap().is_empty());
        a.ledger.cards.insert(
            "legacy.pond.cat.01".into(),
            Collected {
                first: "2025-01-01".into(),
                latest: "2025-01-01".into(),
                count: 1,
                source: "测试".into(),
                serial: 1,
            },
        );
        let prints = a.owned_prints(false).unwrap();
        assert_eq!(prints.len(), 1);
        assert!(prints.contains_key("pond-cat-01"));
        assert!(a.owned_prints(false).is_none());
        assert!(a.owned_prints(true).is_none());
        assert_eq!(a.owned_prints(false).unwrap().len(), 1);
    }
}
