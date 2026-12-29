use super::{error, rect, Color, Rect};
use sdl3_sys::everything::*;
use std::ptr::null;
pub struct Texture(*mut SDL_Texture);
impl Drop for Texture {
    fn drop(&mut self) {
        unsafe { SDL_DestroyTexture(self.0) }
    }
}
impl Texture {
    fn new(r: *mut SDL_Renderer, w: i32, h: i32, data: &[u8], pixel: bool) -> Self {
        assert_eq!(data.len(), (w * h * 4) as usize);
        unsafe {
            let tex = SDL_CreateTexture(r, SDL_PIXELFORMAT_RGBA32, SDL_TEXTUREACCESS_STATIC, w, h);
            assert!(!tex.is_null(), "{}", error());
            assert!(SDL_UpdateTexture(tex, null(), data.as_ptr().cast(), w * 4));
            SDL_SetTextureBlendMode(tex, SDL_BLENDMODE_BLEND);
            SDL_SetTextureScaleMode(
                tex,
                if pixel {
                    SDL_SCALEMODE_NEAREST
                } else {
                    SDL_SCALEMODE_LINEAR
                },
            );
            Self(tex)
        }
    }
    fn color(&self, c: Color, alpha: u8) {
        unsafe {
            SDL_SetTextureColorMod(self.0, (c >> 16) as u8, (c >> 8) as u8, c as u8);
            SDL_SetTextureAlphaMod(self.0, alpha);
        }
    }
}
pub struct Renderer {
    pub renderer: *mut SDL_Renderer,
    round: Texture,
}
impl Renderer {
    pub fn new(window: *mut SDL_Window) -> Self {
        let renderer = unsafe { SDL_CreateRenderer(window, null()) };
        assert!(!renderer.is_null(), "{}", error());
        let mut data = Vec::new();
        for y in 0..130 {
            for x in 0..130 {
                let dx = (x as f32 - 64.5).abs() - 1.;
                let dy = (y as f32 - 64.5).abs() - 1.;
                let a = ((64.5 - dx.max(0.).hypot(dy.max(0.))) * 255.).clamp(0., 255.);
                data.extend([255, 255, 255, a as u8]);
            }
        }
        let round = Texture::new(renderer, 130, 130, &data, false);

        Self { renderer, round }
    }
    pub fn texture(&self, w: i32, h: i32, rgba: Vec<u8>, pixel: bool) -> Texture {
        Texture::new(self.renderer, w, h, &rgba, pixel)
    }
    pub fn clip(&self, b: Option<Rect>) {
        let clip = b.map(|r| SDL_Rect {
            x: r.x as _,
            y: r.y as _,
            w: r.w as _,
            h: r.h as _,
        });
        unsafe {
            SDL_SetRenderClipRect(self.renderer, clip.as_ref().map_or(null(), |r| r));
        }
    }
    pub fn begin(&self, w: i32, h: i32) {
        unsafe {
            let (mut rw, mut rh) = (0, 0);
            SDL_GetRenderOutputSize(self.renderer, &mut rw, &mut rh);
            SDL_SetRenderScale(self.renderer, rw as f32 / w as f32, rh as f32 / h as f32);
            SDL_SetRenderDrawColor(self.renderer, 0, 0, 0, 0);
            SDL_RenderClear(self.renderer);
        }
    }
    pub fn finish(&self) {
        unsafe {
            SDL_RenderPresent(self.renderer);
        }
    }
    pub fn image(&self, tex: &Texture, src: Option<Rect>, dst: Rect) {
        unsafe {
            SDL_RenderTexture(
                self.renderer,
                tex.0,
                src.as_ref().map_or(null(), |r| r),
                &dst,
            );
        }
    }
    pub fn rotate(&self, tex: &Texture, src: Rect, dst: Rect, angle: f64, center: SDL_FPoint) {
        unsafe {
            SDL_RenderTextureRotated(
                self.renderer,
                tex.0,
                &src,
                &dst,
                angle,
                &center,
                SDL_FLIP_NONE,
            );
        }
    }
    pub fn translucent(&self, b: Rect, r: f32, c: Color, alpha: u8) {
        if b.w <= 0. || b.h <= 0. {
            return;
        }
        let radius = r.min((b.w.min(b.h) - 0.01) / 2.).max(0.01);
        self.round.color(c, alpha);
        unsafe {
            SDL_RenderTexture9Grid(
                self.renderer,
                self.round.0,
                null(),
                64.,
                64.,
                64.,
                64.,
                radius / 64.,
                &b,
            );
        }
    }
    pub fn line(&self, x: f32, y: f32, ex: f32, ey: f32, width: f32, c: Color) {
        let len = (ex - x).hypot(ey - y);
        self.round.color(c, 255);
        self.rotate(
            &self.round,
            rect(61., 61., 8., 8.),
            rect(x, y - width / 2., len, width),
            f64::from((ey - y).atan2(ex - x).to_degrees()),
            SDL_FPoint {
                x: 0.,
                y: width / 2.,
            },
        );
    }
}
