use core::ffi::c_void;
type Object = *mut c_void;
type Env = *const *const *const c_void;
// Stable JNI function slots from jni.h. The caller supplies a fresh private
// int[] for each call. No borrowed JVM memory escapes the call.
#[no_mangle]
pub unsafe extern "system" fn Java_app_kabewe_engine_Policy_transform(
    env: Env,
    _: Object,
    array: Object,
    op: i32,
    n: i32,
    opts: i32,
    anchor: i32,
) -> i32 {
    if array.is_null() {
        return -1;
    }
    let table = *env;
    let len: unsafe extern "system" fn(Env, Object) -> i32 = core::mem::transmute(*table.add(171));
    let get: unsafe extern "system" fn(Env, Object, *mut u8) -> *mut i32 =
        core::mem::transmute(*table.add(187));
    let release: unsafe extern "system" fn(Env, Object, *mut i32, i32) =
        core::mem::transmute(*table.add(195));
    let size = len(env, array);
    if size
        != match op {
            6 => 2048,
            7 => 1206,
            _ => 4102,
        }
    {
        return -1;
    }
    let p = get(env, array, core::ptr::null_mut());
    if p.is_null() {
        return -1;
    }
    let data = core::slice::from_raw_parts_mut(p, size as usize);
    let result = match op {
        6 => {
            crate::pixels::blur(data);
            0
        }
        7 => {
            crate::pixels::mountains(data, n);
            0
        }
        _ => crate::gallery::transform(data, op, n, opts, anchor),
    };
    release(env, array, p, 0);
    result
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_classify(
    _: Env,
    _: Object,
    w: i32,
    h: i32,
) -> i32 {
    if w <= 0 || h <= 0 || w == h {
        0
    } else if w < h {
        1
    } else {
        2
    }
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_step(
    _: Env,
    _: Object,
    pos: i64,
    elapsed: i64,
    mode: i32,
    custom: i64,
    delta: i32,
) -> i64 {
    let interval = crate::playback::interval(mode, custom);
    let tick = if interval > 0 {
        elapsed.max(0) / interval
    } else {
        0
    };
    pos.wrapping_add(tick).wrapping_add(delta as i64)
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_accept(
    _: Env,
    _: Object,
    id: i32,
    bytes: i64,
    free: i64,
) -> u8 {
    (id >= 3 && id < 2051 && (1..=4294967296).contains(&bytes) && free >= 134217728) as u8
}

// JNI byte[] access. JNI_ABORT avoids copying immutable input back.
#[no_mangle]
pub unsafe extern "system" fn Java_app_kabewe_engine_Policy_testBytes(
    env: Env,
    _: Object,
    array: Object,
    rule: i32,
) -> u8 {
    if array.is_null() {
        return 0;
    }
    let table = *env;
    let len: unsafe extern "system" fn(Env, Object) -> i32 = core::mem::transmute(*table.add(171));
    let get: unsafe extern "system" fn(Env, Object, *mut u8) -> *mut u8 =
        core::mem::transmute(*table.add(184));
    let release: unsafe extern "system" fn(Env, Object, *mut u8, i32) =
        core::mem::transmute(*table.add(192));
    let size = len(env, array);
    if size <= 0 {
        return 0;
    }
    let ptr = get(env, array, core::ptr::null_mut());
    if ptr.is_null() {
        return 0;
    }
    let result = crate::network::check(core::slice::from_raw_parts(ptr, size as usize), rule);
    release(env, array, ptr, 2);
    result
}
