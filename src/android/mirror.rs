// The source is never stretched, re-sampled into a new bitmap or redrawn
// inside its foreground rect. Fade only its reflection into the frosted
// backdrop. The same code runs in the editor preview and on the wallpaper.
// Portrait views keep the frosted backdrop: reflecting the narrow side margins
// breaks the continuity of the portrait composition.
use super::jni::{Kind::*, Mode::*, *};
use core::ffi::CStr;
type Rect = [f32; 4];

/// Mirror padding is intentional only for landscape views. Portrait views use
/// the blurred backdrop that is already drawn underneath the foreground.
fn landscape(view: [f32; 2]) -> bool {
    view[0].is_finite() && view[1].is_finite() && view[0] > view[1]
}

fn margins([w, h]: [f32; 2], [x, y, iw, ih]: Rect, mut draw: impl FnMut(Rect, Rect) -> Result<(), V>) -> Result<(), V> {
    if ![w, h, iw, ih].iter().all(|v| v.is_finite() && *v > 0.) || !x.is_finite() || !y.is_finite() {
        return Ok(());
    }
    let (l, r) = (x.clamp(0., w), (x + iw).clamp(0., w));
    let (t, b) = (y.clamp(0., h), (y + ih).clamp(0., h));
    // Cap the reflected band on panoramic or severely letterboxed images:
    // avoid a second copy of the whole subject appearing in a large margin.
    if t > 0.1 {
        draw([0., 0., w, t], [0., t, 0., (t - ih * 0.25).max(0.)])?;
    }
    if b < h - 0.1 {
        draw([0., b, w, h], [0., b, 0., (b + ih * 0.25).min(h)])?;
    }
    if l > 0.1 {
        draw([0., t, l, b], [l, 0., (l - iw * 0.25).max(0.), 0.])?;
    }
    if r < w - 0.1 {
        draw([r, t, w, b], [r, 0., (r + iw * 0.25).min(w), 0.])?;
    }
    Ok(())
}

pub(super) fn paint(env: Env, canvas: usize, bitmap: usize, view: [f32; 2], image: [f32; 2], rect: Rect) -> Result<(), V> {
    if !landscape(view) {
        return Ok(());
    }
    let [x, y, w, h] = rect;
    if image[0] <= 0. || image[1] <= 0. || w <= 0. || h <= 0. {
        return Ok(());
    }
    if x <= 0.1 && y <= 0.1 && x + w >= view[0] - 0.1 && y + h >= view[1] - 0.1 {
        return Ok(());
    }
    let create = |class: &'static CStr, desc: &'static CStr, args: &[u64]| -> R {
        let value = env.alloc(class)?;
        env.call(Special, class, c"<init>", desc, Void, value.p(), args)?;
        Ok(value)
    };
    let tile = |name| env.field(true, c"android/graphics/Shader$TileMode", name, c"Landroid/graphics/Shader$TileMode;", Object, 0, None);
    let mirror = tile(c"MIRROR")?;
    let clamp = tile(c"CLAMP")?;
    let mask = env.field(true, c"android/graphics/PorterDuff$Mode", c"DST_IN", c"Landroid/graphics/PorterDuff$Mode;", Object, 0, None)?;
    let shader = create(
        c"android/graphics/BitmapShader",
        c"(Landroid/graphics/Bitmap;Landroid/graphics/Shader$TileMode;Landroid/graphics/Shader$TileMode;)V",
        &[bitmap as u64, mirror.0, mirror.0],
    )?;
    // Composed shaders may otherwise sample nearest-neighbour even with FILTER_BITMAP_FLAG.
    if env.field(true, c"android/os/Build$VERSION", c"SDK_INT", c"I", Int, 0, None)?.i() >= 33 {
        env.call(Virtual, c"android/graphics/BitmapShader", c"setFilterMode", c"(I)V", Void, shader.p(), &[2])?;
    }
    let matrix = create(c"android/graphics/Matrix", c"()V", &[])?;
    let f = |v: f32| v.to_bits() as u64;
    let paint = create(c"android/graphics/Paint", c"(I)V", &[2])?;
    margins(view, rect, |bounds, fade| {
        let [a, b, c, d] = fade;
        // The last drawn pixel is centered on a half-integer. Reflect it
        // around the raster edge, not the fractional source boundary.
        let offset = |edge: f32| 2. * (((edge + 0.5) as i32 as f32) - edge);
        env.call(Virtual, c"android/graphics/Matrix", c"setScale", c"(FF)V", Void, matrix.p(), &[f(w / image[0]), f(h / image[1])])?;
        env.call(Virtual, c"android/graphics/Matrix", c"postTranslate", c"(FF)Z", Bool, matrix.p(), &[f(x + offset(a)), f(y + offset(b))])?;
        env.call(Virtual, c"android/graphics/Shader", c"setLocalMatrix", c"(Landroid/graphics/Matrix;)V", Void, shader.p(), &[matrix.0])?;
        let alpha = create(
            c"android/graphics/LinearGradient",
            c"(FFFFIILandroid/graphics/Shader$TileMode;)V",
            &[f(a), f(b), f(c), f(d), 0xffffffff, 0x00ffffff, clamp.0],
        )?;
        let composite = create(
            c"android/graphics/ComposeShader",
            c"(Landroid/graphics/Shader;Landroid/graphics/Shader;Landroid/graphics/PorterDuff$Mode;)V",
            &[shader.0, alpha.0, mask.0],
        )?;
        env.call(
            Virtual,
            c"android/graphics/Paint",
            c"setShader",
            c"(Landroid/graphics/Shader;)Landroid/graphics/Shader;",
            Object,
            paint.p(),
            &[composite.0],
        )?;
        let [left, top, right, bottom] = bounds;
        env.call(
            Virtual,
            c"android/graphics/Canvas",
            c"drawRect",
            c"(FFFFLandroid/graphics/Paint;)V",
            Void,
            canvas,
            &[f(left), f(top), f(right), f(bottom), paint.0],
        )?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_padding_is_landscape_only() {
        assert!(landscape([3840., 2512.]));
        assert!(!landscape([2512., 3840.]));
        assert!(!landscape([1000., 1000.]));
        assert!(!landscape([f32::NAN, 2000.]));
    }
    #[test]
    fn margins_exclude_the_image() {
        for (x, y, w, h) in
            [(0., 159., 3840., 2194.), (100., 0., 3640., 2512.), (100., 200., 800., 1100.), (-20., 0., 3880., 2512.), (0., 0., 3840., 2512.)]
        {
            let mut area = 0.;
            assert!(margins([3840., 2512.], [x, y, w, h], |[l, t, r, b], [a, c, d, e]| {
                assert!(l >= 0. && t >= 0. && r <= 3840. && b <= 2512. && l < r && t < b);
                assert!(r <= x || l >= x + w || b <= y || t >= y + h);
                assert!((a != d) ^ (c != e));
                area += (r - l) * (b - t);
                Ok(())
            })
            .is_ok());
            assert_eq!(area, 3840. * 2512. - w.min(3840.) * h.min(2512.));
        }
    }
}
