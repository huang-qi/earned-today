use super::{rect, Color, Rect};
use core_graphics::{
    base::{kCGBitmapByteOrder32Little, kCGImageAlphaPremultipliedFirst},
    color_space::CGColorSpace,
    context::{CGContext, CGInterpolationQuality},
    data_provider::CGDataProvider,
    geometry::{CGPoint, CGRect, CGSize},
    image::CGImage,
};
use foreign_types::ForeignType;
use objc2::{class, msg_send, runtime::AnyObject};
use sdl3_sys::everything::*;
use std::{ptr::null_mut, sync::Arc};

const FORMAT: u32 = kCGImageAlphaPremultipliedFirst | kCGBitmapByteOrder32Little;

fn bounds(r: Rect) -> CGRect {
    CGRect::new(
        &CGPoint::new(r.x as _, r.y as _),
        &CGSize::new(r.w as _, r.h as _),
    )
}

pub enum Texture {
    Image(CGImage),
    Frames(Frames),
}

// All v1 frame widths divide evenly into 37-pixel strips. Share identical
// strips across frames instead of keeping the full decoded scene in RAM.
pub struct Frames {
    stride: usize,
    offsets: Box<[u32]>,
    pixels: Box<[u8]>,
}
impl Frames {
    const STRIP_WIDTH: usize = 37;
    const STRIP_BYTES: usize = Self::STRIP_WIDTH * 4;
    pub fn load(bytes: &[u8], night: bool) -> Self {
        use std::collections::HashMap;
        let mut png = png::Decoder::new(bytes).read_info().unwrap();
        let stride = png.info().width as usize / Self::STRIP_WIDTH;
        assert_eq!(stride * Self::STRIP_WIDTH, png.info().width as usize);
        assert_eq!(png.info().color_type, png::ColorType::Rgba);
        let mut unique = HashMap::<Box<[u8]>, u32>::new();
        let mut offsets = Vec::with_capacity(png.info().height as usize * stride);
        let mut pixels = Vec::new();
        let mut line = Vec::new();
        while let Some(row) = png.next_row().unwrap() {
            line.clear();
            line.extend_from_slice(row.data());
            if night {
                super::moonlight_grade(&mut line);
            }
            for part in line.chunks_exact(Self::STRIP_BYTES) {
                if let Some(&offset) = unique.get(part) {
                    offsets.push(offset);
                    continue;
                }
                // A sheet is at most 32 MiB. Store one offset per strip, and
                // omit the alpha channel only where all 37 pixels are opaque.
                let offset = u32::try_from(pixels.len()).unwrap();
                unique.insert(part.into(), offset);
                offsets.push(offset);
                if part.chunks_exact(4).all(|px| px[3] == 255) {
                    pixels.push(3);
                    for px in part.chunks_exact(4) {
                        pixels.extend_from_slice(&px[..3]);
                    }
                } else {
                    pixels.push(4);
                    pixels.extend_from_slice(part);
                }
            }
        }
        Self {
            stride,
            offsets: offsets.into_boxed_slice(),
            pixels: pixels.into_boxed_slice(),
        }
    }
    pub fn frame(&self, x: usize, y: usize, width: usize, height: usize) -> Vec<u8> {
        let mut data = vec![255u8; width * height * 4];
        for (row, dst) in (y..y + height).zip(data.chunks_exact_mut(width * 4)) {
            let start = row * self.stride + x / Self::STRIP_WIDTH;
            for (&offset, strip) in self.offsets[start..]
                .iter()
                .zip(dst.chunks_exact_mut(Self::STRIP_BYTES))
            {
                let src = &self.pixels[offset as usize..];
                if src[0] == 4 {
                    strip.copy_from_slice(&src[1..=Self::STRIP_BYTES]);
                } else {
                    for (rgba, rgb) in strip.chunks_exact_mut(4).zip(src[1..].chunks_exact(3)) {
                        rgba[..3].copy_from_slice(rgb);
                    }
                }
            }
        }
        data
    }
}

pub struct Renderer {
    window: *mut SDL_Window,
    ctx: CGContext,
    rgb: CGColorSpace,
    size: (i32, i32),
    layer: *mut AnyObject,
    bg: Option<((usize, bool), CGImage)>,
    stage: *mut AnyObject,
    stage_ctx: Option<CGContext>,
    in_stage: bool,
    pub split: bool,
}

impl Renderer {
    pub fn new(window: *mut SDL_Window) -> Self {
        let rgb = CGColorSpace::create_device_rgb();
        let ctx = CGContext::create_bitmap_context(None, 1, 1, 8, 0, &rgb, FORMAT);
        // SDL owns the NSWindow and its content view for the renderer's lifetime.
        let layer = unsafe {
            let ptr = SDL_GetPointerProperty(
                SDL_GetWindowProperties(window),
                SDL_PROP_WINDOW_COCOA_WINDOW_POINTER,
                null_mut(),
            ) as *mut AnyObject;
            assert!(!ptr.is_null());
            let view: *mut AnyObject = msg_send![ptr, contentView];
            let _: () = msg_send![view, setWantsLayer: true];
            let root: *mut AnyObject = msg_send![view, layer];
            let layer: *mut AnyObject = msg_send![class!(CALayer), layer];
            let _: () = msg_send![root,addSublayer:layer];
            layer
        };
        let stage: *mut AnyObject = unsafe { msg_send![class!(CALayer), layer] };
        unsafe {
            let _: () = msg_send![layer,addSublayer:stage];
        }
        Self {
            window,
            ctx,
            rgb,
            size: (0, 0),
            layer,
            bg: None,
            stage,
            stage_ctx: None,
            in_stage: false,
            split: false,
        }
    }

    pub fn texture(&self, w: i32, h: i32, rgba: Vec<u8>, pixel: bool) -> Texture {
        Texture::Image(self.bitmap(w, h, rgba, pixel))
    }
    fn bitmap(&self, w: i32, h: i32, mut rgba: Vec<u8>, pixel: bool) -> CGImage {
        assert_eq!(rgba.len(), w as usize * h as usize * 4);
        for px in rgba.chunks_exact_mut(4) {
            let a = px[3] as u16;
            px.swap(0, 2);
            if a < 255 {
                for c in &mut px[..3] {
                    *c = ((*c as u16 * a + 127) / 255) as u8;
                }
            }
        }
        let source = CGDataProvider::from_buffer(Arc::new(rgba));
        CGImage::new(
            w as usize,
            h as usize,
            8,
            32,
            w as usize * 4,
            &self.rgb,
            FORMAT,
            &source,
            !pixel,
            0,
        )
    }

    // Publish both layers together. A separate commit while switching between
    // the idle stage and the full card can expose the desktop for one frame.
    pub fn frame_transaction(&self) -> impl Drop {
        struct Frame;
        impl Drop for Frame {
            fn drop(&mut self) {
                unsafe {
                    let _: () = msg_send![class!(CATransaction), commit];
                }
            }
        }
        unsafe {
            let _: () = msg_send![class!(CATransaction), begin];
            let _: () = msg_send![class!(CATransaction),setDisableActions:true];
        }
        Frame
    }

    pub fn split(&mut self, show: bool) -> bool {
        let changed = self.split != show;
        if changed {
            self.split = show;
            if !show {
                self.stage_ctx = None;
                unsafe {
                    let _: () = msg_send![self.stage,setContents:null_mut::<AnyObject>()];
                }
            }
        }
        changed
    }

    pub fn begin_stage(&mut self) {
        if self.stage_ctx.is_none() {
            let scale = unsafe { SDL_GetWindowPixelDensity(self.window) }.max(1.) as f64;
            let ctx = CGContext::create_bitmap_context(
                None,
                (296. * scale) as _,
                (152. * scale) as _,
                8,
                0,
                &self.rgb,
                FORMAT,
            );
            ctx.translate(0., 152. * scale);
            ctx.scale(scale, -scale);
            ctx.translate(-12., -9.);
            self.stage_ctx = Some(ctx);
            unsafe {
                let _: () = msg_send![self.stage,setContentsScale:scale];
                // CALayer uses a bottom-left origin. Art uses the top left.
                let origin =
                    objc2_core_foundation::CGPoint::new(12., crate::ui::FULL.1 as f64 - 9. - 152.);
                let size = objc2_core_foundation::CGSize::new(296., 152.);
                let _: () =
                    msg_send![self.stage,setFrame:objc2_core_foundation::CGRect::new(origin,size)];
            }
        }
        std::mem::swap(&mut self.ctx, self.stage_ctx.as_mut().unwrap());
        self.in_stage = true;
        self.ctx.clear_rect(bounds(rect(12., 9., 296., 152.)));
    }
    pub fn end_stage(&mut self) {
        self.finish();
        std::mem::swap(&mut self.ctx, self.stage_ctx.as_mut().unwrap());
        self.in_stage = false;
    }
    pub fn begin(&mut self, w: i32, h: i32) {
        let scale = unsafe { SDL_GetWindowPixelDensity(self.window) }.max(1.);
        let size = (
            (w as f32 * scale).round() as i32,
            (h as f32 * scale).round() as i32,
        );
        if self.size != size {
            self.ctx = CGContext::create_bitmap_context(
                None,
                size.0 as _,
                size.1 as _,
                8,
                0,
                &self.rgb,
                FORMAT,
            );
            self.size = size;
            self.bg = None;
            self.stage_ctx = None;
            self.ctx.translate(0., size.1 as f64);
            self.ctx.scale(scale as f64, -(scale as f64));
            unsafe {
                let _: () = msg_send![self.layer,setContentsScale:scale as f64];
                let _: () = msg_send![self.layer,setFrame:objc2_core_foundation::CGRect::new(objc2_core_foundation::CGPoint::ZERO,objc2_core_foundation::CGSize::new(w as f64,h as f64))];
            }
        }
        self.ctx.clear_rect(bounds(rect(0., 0., w as _, h as _)));
    }

    pub fn remember_background(&mut self, key: (usize, bool)) {
        self.bg = self.ctx.create_image().map(|img| (key, img));
    }
    pub fn draw_background(&self, key: (usize, bool)) -> bool {
        if let Some((cached, img)) = &self.bg {
            if *cached == key {
                self.ctx.save();
                let (w, h) = crate::ui::FULL;
                self.ctx.translate(0., h as f64);
                self.ctx.scale(1., -1.);
                self.ctx
                    .set_blend_mode(core_graphics::context::CGBlendMode::Copy);
                self.ctx
                    .draw_image(bounds(rect(0., 0., w as _, h as _)), img);
                self.ctx.restore();
                return true;
            }
        }
        false
    }
    pub fn finish(&self) {
        let layer = if self.in_stage {
            self.stage
        } else {
            self.layer
        };
        let frame = self.ctx.create_image().unwrap();
        unsafe {
            let _: () = msg_send![layer,setContents:frame.as_ptr() as *mut AnyObject];
        }
    }

    pub fn image(&self, t: &Texture, src: Option<Rect>, b: Rect) {
        let temp;
        let (image, pixel) = match t {
            Texture::Image(img) => {
                temp = src.and_then(|s| img.cropped(bounds(s)));
                (temp.as_ref().unwrap_or(img), false)
            }
            Texture::Frames(frames) => {
                let r = src.expect("frame rectangle");
                let rgba = frames.frame(r.x as usize, r.y as usize, r.w as usize, r.h as usize);
                let pixel = r.w == 148.;
                temp = Some(self.bitmap(r.w as i32, r.h as i32, rgba, pixel));
                (temp.as_ref().unwrap(), pixel)
            }
        };
        let ctx = &self.ctx;
        ctx.save();
        ctx.set_interpolation_quality(if pixel {
            CGInterpolationQuality::CGInterpolationQualityNone
        } else {
            CGInterpolationQuality::CGInterpolationQualityLow
        });
        ctx.translate(b.x as _, (b.y + b.h) as _);
        ctx.scale(1., -1.);
        ctx.draw_image(bounds(rect(0., 0., b.w, b.h)), image);
        ctx.restore();
    }

    pub fn clip(&self, b: Option<Rect>) {
        if let Some(b) = b {
            self.ctx.save();
            self.ctx.clip_to_rect(bounds(b));
        } else {
            self.ctx.restore();
        }
    }

    pub fn translucent(&self, b: Rect, r: f32, c: Color, alpha: u8) {
        let ctx = &self.ctx;
        let (x, y, w, h) = (b.x as f64, b.y as f64, b.w as f64, b.h as f64);
        if w <= 0. || h <= 0. {
            return;
        }
        let r = (r as f64).min(w.min(h) * 0.5);
        ctx.set_rgb_fill_color(
            (c >> 16) as f64 / 255.,
            ((c >> 8) & 255) as f64 / 255.,
            (c & 255) as f64 / 255.,
            alpha as f64 / 255.,
        );
        if r == 0. {
            ctx.fill_rect(bounds(b));
            return;
        }
        if w == 2. * r && h == 2. * r {
            ctx.fill_ellipse_in_rect(bounds(b));
            return;
        }
        ctx.begin_path();
        ctx.move_to_point(x + r, y);
        ctx.add_line_to_point(x + w - r, y);
        ctx.add_quad_curve_to_point(x + w, y, x + w, y + r);
        ctx.add_line_to_point(x + w, y + h - r);
        ctx.add_quad_curve_to_point(x + w, y + h, x + w - r, y + h);
        ctx.add_line_to_point(x + r, y + h);
        ctx.add_quad_curve_to_point(x, y + h, x, y + h - r);
        ctx.add_line_to_point(x, y + r);
        ctx.add_quad_curve_to_point(x, y, x + r, y);
        ctx.fill_path();
    }

    pub fn line(&self, x: f32, y: f32, ex: f32, ey: f32, width: f32, c: Color) {
        let ctx = &self.ctx;
        ctx.set_rgb_stroke_color(
            (c >> 16) as f64 / 255.,
            ((c >> 8) & 255) as f64 / 255.,
            (c & 255) as f64 / 255.,
            1.,
        );
        ctx.set_line_width(width as f64);
        ctx.begin_path();
        ctx.move_to_point(x as _, y as _);
        ctx.add_line_to_point(ex as _, ey as _);
        ctx.stroke_path();
    }
}

#[link(name = "QuartzCore", kind = "framework")]
extern "C" {}

#[cfg(test)]
mod tests {
    use super::Frames;
    use crate::{gfx, theme::SKINS};

    #[test]
    fn storyboard_dedup_is_lossless() {
        for skin in &SKINS[..2] {
            let (width, height) = (148, 76);
            for night in [false, true] {
                let bytes = skin.sheet;
                let (w, h, mut pixels) = gfx::decode(bytes);
                if night {
                    gfx::moonlight_grade(&mut pixels);
                }
                let sheet = Frames::load(bytes, night);
                let retained = sheet.pixels.len() + size_of_val(&*sheet.offsets);
                // Only multi-frame sheets use strip sharing in Art::scene.
                if w as usize > width || h as usize > height {
                    assert!(
                        retained < pixels.len() / 3,
                        "{} bytes for {}",
                        retained,
                        skin.name
                    );
                }
                for y in (0..h as usize).step_by(height) {
                    for x in (0..w as usize).step_by(width) {
                        let data = sheet.frame(x, y, width, height);
                        for (dy, row) in data.chunks_exact(4 * width).enumerate() {
                            let offset = ((y + dy) * w as usize + x) * 4;
                            assert!(
                                row == &pixels[offset..offset + row.len()],
                                "{} frame {x},{y}, row {dy}",
                                skin.name
                            );
                        }
                    }
                }
            }
        }
    }
}
