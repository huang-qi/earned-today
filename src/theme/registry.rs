//! Built-in themes, resource paths and compatibility with saved skin IDs.

pub struct Role {
    pub name: &'static str,
    pub day: usize,
    pub night: usize,
}
impl Role {
    const fn bundled(name: &'static str, index: usize) -> Self {
        Self {
            name,
            day: index,
            night: index,
        }
    }

    pub fn scene(&self, night: bool) -> usize {
        if night {
            self.night
        } else {
            self.day
        }
    }
}

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub roles: &'static [Role],
    pub bag: &'static str,
    pub items: [&'static str; 5],
    pub note: &'static str,
}
pub static THEMES: [Theme; 2] = [
    Theme {
        id: "demo.forest",
        name: "森林打怪",
        roles: &[
            Role::bundled("兔骑士 · 青苔", 0),
            Role::bundled("兔骑士 · 枫糖", 1),
        ],
        bag: "战利品",
        items: ["金币", "钱袋", "宝箱", "皇冠", "金库"],
        note: "兔骑士挥剑，叶芽怪被打得直掉金币。",
    },
    Theme {
        id: "legacy.pond",
        name: "池塘钓鱼",
        roles: &[Role::bundled("橘猫", 2), Role::bundled("雪狐", 3)],
        bag: "渔获",
        items: ["猫爪币", "小鱼", "锦鲤", "珍珠", "鱼仓"],
        note: "浮漂一动，收竿看看今天钓到了什么。",
    },
];

pub struct Skin {
    pub id: &'static str,
    pub name: &'static str,
    pub colors: [u32; 7],
    pub sheet: &'static [u8],
    pub thumbnail: &'static [u8],
    pub avatar: &'static [u8],
}
macro_rules! skin {
    ($id:literal,$name:literal,$colors:expr) => {
        Skin {
            id: $id,
            name: $name,
            colors: $colors,
            sheet: include_bytes!(concat!("../../resources/", $id, ".png")),
            thumbnail: include_bytes!(concat!("../../resources/", $id, "-preview.png")),
            avatar: include_bytes!(concat!("../../resources/", $id, "-avatar.png")),
        }
    };
}
pub static SKINS: [Skin; 4] = [
    skin!(
        "forest",
        "青苔森林",
        [0xfffbea, 0x343829, 0x737155, 0x287048, 0xe2f1c6, 0xe8e6c5, 0xeee8c9]
    ),
    skin!(
        "autumn",
        "枫糖森林",
        [0xfff8ea, 0x482f29, 0x825d52, 0xac4820, 0xffe5bb, 0xf0ddc8, 0xf6dfc0]
    ),
    skin!(
        "cat",
        "荷塘",
        [0xfffbef, 0x39352d, 0x736b5e, 0x147862, 0xe0f0e3, 0xeae5d7, 0xdbede4]
    ),
    skin!(
        "fox",
        "冰湖",
        [0xf3f9ff, 0x192d4b, 0x536b84, 0x2165a4, 0xd9ecff, 0xdbe6f2, 0xd9ebf7]
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub family: usize,
    pub role: usize,
}

impl Default for Choice {
    fn default() -> Self {
        Self { family: 1, role: 0 }
    }
}

impl Choice {
    pub fn note(self) -> &'static str {
        THEMES[self.family].note
    }

    pub fn levels(self) -> [&'static str; 5] {
        THEMES[self.family].items
    }

    pub fn from_skin(id: &str) -> Self {
        for (family, theme) in THEMES.iter().enumerate() {
            for (role, r) in theme.roles.iter().enumerate() {
                if SKINS[r.day].id == id || SKINS[r.night].id == id {
                    return Self { family, role };
                }
            }
        }
        Self::default()
    }
    pub fn scene(self, night: bool) -> usize {
        THEMES[self.family].roles[self.role].scene(night)
    }
}
