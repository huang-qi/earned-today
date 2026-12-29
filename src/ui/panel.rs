//! Draw the settings tabs. Mutations and validation live in Settings.
use super::{
    rect, Action, Art, Cmd, Gfx, Page, Settings, BONUS_START, BONUS_WIDTH, BONUS_Y, DARK, GRAY,
    TEAL,
};

const NO_CARDS: &str = "此外观暂无角色卡，工资与收获照常累计。";

impl Settings {
    pub fn draw(&mut self, g: &mut Gfx, a: &Art) {
        self.buttons.clear();
        g.shape(rect(-160., 1., 569., 490.), 18., 0xfcfbf7);
        g.shape(rect(-160., 1., 160., 490.), 18., 0xf2f2ed);
        g.shape(rect(-20., 1., 20., 490.), 0., 0xf2f2ed);
        g.line(0., 2., 0., 490., 1., 0xdfe2da);
        g.text(-134., 39., "设置", 18, DARK);
        let tabs = ["角色与画面", "工资与作息", "收获与声音", "显示与隐私"];
        for (j, i) in [1, 0, 2, 3].into_iter().enumerate() {
            let r = rect(-149., 69. + 45. * j as f32, 138., 38.);
            self.buttons.push((r, Cmd::Tab(i)));
            if self.tab == i {
                g.shape(r, 8., 0xe1e6e2)
            }
            g.center(r, tabs[i], 14, if self.tab == i { DARK } else { GRAY });
        }
        let link = rect(-149., 427., 138., 36.);
        self.buttons.push((link, Cmd::Album));
        g.icon(crate::gfx::Icon::Book, -125., 445., GRAY);
        g.center(link, "收工图鉴", 14, GRAY);
        g.text(22., 43., tabs[self.tab], 21, DARK);
        g.shape(rect(22., 65., 366., 1.), 0., 0xe1e4dd);
        let hint_above = self.tab == 0
            && self.library.page == Page::Mine
            && (!self.library.notice.is_empty() || !self.error.is_empty());
        match self.tab {
            0 => self.appearance_tab(g, a, hint_above),
            1 => self.amount_tab(g),
            2 => self.conversion_tab(g, a),
            _ => {
                self.option(g, 89., "隐藏金额和收藏", self.prefs.private, Cmd::Privacy);
                self.option(g, 149., "金额保留四位小数", self.prefs.detail, Cmd::Detail);
                self.option(g, 209., "始终置顶", self.prefs.pinned, Cmd::Pin);
                self.option(g, 269., "减少动效", self.prefs.reduced, Cmd::Reduced);
                g.fit(
                    24.,
                    347.,
                    "隐藏金额时也会隐藏收获和图鉴进度。",
                    13,
                    GRAY,
                    357.,
                );
                g.fit(
                    24.,
                    372.,
                    "减少动效时保留静态角色与战利品。",
                    13,
                    GRAY,
                    357.,
                );
            }
        }
        let hint = if !self.error.is_empty() {
            self.error
        } else if self.tab == 0 && !self.library.notice.is_empty() {
            &self.library.notice
        } else if self.tab == 1 && self.focus.is_some_and(|i| i > 0) {
            "输入 0930 或 09:30 · Tab 切换下一项"
        } else if self.tab == 1 {
            "保存后重算今日收入，已收集的卡片保留"
        } else if self.tab == 2 && !self.has_cards() {
            NO_CARDS
        } else if self.tab == 2 {
            "面值改变掉落速度，每 5 个计薪日仍有一张高级卡"
        } else {
            ""
        };
        g.fit(
            23.,
            if hint_above { 346. } else { 416. },
            hint,
            12,
            if self.error.is_empty() {
                GRAY
            } else {
                0xae2f1c
            },
            364.,
        );
        self.button(
            g,
            rect(208., 437., 84., 35.),
            if self.confirm_discard {
                "放弃修改"
            } else {
                "取消"
            },
            false,
            Cmd::Cancel,
        );
        self.button(
            g,
            rect(301., 437., 87., 35.),
            if self.prefs.demo && self.tab == 1 {
                "保存并开始"
            } else {
                "保存"
            },
            true,
            Cmd::Save,
        );
        self.draw_picker(g);
    }

    fn amount_tab(&mut self, g: &mut Gfx) {
        let plan = self.prefs.plan.clone();
        for (y, label) in [
            (105., "工资"),
            (161., "计薪方式"),
            (217., "工作日"),
            (273., "上下班"),
            (329., "午休"),
        ] {
            if y > 170. && plan.all_day {
                break;
            }
            g.text(24., y + 5., label, 14, DARK);
            g.shape(rect(22., y + 28., 366., 1.), 0., 0xe4e5de);
        }
        self.button(
            g,
            rect(140., 88., 71., 34.),
            if plan.annual {
                "年薪 ⇄"
            } else {
                "月薪 ⇄"
            },
            false,
            Cmd::Period,
        );
        self.input_box(g, 0, rect(216., 88., 151., 34.));
        g.text(373., 110., "元", 14, GRAY);
        for (i, label) in ["按工作时间", "全天均摊"].iter().enumerate() {
            self.button(
                g,
                rect(140. + 125. * i as f32, 144., 123., 34.),
                label,
                plan.all_day == (i == 1),
                Cmd::Mode(i == 1),
            )
        }
        if !plan.all_day {
            for (i, label) in ["一", "二", "三", "四", "五", "六", "日"]
                .iter()
                .enumerate()
            {
                self.button(
                    g,
                    rect(140. + 36.5 * i as f32, 202., 29., 29.),
                    label,
                    plan.weekdays.contains(&(i as u8)),
                    Cmd::Day(i as u8),
                );
            }
            self.buttons.push((rect(20., 310., 110., 37.), Cmd::Lunch));
            g.shape(
                rect(71., 318., 36., 22.),
                11.,
                if plan.lunch { TEAL } else { 0xc8cbc8 },
            );
            g.dot(if plan.lunch { 96. } else { 82. }, 329., 9., 0xffffff);
            for row in 0..=usize::from(plan.lunch) {
                let y = 256. + 56. * row as f32;
                self.input_box(g, 1 + row * 2, rect(140., y, 108., 34.));
                g.shape(rect(258., y + 17., 13., 1.), 0., GRAY);
                self.input_box(g, 2 + row * 2, rect(280., y, 108., 34.))
            }
        } else {
            g.fit(24., 233., "月薪均分到每天，周末照常累计。", 14, GRAY, 358.);
            g.fit(24., 261., "年薪按 12 个月均分。", 14, GRAY, 358.);
        }
        self.estimate_row(g, 364.);
    }

    fn estimate_row(&self, g: &mut Gfx, y: f32) {
        let tip = if self.prefs.private {
            "金额已隐藏，预估也会一同隐藏".to_string()
        } else {
            self.estimate()
                .unwrap_or_else(|| "填好工资和时间，即可预览收获速度".to_string())
        };
        g.shape(rect(22., y, 366., 31.), 8., 0xe5f2eb);
        g.fit(33., y + 20., &tip, 13, TEAL, 344.);
    }

    fn appearance_tab(&mut self, g: &mut Gfx, a: &Art, hint_above: bool) {
        let bonus = self
            .bonus_theme()
            .map(|id| (self.prefs.bonus_chance(id) * 100.).round() as u8);
        let store_name = if crate::catalog::demo() {
            "商城 · 示例"
        } else {
            "商城"
        };
        for (i, (name, page)) in [("我的外观", Page::Mine), (store_name, Page::Online)]
            .iter()
            .enumerate()
        {
            self.button(
                g,
                rect(22. + 130. * i as f32, 99., 123., 30.),
                name,
                self.library.page == *page,
                Cmd::Library(Action::Show(*page)),
            );
        }
        self.button(
            g,
            rect(283., 99., 105., 30.),
            "导入 ZIP",
            false,
            Cmd::Import,
        );
        if self.library.page == Page::Online && crate::catalog::submission_url().is_some() {
            self.button(
                g,
                rect(282., 13., 106., 30.),
                "投稿到 GitHub",
                false,
                Cmd::Submit,
            );
        }
        if self.library.page == Page::Mine {
            self.owned(g, a.night);
            if !self.picking() && !hint_above {
                let note = match &self.library.selected {
                    Some(s) if s.info.clips.legacy_carry => {
                        "旧版彩蛋现按主题概率触发。点角色可试玩。"
                    }
                    Some(s) => &s.info.note,
                    None => self
                        .library
                        .builtin()
                        .map_or("无法读取外观", |choice| choice.note()),
                };
                g.fit(23., 342., note, 13, GRAY, 364.);
            }
        } else {
            self.store(g);
        }
        if let Some(percent) = bonus.filter(|_| !self.picking()) {
            self.bonus_row(g, percent);
        }
        if !self.picking() && self.library.page == Page::Mine {
            g.fit(
                22.,
                409.,
                if self.has_cards() {
                    "点左侧的角色试玩，保存后才更换外观。"
                } else {
                    NO_CARDS
                },
                12,
                GRAY,
                365.,
            );
        }
    }
    fn conversion_tab(&mut self, g: &mut Gfx, a: &Art) {
        let choice = self.library.builtin().unwrap_or_default();
        let cents = self.prefs.plan.coin_cents;
        for (i, base) in [10, 100, 1000].into_iter().enumerate() {
            self.button(
                g,
                rect(131. + 87. * i as f32, 105., 82., 35.),
                &format!("{} 元", base as f64 / 100.),
                base == cents,
                Cmd::Coin(base),
            );
        }
        let levels = self.library.selected.as_ref().map_or(choice.levels(), |s| {
            s.info.loot.levels.each_ref().map(String::as_str)
        });
        g.fit(24., 129., &format!("每枚{}", levels[0]), 14, DARK, 101.);
        let icons = self
            .library
            .selected
            .as_ref()
            .map(|s| g.texture(&s.loot, false));
        for (i, label) in levels.iter().enumerate() {
            let y = 169. + i as f32 * 33.;
            if i == 4 {
                g.shape(rect(30., y - 16., 20., 20.), 6., 0xffedc6);
                g.center(rect(30., y - 16., 20., 20.), "V", 13, 0x825512);
            }
            if i < 4 {
                if let Some(tex) = &icons {
                    g.image(
                        tex,
                        Some(rect(64. * i as f32, 0., 64., 64.)),
                        rect(29., y - 16., 22., 22.),
                    );
                } else {
                    a.item(g, choice.family, i, 40., y - 5., 22., 22.)
                }
            }
            g.fit(63., y, label, 15, DARK, 125.);
            if i == 4 && self.has_cards() {
                g.text(190., y, "可提前领卡", 12, TEAL);
            }
            let price = format!("¥ {:.2}", cents as f64 * 10f64.powi(i as i32) / 100.);
            let width = g.width(&price, 15);
            g.text(381. - width, y, &price, 15, DARK);
        }
        self.estimate_row(g, 320.);
        self.option(g, 359., "到账音效", self.prefs.chime, Cmd::Chime);
    }

    fn bonus_row(&mut self, g: &mut Gfx, percent: u8) {
        let y = BONUS_Y;
        let fill = BONUS_WIDTH * f32::from(percent) / 100.;
        g.text(22., y + 5., "彩蛋概率", 14, DARK);
        g.center(
            rect(79., y - 14., 48., 28.),
            &format!("{percent}%"),
            14,
            TEAL,
        );
        self.button(
            g,
            rect(130., y - 14., 28., 28.),
            "−",
            false,
            Cmd::Bonus(percent.saturating_sub(1)),
        );
        g.shape(rect(BONUS_START, y - 2.5, BONUS_WIDTH, 5.), 2.5, 0xd3d6cf);
        if fill > 0. {
            g.shape(rect(BONUS_START, y - 2.5, fill, 5.), 2.5, TEAL);
        }
        g.dot(BONUS_START + fill, y, 7., TEAL);
        g.dot(BONUS_START + fill, y, 4.5, 0xffffff);
        self.button(
            g,
            rect(358., y - 14., 28., 28.),
            "+",
            false,
            Cmd::Bonus((percent + 1).min(100)),
        );
    }

    fn store(&mut self, g: &mut Gfx) {
        let i = self.library.cursor;
        let Some(entry) = self.library.remote.get(i) else {
            let msg = if self.library.busy() {
                "正在获取目录…"
            } else {
                "暂无在线外观"
            };
            g.center(rect(22., 182., 366., 30.), msg, 16, DARK);
            if !self.library.busy() {
                self.button(
                    g,
                    rect(139., 237., 132., 34.),
                    "重新加载",
                    false,
                    Cmd::Library(Action::Show(Page::Online)),
                );
            }
            return;
        };
        let roles = self.library.roles();
        let label = entry.theme.name.clone();
        self.theme_field(g, &label, 228.);
        g.center(
            rect(285., 139., 70., 31.),
            &format!("{} / {}", i - roles.start + 1, roles.len()),
            13,
            GRAY,
        );
        if roles.len() > 1 && !self.library.busy() {
            let prev = if i == roles.start {
                roles.end - 1
            } else {
                i - 1
            };
            let next = if i + 1 == roles.end {
                roles.start
            } else {
                i + 1
            };
            for (x, symbol, index) in [(257., "<", prev), (358., ">", next)] {
                self.button(
                    g,
                    rect(x, 139., 30., 31.),
                    symbol,
                    false,
                    Cmd::Library(Action::Browse(index)),
                );
            }
        }
        g.shape(rect(22., 178., 366., 107.), 12., 0xe7efe9);
        if let Some(image) = self.library.thumb(g) {
            g.image(image, None, rect(30., 187., 172., 88.));
        }
        let entry = &self.library.remote[i];
        g.fit(
            214.,
            205.,
            if crate::catalog::demo() {
                "离线示例"
            } else {
                "免费外观"
            },
            13,
            TEAL,
            164.,
        );
        g.fit(214., 233., &entry.role.name, 18, DARK, 164.);
        g.fit(
            214.,
            262.,
            &format!("v{} · {}", entry.version, entry.author),
            12,
            GRAY,
            164.,
        );
        let label = match self.library.installed_version {
            Some(v) if v >= entry.version => "已安装，查看".to_owned(),
            Some(_) => format!("更新 · {} KB", entry.bytes.div_ceil(1024)),
            None if crate::catalog::demo() => "安装示例".to_owned(),
            None => format!("免费下载 · {} KB", entry.bytes.div_ceil(1024)),
        };
        if crate::catalog::demo() {
            g.text(
                24.,
                351.,
                "商城尚未开放，先用兔骑士试试安装流程。",
                12,
                GRAY,
            );
        } else if crate::album::actor(&entry.key()).is_none() {
            g.text(24., 351., NO_CARDS, 12, GRAY);
        }
        if entry.compatible() && !self.library.busy() {
            self.button(
                g,
                rect(22., 295., 366., 34.),
                &label,
                true,
                Cmd::Library(Action::Download),
            );
        } else if !entry.compatible() {
            g.center(rect(22., 295., 366., 34.), "请先更新挂件", 13, GRAY);
        }
    }
}
