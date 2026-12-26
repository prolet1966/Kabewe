use super::jni::{bits, Env, Kind::Float};
use crate::display::Fit;

// Compute all four coordinates in one pass, without boxing or splitting pairs.
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Framing_rustInit__IIFFIIIIZF(
    env: Env,
    this: usize,
    iw: i32,
    ih: i32,
    width: f32,
    height: f32,
    mode: i32,
    zoom: i32,
    dx: i32,
    dy: i32,
    pan: u8,
    page: f32,
) {
    let rect = Fit { image: (iw, ih), viewport: (width, height), mode, zoom, shift: (dx, dy), pan: pan != 0, page }.rect();
    env.finish((|| {
        for (name, value) in [c"left", c"top", c"width", c"height"].into_iter().zip(rect) {
            env.field(false, c"app/kabewe/engine/Framing", name, c"F", Float, this, Some(value.to_bits() as u64))?;
        }
        Ok(bits(0))
    })());
}
