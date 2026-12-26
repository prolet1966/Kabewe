#![cfg_attr(target_os = "android", no_std)]
mod playback;
#[cfg(target_os = "android")]
#[panic_handler]
fn panic(_: &::core::panic::PanicInfo) -> ! {
    unsafe { ::core::arch::asm!("brk #0", options(noreturn)) }
}
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_Core_pick(
    _: usize,
    _: usize,
    mask: i64,
    anchor: i32,
    elapsed: i64,
    mode: i32,
    custom: i64,
    shuffle: i32,
    seed: i64,
    pos: i64,
) -> i32 {
    playback::pick(mask, anchor, elapsed, mode, custom, shuffle, seed, pos)
}
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_Core_delay(
    _: usize,
    _: usize,
    elapsed: i64,
    mode: i32,
    custom: i64,
) -> i64 {
    playback::delay(elapsed, mode, custom)
}
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_Core_sample(
    _: usize,
    _: usize,
    w: i32,
    h: i32,
    b: i64,
    t: i32,
) -> i32 {
    playback::sample(w, h, b, t)
}
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_Core_ridge(
    _: usize,
    _: usize,
    x: i32,
    l: i32,
    p: i64,
) -> i32 {
    playback::ridge(x, l, p)
}
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_Core_day(_: usize, _: usize, ms: i64, n: i32) -> i64 {
    playback::day(ms, n)
}

mod display;
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_Framing_pair(
    _: usize,
    _: usize,
    iw: i32,
    ih: i32,
    w: f32,
    h: f32,
    mode: i32,
    zoom: i32,
    dx: i32,
    dy: i32,
    pan: u8,
    page: f32,
    size: u8,
) -> i64 {
    let r = display::Fit {
        image: (iw, ih),
        viewport: (w, h),
        mode,
        zoom,
        shift: (dx, dy),
        pan: pan != 0,
        page,
    }
    .rect();
    let i = if size != 0 { 2 } else { 0 };
    ((r[i].to_bits() as i64) << 32) | r[i + 1].to_bits() as i64
}
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_PortraitPan_drag(
    _: usize,
    _: usize,
    page: f32,
    start: f32,
    dx: f32,
    dy: f32,
    width: i32,
) -> f32 {
    display::drag(page, start, dx, dy, width)
}
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_PortraitPan_offsetAction(
    _: usize,
    _: usize,
    last: f32,
    value: f32,
) -> i32 {
    if !(0.0..=1.0).contains(&value) {
        0
    } else if (last - value).abs() > 0.0001 {
        2
    } else {
        1
    }
}
#[no_mangle]
pub extern "C" fn Java_app_kabewe_engine_Walls_deadline(
    _: usize,
    _: usize,
    wait: i64,
    failures: i32,
    ok: u8,
    fps: i32,
    active: u8,
    spent: i64,
) -> i64 {
    let wait = if wait > 0 {
        wait.saturating_sub(spent.max(0)).max(1)
    } else {
        0
    };
    let (next, delay) = display::deadline(wait, failures, ok != 0, fps, active != 0);
    (delay << 2) | next as i64
}

mod gallery;
mod network;
mod pixels;
mod platform;
mod runtime;

#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_schedule(
    _: usize,
    _: usize,
    count: i32,
    anchor: i32,
    elapsed: i64,
    local: i64,
    mode: i32,
    custom: i64,
    sequence: i32,
    seed: i64,
    pos: i64,
) -> i64 {
    playback::schedule(
        count, anchor, elapsed, local, mode, custom, sequence, seed, pos,
    )
}
mod discovery;
mod android;

// The freestanding arm64 build has no libc. Volatile writes keep LLVM from
// lowering this implementation back into a call to memset.
#[cfg(target_os="android")]
#[no_mangle]
unsafe extern "C" fn memset(ptr:*mut core::ffi::c_void,c:i32,len:usize)->*mut core::ffi::c_void {
 let dst=ptr.cast::<u8>();
 let mut n=0;
 while n<len && (dst.add(n) as usize)&7!=0 {dst.add(n).write_volatile(c as u8);n+=1;}
 let fill=u64::from_ne_bytes([c as u8;8]);
 while len-n>=8{dst.add(n).cast::<u64>().write_volatile(fill);n+=8;}
 while n<len{dst.add(n).write_volatile(c as u8);n+=1;}
 ptr
}
