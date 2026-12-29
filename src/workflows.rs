//! Cross-module acceptance tests. All file operations stay in an isolated
//! profile, including reads from Settings::new and Library::new in other tests.
use crate::{
    library::{Action, Page},
    model::{self, Loot, Plan, Prefs},
    pack,
    physics::Treasure,
    theme::Choice,
    ui::{Cmd, Settings},
};
use chrono::NaiveDate;
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

struct Profile(PathBuf);

impl Profile {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "工位 测试-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        // Only clean up directories we created ourselves.
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn settings_path() -> PathBuf {
    thread_local! { static PROFILE: Profile = Profile::new(); }
    PROFILE.with(|profile| profile.0.join("settings.json"))
}

#[test]
fn interactive_roles_land_once_with_and_without_the_bonus() {
    let mut data: serde_json::Value =
        serde_json::from_slice(include_bytes!("../examples/rabbit/manifest.json")).unwrap();
    data["clips"]["bonus"] = serde_json::json!({"start":24,"count":4,"fps":8});
    let pkg = pack::parse(&pack::tests::bundle(&data.to_string(), None)).unwrap();
    let m = &pkg.manifest;
    let clips = &m.clips;
    let bonus = clips.bonus.unwrap();
    for clip in [clips.idle, clips.earn, bonus, clips.rest] {
        assert!(clip.count > 1);
    }
    let landing = m.drop.frame as f64 / clips.earn.fps as f64 + 0.56;
    for chance in [0., 1.] {
        let mut t = Treasure::default();
        t.set_timing(
            landing,
            clips.earn.count as f64 / clips.earn.fps as f64,
            bonus.count as f64 / bonus.fps as f64,
        );
        t.set_bonus_chance(chance);
        let tenth = Loot::convert(100_000, 100);
        t.update(Loot::convert(99_999, 100), 0., 0, true, false, true);
        t.update(tenth, 0.1, 0, false, false, true);
        t.update(tenth, 0.1 + landing - 0.001, 0, false, false, true);
        assert_eq!(t.visible, 9);
        t.update(tenth, 0.1 + landing + 0.001, 0, false, false, true);
        assert_eq!(t.visible, 10);
        assert_eq!(t.show_bonus(), chance == 1.);
        t.update(tenth, 3.9, 0, false, false, true);
        assert_eq!(t.visible, 10);
        assert_eq!(t.pile.bodies.len(), 1);
        assert!(!t.dropping);
    }
}

#[test]
fn income_is_monotone_and_independent_of_denomination() {
    // February 2024 has 21 weekdays, including Thursday the 29th.
    let day = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
    for (amount, annual) in [(21000., false), (252000., true)] {
        for base in [10, 100, 1000] {
            let plan = Plan {
                amount,
                annual,
                coin_cents: base,
                ..Plan::default()
            };
            let mut last = 0;
            for minute in 0..1440 {
                let now = day.and_hms_opt(minute / 60, minute % 60, 0).unwrap();
                let actual = plan.read(now);
                let worked =
                    minute.saturating_sub(540).min(180) + minute.saturating_sub(780).min(300);
                let expected = u64::from(worked) * 10_000_000 / 480;
                assert_eq!(actual.units, expected, "{now}");
                assert!(actual.units >= last);
                assert_eq!(actual.loot.total, expected / (100 * base));
                last = actual.units;
            }
        }
    }
}

#[test]
fn each_carry_conserves_value_even_at_the_fifth_level() {
    for base in [10, 100, 1000] {
        for threshold in [10, 100, 1000, 10000, 20000] {
            let amount = threshold * base * 100;
            for units in [amount - 1, amount, amount + 1] {
                let loot = Loot::convert(units, base);
                let reconstructed = (0..4)
                    .map(|i| loot.digit(i) as u64 * 10u64.pow(i as u32))
                    .sum::<u64>()
                    + loot.total / 10000 * 10000;
                assert_eq!(reconstructed, units / (base * 100));
                let mut t = Treasure::default();
                t.update(loot, 0., 0, true, false, true);
                let bodies: usize = (0..4).map(|i| loot.digit(i)).sum();
                assert_eq!(t.pile.bodies.len(), bodies);
                assert!(bodies <= 36);
                assert!(!t.dropping && !t.show_bonus());
            }
        }
    }
}

fn settle(form: &mut Settings) {
    let until = Instant::now() + Duration::from_secs(5);
    while form.library.busy() {
        assert!(Instant::now() < until, "catalog did not settle");
        if !form.library.poll() {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

#[test]
fn store_import_cancel_restart_upgrade_rollback_and_remove() {
    let root = model::appearances();
    let initial = Prefs {
        demo: false,
        skin: "forest".into(),
        private: true,
        mini: true,
        ..Prefs::default()
    };
    initial.save().unwrap();
    let mut panel = Settings::new(&initial, 0);
    panel.apply(Cmd::Library(Action::Show(Page::Online)));
    settle(&mut panel);
    panel.apply(Cmd::Library(Action::Download));
    settle(&mut panel);
    let shop = "github:demo.forest:rabbit";
    let local = "local:demo.forest:rabbit";
    assert_eq!(panel.library.current().key(), shop);
    // Cancel keeps the installed copy, but not the draft selection.
    drop(panel);
    let saved = Prefs::load();
    assert_eq!(saved.skin, initial.skin);
    assert_eq!(pack::list(&root), [shop]);

    let file = settings_path().with_file_name("兔骑士 样例.zip");
    fs::write(&file, include_bytes!("../examples/rabbit-v1.zip")).unwrap();
    let mut panel = Settings::new(&saved, 0);
    panel.library.import_file(&file);
    assert_eq!(panel.library.current().key(), local);
    let pos = panel.library.pos;
    assert_eq!(pos.family, Choice::from_skin("forest").family);
    assert_eq!(panel.library.groups[pos.family].roles[pos.role].len(), 3);
    let chosen = panel.save().unwrap();
    chosen.save().unwrap();
    let saved = Prefs::load();
    assert_eq!(saved.skin, local);
    assert!(saved.private && saved.mini);
    assert_eq!(saved.plan, initial.plan);

    let mut panel = Settings::new(&saved, 0);
    panel.apply(Cmd::Library(Action::Remove));
    assert!(!panel.library.confirm);
    assert!(pack::load(&root, local).is_ok());
    let mut update: serde_json::Value =
        serde_json::from_slice(include_bytes!("../examples/rabbit/manifest.json")).unwrap();
    update["version"] = 2.into();
    fs::write(&file, pack::tests::bundle(&update.to_string(), None)).unwrap();
    panel.library.import_file(&file);
    assert!(panel.library.previous);
    assert_eq!(pack::installed_version(&root, local), Ok(2));
    fs::write(&file, b"invalid zip").unwrap();
    panel.library.import_file(&file);
    assert!(!panel.library.notice.is_empty());
    assert_eq!(pack::installed_version(&root, local), Ok(2));
    panel.apply(Cmd::Library(Action::Rollback));
    assert_eq!(pack::installed_version(&root, local), Ok(1));

    panel.apply(Cmd::Library(Action::NextSource));
    assert_eq!(panel.library.current().key(), "forest");
    panel.save().unwrap().save().unwrap();
    let mut panel = Settings::new(&Prefs::load(), 0);
    panel.apply(Cmd::Library(Action::NextSource));
    assert_eq!(panel.library.current().key(), shop);
    panel.apply(Cmd::Library(Action::NextSource));
    assert_eq!(panel.library.current().key(), local);
    panel.apply(Cmd::Library(Action::Remove));
    assert!(panel.library.confirm);
    panel.apply(Cmd::Library(Action::Remove));
    assert_eq!(pack::list(&root), [shop]);
    assert_eq!(panel.library.current().key(), "forest");
    assert!(file.is_file());
}

#[test]
fn invalid_preferences_fall_back_without_overwriting_the_file() {
    let path = settings_path();
    fs::write(&path, b"{").unwrap();
    let fallback = Prefs::load();
    assert!(fallback.demo);
    assert_eq!(fs::read(path).unwrap(), b"{");
}
