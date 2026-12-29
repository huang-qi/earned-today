//! Let macOS draw missing characters without copying a CJK collection into memory.
use core_foundation::{
    base::{CFType, CFTypeRef, TCFType},
    string::{CFString, CFStringRef},
};
use core_graphics::{
    color_space::CGColorSpace, context::CGContext, geometry::CGPoint, sys::CGContextRef,
};
use fontdue::Metrics;
use foreign_types::ForeignType;

#[link(name = "CoreText", kind = "framework")]
extern "C" {
    fn CTFontCreateWithName(
        name: CFStringRef,
        size: f64,
        matrix: *const std::ffi::c_void,
    ) -> CFTypeRef;
    fn CTFontGetGlyphsForCharacters(
        font: CFTypeRef,
        chars: *const u16,
        glyphs: *mut u16,
        count: isize,
    ) -> bool;
    fn CTFontDrawGlyphs(
        font: CFTypeRef,
        glyphs: *const u16,
        positions: *const CGPoint,
        count: usize,
        context: CGContextRef,
    );
}

pub(super) fn rasterize(ch: char, size: u16) -> Option<(Metrics, Vec<u8>)> {
    let px = usize::from(size) * 2;
    let descent = px / 5;
    let name = CFString::new("PingFangSC-Medium");
    let mut units = [0; 2];
    let chars = ch.encode_utf16(&mut units);
    let mut glyphs = [0; 2];
    // CoreText returns a retained reference. Both UTF-16 buffers hold up to
    // two units; a surrogate pair maps to one glyph followed by zero.
    let font = unsafe {
        let ptr = CTFontCreateWithName(name.as_concrete_TypeRef(), px as f64, std::ptr::null());
        if ptr.is_null() {
            return None;
        }
        let font = CFType::wrap_under_create_rule(ptr);
        if !CTFontGetGlyphsForCharacters(
            ptr,
            chars.as_ptr(),
            glyphs.as_mut_ptr(),
            chars.len() as isize,
        ) || glyphs[0] == 0
        {
            return None;
        }
        font
    };
    let mut mask = CGContext::create_bitmap_context(
        None,
        px,
        px + descent,
        8,
        px,
        &CGColorSpace::create_device_gray(),
        0,
    );
    mask.data().fill(0);
    mask.set_gray_fill_color(1., 1.);
    mask.set_allows_font_smoothing(false);
    let origin = CGPoint::new(0., descent as f64);
    // The context and font remain alive until the synchronous draw completes.
    unsafe {
        CTFontDrawGlyphs(
            font.as_CFTypeRef(),
            glyphs.as_ptr(),
            &origin,
            1,
            mask.as_ptr(),
        )
    };
    let metrics = Metrics {
        width: px,
        height: px + descent,
        ymin: -(descent as i32),
        advance_width: px as f32,
        ..Metrics::default()
    };
    Some((metrics, mask.data().to_vec()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn draws_chinese_characters_in_one_em() {
        let (metrics, mask) = super::rasterize('鹤', 14).unwrap();
        assert_eq!(metrics.advance_width, 28.);
        assert_eq!(mask.len(), metrics.width * metrics.height);
        assert!(mask.contains(&0) && mask.iter().any(|&a| a > 128));
        assert_ne!(mask, super::rasterize('竹', 14).unwrap().1);
    }
}
