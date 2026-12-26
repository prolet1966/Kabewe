// Six 7-tap passes using Android's opaque ARGB representation. The scratch
// half is supplied by the caller to avoid allocating on the render thread.
fn rgb(r: u32, g: u32, b: u32) -> i32 {
    (0xff000000 | (r << 16) | (g << 8) | b) as i32
}
fn channels(color: i32) -> [u32; 3] {
    let c = color as u32;
    [(c >> 16) & 255, (c >> 8) & 255, c & 255]
}
pub fn blur(data: &mut [i32]) {
    let (mut src, mut dst) = data.split_at_mut(1024);
    for pass in 0..6 {
        let horizontal = pass % 2 == 0;
        for y in 0..32usize {
            for x in 0..32usize {
                let (mut r, mut g, mut b) = (0, 0, 0);
                for d in -3..=3 {
                    let offset = |a: usize| (a as i32 + d).clamp(0, 31) as usize;
                    let id = if horizontal {
                        y * 32 + offset(x)
                    } else {
                        offset(y) * 32 + x
                    };
                    let [a, c, e] = channels(src[id]);
                    r += a;
                    g += c;
                    b += e;
                }
                dst[y * 32 + x] = rgb(r / 7, g / 7, b / 7);
            }
        }
        core::mem::swap(&mut src, &mut dst);
    }
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_tone(
    _: usize,
    _: usize,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
) -> i32 {
    let (mut red, mut green, mut blue) = (0, 0, 0);
    for pixel in [a, b, c, d] {
        let [r, g, b] = channels(pixel);
        red += r;
        green += g;
        blue += b;
    }
    rgb(red / 9 + 24, green / 9 + 28, blue / 9 + 36)
}
pub fn mountains(data: &mut [i32], phase: i32) {
    for (i, height) in data.iter_mut().enumerate() {
        *height = crate::playback::ridge((i % 201) as i32 * 5, (i / 201) as i32, phase as i64);
    }
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_grid(
    _: usize,
    _: usize,
    width: i32,
    wide: u8,
    total: i32,
    limit: i32,
    page: i32,
) -> i64 {
    let columns = ((width.max(0) - if wide != 0 { 130 } else { 20 }) / 216).clamp(2, 6);
    let limit = match limit {
        12 | 24 | 30 | 48 => limit,
        _ => 30,
    };
    let pages = ((total.clamp(0, 2051) + limit - 1) / limit).max(1);
    let page = page.clamp(0, pages - 1);
    ((columns as i64) << 48) | ((limit as i64) << 32) | ((pages as i64) << 16) | page as i64
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_fit(
    _: usize,
    _: usize,
    mode: i32,
    bg: i32,
    zoom: i32,
    x: i32,
    y: i32,
) -> i64 {
    let mut v = 0;
    for part in [
        mode.clamp(0, 2),
        if bg == 4 { 4 } else { bg.clamp(0, 3) },
        zoom.clamp(50, 250),
        x.clamp(-100, 100) + 100,
        y.clamp(-100, 100) + 100,
    ] {
        v = (v << 8) | part as i64;
    }
    v
}
