use fontdue::{Font, FontSettings, Metrics};
use sdl3_sys::everything::*;
use std::{borrow::Cow, collections::HashMap, ffi::CStr};

pub type Color = u32;
pub type Rect = SDL_FRect;
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
pub fn error() -> String {
    unsafe {
        CStr::from_ptr(SDL_GetError())
            .to_string_lossy()
            .into_owned()
    }
}

pub fn decode(bytes: &[u8]) -> (i32, i32, Vec<u8>) {
    let mut reader = png::Decoder::new(bytes).read_info().expect("PNG");
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).expect("PNG frame");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width as i32, info.height as i32, data)
}

fn moonlight_grade(data: &mut [u8]) {
    for px in data.chunks_exact_mut(4) {
        if px[3] == 0 {
            continue;
        }
        let (r, g, b) = (px[0] as f32, px[1] as f32, px[2] as f32);
        let light = (r + 2. * g + b) * 0.25;
        // Keep pale fur bright and preserve warm light from windows and lanterns.
        let highlight = (light - 180.).max(0.);
        let warm = (r - b).min(r - g + 32.).clamp(0., 100.) * (r - 128.).max(0.) / 100.;
        px[0] = (11. + 0.44 * r + 0.65 * highlight + 0.79 * warm) as u8;
        px[1] = (4. + 0.53 * g + 0.78 * highlight + 0.45 * warm) as u8;
        px[2] = (29. + 0.54 * b + 0.34 * light - 0.13 * warm) as u8;
    }
}

#[cfg(target_os = "macos")]
mod fallback;
#[cfg(target_os = "macos")]
mod quartz;
#[cfg(not(target_os = "macos"))]
mod sdl;
#[cfg(target_os = "macos")]
pub use quartz::{Renderer, Texture};
#[cfg(not(target_os = "macos"))]
pub use sdl::{Renderer, Texture};

struct Glyph {
    tex: Option<Texture>,
    m: Metrics,
}

// Reserve one em for characters outside the embedded subset so layout does
// not load any system fonts or textures while trying different text sizes.
fn advance(font: &Font, ch: char, size: u16) -> f32 {
    if font.has_glyph(ch) {
        font.metrics(ch, size as f32 * 2.).advance_width / 2.
    } else {
        size as f32
    }
}

fn rasterize(font: &Font, ch: char, size: u16) -> (Metrics, Vec<u8>) {
    let px = size as f32 * 2.;
    if font.has_glyph(ch) {
        return font.rasterize(ch, px);
    }
    #[cfg(target_os = "macos")]
    if let Some(glyph) = fallback::rasterize(ch, size) {
        return glyph;
    }
    let (mut m, a) = font.rasterize('？', px);
    m.advance_width = px;
    (m, a)
}

fn elide<'a>(font: &Font, s: &'a str, size: u16, limit: f32) -> Cow<'a, str> {
    let dots = advance(font, '…', size);
    let mut width = 0.;
    let mut end = 0;
    for (i, ch) in s.char_indices() {
        width += advance(font, ch, size);
        if width > limit {
            return if dots > limit {
                Cow::Borrowed("")
            } else {
                Cow::Owned(format!("{}…", &s[..end]))
            };
        }
        if width + dots <= limit {
            end = i + ch.len_utf8();
        }
    }
    Cow::Borrowed(s)
}

// Rasterize the small controls once. Short rotated texture segments can
// disappear on the SDL software renderer, especially on a 1x display.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Eye,
    Hidden,
    Shrink,
    Expand,
    Gear,
    Chevron(bool),
    Check,
    Book,
}

impl Icon {
    fn contains(self, x: f32, y: f32) -> bool {
        match self {
            Self::Eye | Self::Hidden => {
                let slit = x.hypot(y.abs() + 4.);
                let eye = (9.4..=11.3).contains(&slit) || x.hypot(y) <= 3.;
                let slash = (x - y).abs();
                if matches!(self, Self::Hidden) && slash < 3.7 {
                    slash < 1.3 && x.abs() < 8.8 && y.abs() < 8.8
                } else {
                    eye
                }
            }
            Self::Shrink | Self::Expand => {
                let (a, b) = if x > 0. { (x, -y) } else { (-x, y) };
                if b < 0. {
                    return false;
                }
                let tip = if matches!(self, Self::Expand) {
                    a.max(b)
                } else {
                    10. - a.min(b)
                };
                (a - b).abs() < 1.4 && a.min(b) > 1. && a.max(b) < 9.
                    || (7.0..9.).contains(&tip) && a.min(b) >= 1. && a.max(b) <= 9.
            }
            Self::Chevron(up) => {
                let y = if up { -y } else { y };
                x.abs() < 5.6 && (y + x.abs() * 0.85 - 2.).abs() < 1.25
            }
            Self::Gear => {
                let r = x.hypot(y);
                let tooth = x
                    .abs()
                    .min(y.abs())
                    .min((x.abs() - y.abs()).abs() * std::f32::consts::FRAC_1_SQRT_2);
                (3.2..=7.9).contains(&r) || (7.5..=10.).contains(&r) && tooth < 1.65
            }
            Self::Book => {
                let x = x.abs();
                let edge = (x - 4.5).powi(2) * 0.052;
                (x < 9.6 && ((y + 7. - edge).abs() < 0.8 || (y - 5. - edge).abs() < 0.8))
                    || ((x < 0.8 || (8.1..9.6).contains(&x)) && (-6.2..6.6).contains(&y))
            }
            Self::Check => {
                (x - y + 3.).abs() < 1.5 && (-5.0..=-0.4).contains(&x)
                    || (x + y - 1.).abs() < 1.5 && (-1.6..=5.2).contains(&x)
            }
        }
    }
}

pub struct Gfx {
    pub column: f32,
    full: bool,
    icons: HashMap<(Icon, Color), Texture>,
    pub canvas: Renderer,
    font: Font,
    glyphs: HashMap<(char, u16, Color), Glyph>,
}
impl std::ops::Deref for Gfx {
    type Target = Renderer;
    fn deref(&self) -> &Renderer {
        &self.canvas
    }
}
impl Gfx {
    pub fn new(window: *mut SDL_Window) -> Self {
        let canvas = Renderer::new(window);
        let font = Font::from_bytes(
            include_bytes!("../resources/ui.ttf").as_slice(),
            FontSettings::default(),
        )
        .unwrap();
        Self {
            canvas,
            font,
            column: 0.,
            full: false,
            icons: HashMap::new(),
            glyphs: HashMap::new(),
        }
    }
    pub fn clear_labels(&mut self) {
        self.glyphs.clear();
        self.icons.clear();
    }
    pub fn icon(&mut self, icon: Icon, x: f32, y: f32, color: Color) {
        let tex = self.icons.entry((icon, color)).or_insert_with(|| {
            let mut data = Vec::with_capacity(48 * 48 * 4);
            for y in 0..48 {
                for x in 0..48 {
                    let mut count = 0;
                    for dy in 0..4 {
                        for dx in 0..4 {
                            let pos = |i: i32| (i as f32 + 0.5) / 8. - 12.;
                            count += icon.contains(pos(4 * x + dx), pos(4 * y + dy)) as u16;
                        }
                    }
                    data.extend([
                        (color >> 16) as u8,
                        (color >> 8) as u8,
                        color as u8,
                        (255 * count / 16) as u8,
                    ]);
                }
            }

            self.canvas.texture(48, 48, data, false)
        });
        let side = if icon == Icon::Check { 21. } else { 19. };
        self.canvas.image(
            tex,
            None,
            rect(self.column + x - side / 2., y - side / 2., side, side),
        );
    }
    pub fn backdrop(&mut self, key: (usize, bool), draw: impl FnOnce(&Self)) {
        if !self.full {
            draw(self);
            return;
        }
        #[cfg(target_os = "macos")]
        if self.canvas.draw_background(key) {
            return;
        }
        draw(self);
        #[cfg(target_os = "macos")]
        self.canvas.remember_background(key);
        #[cfg(not(target_os = "macos"))]
        let _ = key;
    }
    pub fn begin(&mut self, w: i32, h: i32) {
        self.full = (w, h) == crate::ui::FULL;
        self.column = 0.;
        self.canvas.begin(w, h)
    }
    pub fn texture(&self, bytes: &[u8], pixel: bool) -> Texture {
        self.scene_texture(bytes, pixel, false)
    }
    pub fn storyboard(&self, bytes: &[u8], night: bool, _pixel: bool) -> Texture {
        #[cfg(target_os = "macos")]
        {
            Texture::Frames(quartz::Frames::load(bytes, night))
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.scene_texture(bytes, _pixel, night)
        }
    }
    pub fn scene_texture(&self, bytes: &[u8], pixel: bool, moonlight: bool) -> Texture {
        let (w, h, mut data) = decode(bytes);
        if moonlight {
            moonlight_grade(&mut data);
        }
        self.canvas.texture(w, h, data, pixel)
    }
    // Controls and previews share one native window. Source rectangles
    // always stay in the atlas coordinate system.
    pub fn image(&self, tex: &Texture, src: Option<Rect>, mut dst: Rect) {
        dst.x += self.column;
        self.canvas.image(tex, src, dst)
    }
    pub fn translucent(&self, mut dst: Rect, r: f32, c: Color, a: u8) {
        dst.x += self.column;
        self.canvas.translucent(dst, r, c, a)
    }
    pub fn line(&self, x: f32, y: f32, ex: f32, ey: f32, w: f32, c: Color) {
        self.canvas
            .line(self.column + x, y, self.column + ex, ey, w, c)
    }
    pub fn shape(&self, b: Rect, r: f32, c: Color) {
        self.translucent(b, r, c, 255)
    }
    pub fn dot(&self, x: f32, y: f32, r: f32, c: Color) {
        self.shape(rect(x - r, y - r, 2. * r, 2. * r), r, c)
    }

    pub fn width(&self, s: &str, size: u16) -> f32 {
        s.chars().map(|ch| advance(&self.font, ch, size)).sum()
    }
    pub fn text(&mut self, mut x: f32, base: f32, s: &str, size: u16, c: Color) -> f32 {
        for ch in s.chars() {
            if self.glyphs.len() >= 512 {
                self.glyphs.clear();
            }
            let glyph = self.glyphs.entry((ch, size, c)).or_insert_with(|| {
                let (m, a) = rasterize(&self.font, ch, size);
                let tex = if a.is_empty() {
                    None
                } else {
                    let rgba = a
                        .into_iter()
                        .flat_map(|a| [(c >> 16) as u8, (c >> 8) as u8, c as u8, a])
                        .collect();
                    Some(
                        self.canvas
                            .texture(m.width as i32, m.height as i32, rgba, false),
                    )
                };
                Glyph { tex, m }
            });
            let m = glyph.m;
            if let Some(tex) = &glyph.tex {
                let b = rect(
                    (((self.column + x) * 2.).round() + m.xmin as f32) / 2.,
                    base - (m.ymin + m.height as i32) as f32 / 2.,
                    m.width as f32 / 2.,
                    m.height as f32 / 2.,
                );
                self.canvas.image(tex, None, b);
            }
            x += m.advance_width / 2.;
        }
        x
    }
    pub fn center(&mut self, r: Rect, s: &str, size: u16, c: Color) {
        let s = elide(&self.font, s, size, r.w);
        let w = self.width(&s, size);
        self.text(
            r.x + (r.w - w) / 2.,
            (r.y + r.h / 2. + size as f32 * 0.36).round(),
            &s,
            size,
            c,
        );
    }
    pub fn fit(&mut self, x: f32, base: f32, s: &str, mut size: u16, c: Color, limit: f32) -> f32 {
        while size > 9 && self.width(s, size) > limit {
            size -= 1
        }
        self.text(x, base, &elide(&self.font, s, size, limit), size, c)
    }
}

pub struct Window(pub *mut SDL_Window);
impl Window {
    pub fn new() -> Self {
        unsafe {
            assert!(SDL_Init(SDL_INIT_VIDEO), "{}", error());
            let ptr = SDL_CreateWindow(
                c"工位爆金币".as_ptr(),
                crate::ui::FULL.0,
                crate::ui::FULL.1,
                SDL_WINDOW_HIDDEN
                    | SDL_WINDOW_TRANSPARENT
                    | SDL_WINDOW_BORDERLESS
                    | SDL_WINDOW_HIGH_PIXEL_DENSITY,
            );
            assert!(!ptr.is_null(), "{}", error());
            Self(ptr)
        }
    }
    pub fn pos(&self) -> (i32, i32) {
        let (mut x, mut y) = (0, 0);
        unsafe {
            SDL_GetWindowPosition(self.0, &mut x, &mut y);
        }
        (x, y)
    }
    pub fn move_to(&self, (x, y): (i32, i32)) {
        unsafe {
            SDL_SetWindowPosition(self.0, x, y);
        }
    }
    pub fn place(&self, size: (i32, i32), pos: Option<(i32, i32)>) {
        unsafe {
            let (w, h) = size;
            let mut area = SDL_Rect::default();
            let id = pos
                .map(|(x, y)| {
                    SDL_GetDisplayForPoint(&SDL_Point {
                        x: x + w / 2,
                        y: y + h / 2,
                    })
                })
                .unwrap_or_default();
            if id.0 == 0 || !SDL_GetDisplayUsableBounds(id, &mut area) {
                SDL_GetDisplayUsableBounds(SDL_GetPrimaryDisplay(), &mut area);
            }
            let right = area.x + area.w - w;
            let bottom = area.y + area.h - h;
            let (x, y) = pos
                .filter(|&(x, y)| {
                    x < area.x + area.w && x + w > area.x && y < area.y + area.h && y + h > area.y
                })
                .unwrap_or((right - 24, bottom - 24));
            SDL_SetWindowSize(self.0, w, h);
            self.move_to((
                x.clamp(area.x, right.max(area.x)),
                y.clamp(area.y, bottom.max(area.y)),
            ));
        }
    }
    pub fn pin(&self, on: bool) {
        unsafe {
            SDL_SetWindowAlwaysOnTop(self.0, on);
        }
    }
    pub fn raise(&self) {
        unsafe {
            SDL_ShowWindow(self.0);
            SDL_RaiseWindow(self.0);
        }
    }
    pub fn typing(&self, on: bool) {
        unsafe {
            if on {
                SDL_StartTextInput(self.0);
            } else {
                SDL_StopTextInput(self.0);
            }
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            #[cfg(not(target_os = "macos"))]
            SDL_DestroyRenderer(SDL_GetRenderer(self.0));
            SDL_DestroyWindow(self.0);
            SDL_Quit();
        }
    }
}
pub fn cursor() -> (i32, i32) {
    let (mut x, mut y) = (0., 0.);
    unsafe {
        SDL_GetGlobalMouseState(&mut x, &mut y);
    }
    (x as i32, y as i32)
}

#[cfg(test)]
mod tests {
    #[test]
    fn custom_labels_fit_even_with_unlisted_characters() {
        let font = super::Font::from_bytes(
            include_bytes!("../resources/ui.ttf").as_slice(),
            super::FontSettings::default(),
        )
        .unwrap();
        assert!(font.has_glyph('？') && font.has_glyph('…'));
        let name = "鹤羽骑士与竹林守护者";
        let label = super::elide(&font, name, 14, 60.);
        assert!(label.ends_with('…'));
        let width: f32 = label
            .chars()
            .map(|c| super::rasterize(&font, c, 14).0.advance_width / 2.)
            .sum();
        assert!(width <= 60.);
        assert_eq!(super::elide(&font, name, 14, 250.), name);
    }

    #[test]
    fn moonlight_keeps_alpha_and_warm_highlights() {
        let mut px = [
            0, 0, 0, 0, 40, 34, 48, 97, 255, 255, 255, 224, 255, 179, 48, 255,
        ];
        super::moonlight_grade(&mut px);
        assert_eq!(&px[..4], &[0, 0, 0, 0]);
        assert_eq!([px[7], px[11], px[15]], [97, 224, 255]);
        assert!(px[6] > px[4] && px[6] > px[5]);
        assert!(px[10] > px[6] && px[9] > px[5] && px[8] > px[4]);
        assert!(px[12] > px[13] && px[13] > px[14]);
    }
}
