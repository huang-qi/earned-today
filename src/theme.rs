//! Load a role and manage its textures across skin and lighting changes.
mod registry;
mod scene;
mod timing;
use crate::{
    gfx::{rect, Gfx, Texture},
    model::{appearances, Prefs},
    pack,
    physics::Treasure,
};
pub use registry::{Choice, SKINS, THEMES};

pub fn is_night(hour: u32) -> bool {
    !(6..18).contains(&hour)
}

struct Custom {
    pack: pack::Pack,
    icons: Texture,
}

pub struct Art {
    custom: Option<Box<Custom>>,
    pub index: usize,
    pub choice: Choice,
    pub night: bool,
    scene: std::cell::OnceCell<Texture>,
    pub avatar: Texture,
    items: Texture,
}
impl Art {
    pub fn release_scene(&mut self) {
        self.scene.take();
    }

    pub fn avatar_bytes(&self) -> &[u8] {
        self.custom
            .as_ref()
            .map_or(SKINS[self.index].avatar, |custom| {
                custom.pack.avatar.as_slice()
            })
    }

    pub fn open(g: &Gfx, id: &str, night: bool, treasure: &mut Treasure) -> Result<Self, String> {
        if !id.contains(':') {
            treasure.pile.set_custom_loot(None)?;
            treasure.set_timing(0.96, 1.1, 0.);
            return Ok(Self::load(g, Choice::from_skin(id), night));
        }
        let pack = pack::load(&appearances(), id)?;
        treasure.pile.set_custom_loot(Some(&pack.loot))?;
        let clip = pack.manifest.clips.earn;
        treasure.set_timing(
            pack.manifest.drop.frame as f64 / clip.fps as f64 + 0.56,
            clip.duration(),
            pack.manifest.clips.bonus.map_or(0., pack::Clip::duration),
        );
        // Imported roles use the neutral forest card.
        let mut art = Self::load(g, Choice::from_skin("forest"), night);
        art.avatar = g.texture(&pack.avatar, false);
        art.custom = Some(Box::new(Custom {
            icons: g.texture(&pack.loot, false),
            pack,
        }));
        Ok(art)
    }

    pub fn change_light(&mut self, _g: &Gfx, night: bool) {
        self.night = night;
        self.scene.take();
    }
    pub fn clock(&self, t: f64) -> f32 {
        if self.custom.is_some() {
            t as f32
        } else {
            (t % 8.) as f32
        }
    }
    pub fn bonus_chance(&self, prefs: &Prefs) -> f64 {
        self.custom
            .as_ref()
            .filter(|role| role.pack.manifest.clips.bonus.is_some())
            .map_or(0., |role| prefs.bonus_chance(&role.pack.manifest.theme.id))
    }
    pub fn rest_interval(&self) -> f64 {
        self.custom
            .as_ref()
            .map_or([0.25, 0.10][self.choice.family], |c| {
                1. / f64::from(c.pack.manifest.clips.rest.fps)
            })
    }
    pub fn idle_clip(&self) -> Option<pack::Clip> {
        self.custom.as_ref().map(|c| c.pack.manifest.clips.idle)
    }

    pub fn version(&self) -> Option<u32> {
        self.custom.as_ref().map(|c| c.pack.manifest.version)
    }

    pub fn idle_interval(&self, t: f64, next_read: f64) -> f64 {
        self.idle_clip()
            .map_or(0.05, |clip| clip.idle_wait(t, next_read))
    }

    pub fn colors(&self) -> [u32; 7] {
        if self.night {
            let accent = [0xb4ed9a, 0xffc08a, 0x82edde, 0x9bd6ff][self.index];
            [
                0x172840, 0xfff8e4, 0xbbcbe1, accent, 0x314358, 0x3b4e65, 0x233754,
            ]
        } else {
            SKINS[self.index].colors
        }
    }
    pub fn load(g: &Gfx, choice: Choice, night: bool) -> Self {
        let index = choice.scene(night);
        let s = &SKINS[index];
        Self {
            index,
            custom: None,
            choice,
            night,
            scene: Default::default(),
            avatar: g.texture(s.avatar, false),
            items: g.texture(include_bytes!("../resources/items.png"), false),
        }
    }
    fn scene(&self, g: &Gfx) -> &Texture {
        self.scene.get_or_init(|| {
            if let Some(custom) = &self.custom {
                let p = &custom.pack;
                let sheet = if self.night {
                    p.night.as_ref().unwrap_or(&p.day)
                } else {
                    &p.day
                };
                let pixel = p.manifest.sheet.scale == 1;
                let tint = self.night && p.night.is_none();
                if p.manifest.sheet.columns == 1 && p.manifest.sheet.rows == 1 {
                    return g.scene_texture(sheet, pixel, tint);
                }
                // Large imported atlases can share strips like built-ins. Adam7
                // needs full-frame decoding rather than a sequential row pass.
                return if p.manifest.sheet.scale == 4
                    && !png::Decoder::new(&sheet[..])
                        .read_header_info()
                        .expect("validated PNG header")
                        .interlaced
                {
                    g.storyboard(sheet, tint, pixel)
                } else {
                    g.scene_texture(sheet, pixel, tint)
                };
            }
            let sheet = SKINS[self.index].sheet;
            if self.choice.family == 0 {
                g.storyboard(sheet, self.night, true)
            } else {
                g.scene_texture(sheet, false, self.night)
            }
        })
    }
    pub fn item(&self, g: &Gfx, theme: usize, k: usize, x: f32, y: f32, w: f32, h: f32) {
        g.image(
            &self.items,
            Some(rect(k as f32 * 64., theme as f32 * 64., 64., 64.)),
            rect(x - w / 2., y - h / 2., w, h),
        );
    }
    pub fn effects(&self) -> crate::effects::Effects {
        use crate::effects::Preset;
        if let Some(custom) = &self.custom {
            return custom.pack.manifest.effects;
        }
        [Preset::Pixel, Preset::Soft][self.choice.family].into()
    }
    pub fn release_point(&self) -> (f32, f32) {
        if let Some(custom) = &self.custom {
            let drop = &custom.pack.manifest.drop;
            (12. + drop.x as f32, 9. + drop.y as f32)
        } else {
            [(230., 98.), (210., 66.)][self.choice.family]
        }
    }
    pub fn reward(&self, g: &Gfx, k: usize, x: f32, y: f32, w: f32, h: f32) {
        if let Some(custom) = &self.custom {
            g.image(
                &custom.icons,
                Some(rect(k as f32 * 64., 0., 64., 64.)),
                rect(x - w / 2., y - h / 2., w, h),
            );
        } else {
            self.item(g, self.choice.family, k, x, y, w, h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_sheets_match_the_animation_grids() {
        for (family, theme) in THEMES.iter().enumerate() {
            let (w, h) = [(16 * 148, 13 * 76), (592, 3 * 304)][family];
            for role in theme.roles {
                let skin = &SKINS[role.day];
                pack::rgba(skin.avatar, 112, 112).unwrap();
                pack::rgba(skin.thumbnail, 296, 152).unwrap();
                pack::rgba(skin.sheet, w, h).unwrap();
            }
        }
    }

    #[test]
    fn local_clock_follows_the_character() {
        assert_eq!(
            [5, 6, 17, 18, 23, 0].map(is_night),
            [true, false, false, true, true, true]
        );
        for (index, id) in ["forest", "autumn", "cat", "fox"].into_iter().enumerate() {
            let choice = Choice::from_skin(id);
            assert_eq!(choice.family, index / 2);
            assert_eq!(choice.role, index % 2);
            assert_eq!(SKINS[choice.scene(false)].id, id);
            assert_eq!(SKINS[choice.scene(true)].id, id);
        }
        assert_eq!(Choice::from_skin("unknown"), Choice::from_skin("cat"));
    }
}
