use super::jni::{Kind::*, Mode::*, *};
// PortraitPan.rustInit()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_PortraitPan_rustInit__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = bits(1056964608);
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"page", c"F", Float, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = bits(2143289344);
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"last", c"F", Float, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// PortraitPan.page()F
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_PortraitPan_page__(env: Env, this: usize) -> f32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/PortraitPan", c"page", c"F", Float, s[0].p(), None)?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    f32::from_bits(result as u32)
}
// PortraitPan.end()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_PortraitPan_end__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"tracking", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// PortraitPan.reset()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_PortraitPan_reset__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"end", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = bits(2143289344);
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"last", c"F", Float, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = bits(1056964608);
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"page", c"F", Float, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// PortraitPan.down(FF)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_PortraitPan_down__FF(env: Env, this: usize, a0: f32, a1: f32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = float(a0);
        local[2] = float(a1);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"downX", c"F", Float, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"downY", c"F", Float, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/PortraitPan", c"page", c"F", Float, s[1].p(), None)?;
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"start", c"F", Float, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"tracking", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// PortraitPan.offset(F)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_PortraitPan_offset__F(env: Env, this: usize, a0: f32) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = float(a0);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/PortraitPan", c"last", c"F", Float, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Static, c"app/kabewe/engine/PortraitPan", c"offsetAction", c"(FF)I", Int, 0, &[s[0].0, s[1].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    if s[0].i() == 0 {
                        block = 11;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"last", c"F", Float, s[0].p(), Some(s[1].0))?;
                    block = 11;
                }
                11 => {
                    s[0] = local[2].clone();
                    s[1] = int(2);
                    if s[0].i() == s[1].i() {
                        block = 17;
                        continue;
                    }
                    s[0] = int(0);
                    return Ok(s[0].clone());
                }
                17 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"end", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"update", c"(F)Z", Bool, s[0].p(), &[s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// PortraitPan.move(FFI)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_PortraitPan_move__FFI(env: Env, this: usize, a0: f32, a1: f32, a2: i32) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = float(a0);
        local[2] = float(a1);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/PortraitPan", c"tracking", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 23;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/PortraitPan", c"page", c"F", Float, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/PortraitPan", c"start", c"F", Float, s[2].p(), None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/PortraitPan", c"downX", c"F", Float, s[3].p(), None)?;
                    s[4] = local[1].clone();
                    s[3] = float(s[3].f() - s[4].f());
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/PortraitPan", c"downY", c"F", Float, s[4].p(), None)?;
                    s[5] = local[2].clone();
                    s[4] = float(s[4].f() - s[5].f());
                    s[5] = local[3].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/PortraitPan",
                        c"drag",
                        c"(FFFFI)F",
                        Float,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"update", c"(F)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 23;
                        continue;
                    }
                    s[0] = int(1);
                    block = 25;
                    continue;
                }
                23 => {
                    s[0] = int(0);
                    block = 25;
                }
                25 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// PortraitPan.update(F)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_PortraitPan_update__F(env: Env, this: usize, a0: f32) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = float(a0);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/PortraitPan", c"page", c"F", Float, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = int(if s[0].f() == s[1].f() {
                        0
                    } else if s[0].f() > s[1].f() {
                        1
                    } else {
                        -1
                    });
                    if s[0].i() != 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = int(0);
                    return Ok(s[0].clone());
                }
                8 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/PortraitPan", c"page", c"F", Float, s[0].p(), Some(s[1].0))?;
                    s[0] = int(1);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
