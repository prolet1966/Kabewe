// All times crossing the Android boundary are milliseconds except the stream clock.
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_readPlan(
    _: usize,
    _: usize,
    attempt: i32,
    transient: u8,
    cancelled: u8,
) -> i32 {
    if cancelled != 0 {
        -2
    } else if attempt == 0 {
        0
    } else if attempt == 1 && transient != 0 {
        1200
    } else {
        -1
    }
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_chunk(
    _: usize,
    _: usize,
    remaining: i32,
    n: i32,
    elapsed_ns: i64,
) -> i32 {
    if elapsed_ns > 30_000_000_000 {
        -1
    } else if n < 0 {
        if remaining == 16 * 1024 * 1024 {
            -3
        } else {
            remaining
        }
    } else if n > remaining {
        -2
    } else {
        remaining - n
    }
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_period(_: usize, _: usize, rate: i32) -> i64 {
    match rate {
        0 => 3600000,
        1 => 21600000,
        2 => 86400000,
        _ => -1,
    }
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_collect(
    _: usize,
    _: usize,
    valid: u8,
    stopped: u8,
    added: i32,
    reused: i32,
    failed: i32,
    target: i32,
) -> u8 {
    (valid != 0 && stopped == 0 && added as i64 + reused as i64 + (failed as i64) < target as i64)
        as u8
}
// 0: hidden, 1: paint current, 2: reuse, 3: enqueue decode, 4: built-in scene.
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_frame(
    _: usize,
    _: usize,
    ready: u8,
    visible: u8,
    current: i32,
    next: i32,
    last: i32,
    cached: u8,
) -> i32 {
    if ready == 0 || visible == 0 {
        0
    } else if current == next {
        1
    } else if last == next && cached != 0 {
        2
    } else if next >= 3 {
        3
    } else {
        4
    }
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_fps(
    _: usize,
    _: usize,
    preferred: i32,
    pause: u8,
    saving: u8,
) -> i32 {
    if pause != 0 && saving != 0 {
        0
    } else {
        preferred.clamp(0, 60)
    }
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_preset(_: usize, _: usize, index: i32) -> i32 {
    let (fps, quality, cache, trim) = match index {
        0 => (0, 2, 6, 1),
        2 => (24, 0, 32, 0),
        _ => (12, 3, 14, 0),
    };
    fps | (quality << 8) | (cache << 16) | (trim << 24)
}
