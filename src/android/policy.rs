use super::jni::{Kind::*, Mode::*, *};
// Policy.matches(Ljava/lang/String;I)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_matches__Ljava_lang_String_2I(env: Env, this: usize, a0: usize, a1: i32) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    if s[0].p() == 0 {
                        block = 11;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = env.field(true, c"java/nio/charset/StandardCharsets", c"UTF_8", c"Ljava/nio/charset/Charset;", Object, 0, None)?;
                    s[0] =
                        env.call(Virtual, c"java/lang/String", c"getBytes", c"(Ljava/nio/charset/Charset;)[B", Object, s[0].p(), &[s[1].0])?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"testBytes", c"([BI)Z", Bool, 0, &[s[0].0, s[1].0])?;
                    if s[0].i() == 0 {
                        block = 11;
                        continue;
                    }
                    s[0] = int(1);
                    block = 13;
                    continue;
                }
                11 => {
                    s[0] = int(0);
                    block = 13;
                }
                13 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Policy.blur([I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_blur___3I(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[2] = int(0);
                    s[3] = int(0);
                    s[4] = int(0);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"transform",
                        c"([IIIII)I",
                        Int,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    if s[0].i() == 0 {
                        block = 13;
                        continue;
                    }
                    s[0] = env.alloc(c"java/lang/IllegalArgumentException")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("blur")?;
                    env.call(Special, c"java/lang/IllegalArgumentException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                }
                13 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Policy.mountains([IJ)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_mountains___3IJ(env: Env, this: usize, a0: usize, a1: i64) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(7);
                    s[2] = local[1].clone();
                    s[3] = bits(130);
                    if s[3].l() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[2] = bits(s[2].l().wrapping_div(s[3].l()) as u64);
                    s[3] = bits(65535);
                    s[2] = bits((s[2].l() & s[3].l()) as u64);
                    s[2] = int(s[2].l() as i32);
                    s[3] = int(0);
                    s[4] = int(0);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"transform",
                        c"([IIIII)I",
                        Int,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    if s[0].i() == 0 {
                        block = 18;
                        continue;
                    }
                    s[0] = env.alloc(c"java/lang/IllegalArgumentException")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("scene")?;
                    env.call(Special, c"java/lang/IllegalArgumentException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                }
                18 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Policy.flags([ILjava/util/BitSet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_flags___3ILjava_util_BitSet_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    if s[0].p() != 0 {
                        block = 4;
                        continue;
                    }
                    return Ok(bits(0));
                }
                4 => {
                    s[0] = local[1].clone();
                    s[1] = int(0);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[3] = s[0].clone();
                    block = 9;
                }
                9 => {
                    s[0] = local[3].clone();
                    if s[0].i() < 0 {
                        block = 29;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = int(2051);
                    if s[0].i() >= s[1].i() {
                        block = 29;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    s[2] = s[0].clone();
                    s[3] = s[1].clone();
                    s[2] = env.at(Int, s[2].p(), s[3].i(), None)?;
                    s[3] = local[2].clone();
                    s[2] = bits((s[2].i() | s[3].i()) as u64);
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[1].clone();
                    s[1] = local[3].clone();
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[3] = s[0].clone();
                    block = 9;
                    continue;
                }
                29 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Policy.result([IIIII)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_result___3IIIII(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        local[4] = bits(a4 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"transform",
                        c"([IIIII)I",
                        Int,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] = local[5].clone();
                    if s[0].i() < 0 {
                        block = 13;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[1] = int(2051);
                    if s[0].i() <= s[1].i() {
                        block = 19;
                        continue;
                    }
                    block = 13;
                }
                13 => {
                    s[0] = env.alloc(c"java/lang/IllegalStateException")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("Invalid queue")?;
                    env.call(Special, c"java/lang/IllegalStateException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                }
                19 => {
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    s[2] = local[5].clone();
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"(I)V", Void, s[1].p(), &[s[2].0])?;
                    local[6] = s[0].clone();
                    s[0] = int(0);
                    local[7] = s[0].clone();
                    block = 27;
                }
                27 => {
                    s[0] = local[7].clone();
                    s[1] = local[5].clone();
                    if s[0].i() >= s[1].i() {
                        block = 42;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[1] = local[0].clone();
                    s[2] = int(2051);
                    s[3] = local[7].clone();
                    s[2] = bits(s[2].i().wrapping_add(s[3].i()) as u64);
                    s[1] = env.at(Int, s[1].p(), s[2].i(), None)?;
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    local[7] = int(local[7].i().wrapping_add(1));
                    block = 27;
                    continue;
                }
                42 => {
                    s[0] = local[6].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Policy.queue(Ljava/util/BitSet;Ljava/util/BitSet;Ljava/util/BitSet;Ljava/lang/String;ZZ)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_queue__Ljava_util_BitSet_2Ljava_util_BitSet_2Ljava_util_BitSet_2Ljava_lang_String_2ZZ(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: u8,
    a5: u8,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 13] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        local[4] = bits(a4 as u64);
        local[5] = bits(a5 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = int(4102);
                            s[0] = env.array(Int, s[0].i(), None)?;
                            local[6] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = local[0].clone();
                            s[2] = int(1);
                            env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"flags",
                                c"([ILjava/util/BitSet;I)V",
                                Void,
                                0,
                                &[s[0].0, s[1].0, s[2].0],
                            )?;
                            s[0] = local[6].clone();
                            s[1] = local[1].clone();
                            s[2] = int(2);
                            env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"flags",
                                c"([ILjava/util/BitSet;I)V",
                                Void,
                                0,
                                &[s[0].0, s[1].0, s[2].0],
                            )?;
                            s[0] = local[6].clone();
                            s[1] = local[2].clone();
                            s[2] = int(4);
                            env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"flags",
                                c"([ILjava/util/BitSet;I)V",
                                Void,
                                0,
                                &[s[0].0, s[1].0, s[2].0],
                            )?;
                            s[0] = int(0);
                            local[7] = s[0].clone();
                            s[0] = local[3].clone();
                            if s[0].p() == 0 {
                                block = 57;
                                continue;
                            }
                            s[0] = local[3].clone();
                            s[1] = env.text16(",")?;
                            s[0] = env.call(
                                Virtual,
                                c"java/lang/String",
                                c"split",
                                c"(Ljava/lang/String;)[Ljava/lang/String;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            local[8] = s[0].clone();
                            s[0] = local[8].clone();
                            s[0] = env.length(s[0].p())?;
                            local[9] = s[0].clone();
                            s[0] = int(0);
                            local[10] = s[0].clone();
                            block = 29;
                        }
                        29 => {
                            s[0] = local[10].clone();
                            s[1] = local[9].clone();
                            if s[0].i() >= s[1].i() {
                                block = 57;
                                continue;
                            }
                            s[0] = local[8].clone();
                            s[1] = local[10].clone();
                            s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                            local[11] = s[0].clone();
                            s[0] = local[7].clone();
                            s[1] = int(2051);
                            if s[0].i() != s[1].i() {
                                block = 41;
                                continue;
                            }
                            block = 57;
                            continue;
                        }
                        41 => {
                            s[0] = local[6].clone();
                            s[1] = int(2051);
                            s[2] = local[7].clone();
                            s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                            s[2] = local[11].clone();
                            s[2] = env.call(Static, c"java/lang/Integer", c"parseInt", c"(Ljava/lang/String;)I", Int, 0, &[s[2].0])?;
                            env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                            local[7] = int(local[7].i().wrapping_add(1));
                            block = 50;
                        }
                        50 => {
                            block = 54;
                            continue;
                        }
                        52 => {
                            local[12] = s[0].clone();
                            block = 54;
                        }
                        54 => {
                            local[10] = int(local[10].i().wrapping_add(1));
                            block = 29;
                            continue;
                        }
                        57 => {
                            s[0] = local[6].clone();
                            s[1] = local[5].clone();
                            if s[1].i() == 0 {
                                block = 63;
                                continue;
                            }
                            s[1] = int(1);
                            block = 65;
                            continue;
                        }
                        63 => {
                            s[1] = int(0);
                            block = 65;
                        }
                        65 => {
                            s[2] = local[7].clone();
                            s[3] = local[3].clone();
                            if s[3].p() == 0 {
                                block = 71;
                                continue;
                            }
                            s[3] = int(1);
                            block = 73;
                            continue;
                        }
                        71 => {
                            s[3] = int(0);
                            block = 73;
                        }
                        73 => {
                            s[4] = local[4].clone();
                            if s[4].i() == 0 {
                                block = 78;
                                continue;
                            }
                            s[4] = int(2);
                            block = 80;
                            continue;
                        }
                        78 => {
                            s[4] = int(0);
                            block = 80;
                        }
                        80 => {
                            s[3] = bits((s[3].i() | s[4].i()) as u64);
                            s[4] = int(0);
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"result",
                                c"([IIIII)Ljava/util/ArrayList;",
                                Object,
                                0,
                                &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                            )?;
                            return Ok(s[0].clone());
                        }
                        _ => unreachable!(),
                    }
                }
            })();
            let ex = match run {
                Ok(v) => return Ok(v),
                Err(v) => v,
            };
            if (41..50).contains(&block) && env.instance(ex.p(), c"java/lang/NumberFormatException")? {
                s[0] = ex;
                block = 52;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// Policy.oriented(Ljava/util/ArrayList;Ljava/util/function/IntUnaryOperator;ZI)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_oriented__Ljava_util_ArrayList_2Ljava_util_function_IntUnaryOperator_2ZI(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
    a3: i32,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 9] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(4102);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    local[4] = s[0].clone();
                    s[0] = int(0);
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[6] = s[0].clone();
                    block = 9;
                }
                9 => {
                    s[0] = local[6].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 47;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    s[0] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[0].p(), &[])?;
                    local[7] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[7].clone();
                    s[0] = env.call(Virtual, c"java/util/function/IntUnaryOperator", c"applyAsInt", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[8] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[7].clone();
                    s[2] = local[8].clone();
                    s[3] = int(1);
                    if s[2].i() != s[3].i() {
                        block = 29;
                        continue;
                    }
                    s[2] = int(16);
                    block = 37;
                    continue;
                }
                29 => {
                    s[2] = local[8].clone();
                    s[3] = int(2);
                    if s[2].i() != s[3].i() {
                        block = 35;
                        continue;
                    }
                    s[2] = int(32);
                    block = 37;
                    continue;
                }
                35 => {
                    s[2] = int(0);
                    block = 37;
                }
                37 => {
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[4].clone();
                    s[1] = int(2051);
                    s[2] = local[5].clone();
                    local[5] = int(local[5].i().wrapping_add(1));
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[2] = local[7].clone();
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    block = 9;
                    continue;
                }
                47 => {
                    s[0] = local[4].clone();
                    s[1] = int(2);
                    s[2] = local[5].clone();
                    s[3] = local[2].clone();
                    if s[3].i() == 0 {
                        block = 55;
                        continue;
                    }
                    s[3] = int(1);
                    block = 57;
                    continue;
                }
                55 => {
                    s[3] = int(0);
                    block = 57;
                }
                57 => {
                    s[4] = local[3].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"result",
                        c"([IIIII)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Policy.visible(Ljava/util/BitSet;Ljava/util/BitSet;Ljava/util/BitSet;Z)Ljava/util/BitSet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_visible__Ljava_util_BitSet_2Ljava_util_BitSet_2Ljava_util_BitSet_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: u8,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 9] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(4102);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[2] = int(1);
                    env.call(Static, c"app/kabewe/engine/Policy", c"flags", c"([ILjava/util/BitSet;I)V", Void, 0, &[s[0].0, s[1].0, s[2].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[1].clone();
                    s[2] = int(2);
                    env.call(Static, c"app/kabewe/engine/Policy", c"flags", c"([ILjava/util/BitSet;I)V", Void, 0, &[s[0].0, s[1].0, s[2].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[2].clone();
                    s[2] = int(4);
                    env.call(Static, c"app/kabewe/engine/Policy", c"flags", c"([ILjava/util/BitSet;I)V", Void, 0, &[s[0].0, s[1].0, s[2].0])?;
                    s[0] = local[1].clone();
                    if s[0].p() != 0 {
                        block = 20;
                        continue;
                    }
                    s[0] = int(0);
                    block = 22;
                    continue;
                }
                20 => {
                    s[0] = int(1);
                    block = 22;
                }
                22 => {
                    s[1] = local[2].clone();
                    if s[1].p() != 0 {
                        block = 27;
                        continue;
                    }
                    s[1] = int(0);
                    block = 29;
                    continue;
                }
                27 => {
                    s[1] = int(2);
                    block = 29;
                }
                29 => {
                    s[0] = bits((s[0].i() | s[1].i()) as u64);
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 35;
                        continue;
                    }
                    s[1] = int(4);
                    block = 37;
                    continue;
                }
                35 => {
                    s[1] = int(0);
                    block = 37;
                }
                37 => {
                    s[0] = bits((s[0].i() | s[1].i()) as u64);
                    local[5] = s[0].clone();
                    s[0] = env.alloc(c"java/util/BitSet")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/BitSet", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[6] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = int(8);
                    s[2] = int(0);
                    s[3] = local[5].clone();
                    s[4] = int(0);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"result",
                        c"([IIIII)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[7] = s[0].clone();
                    block = 52;
                }
                52 => {
                    s[0] = local[7].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 65;
                        continue;
                    }
                    s[0] = local[7].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    s[0] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[0].p(), &[])?;
                    local[8] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = local[8].clone();
                    env.call(Virtual, c"java/util/BitSet", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 52;
                    continue;
                }
                65 => {
                    s[0] = local[6].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Policy.membership(Ljava/util/BitSet;Ljava/util/BitSet;Ljava/util/BitSet;Z)Ljava/util/BitSet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_membership__Ljava_util_BitSet_2Ljava_util_BitSet_2Ljava_util_BitSet_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: u8,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(4102);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[2] = int(1);
                    env.call(Static, c"app/kabewe/engine/Policy", c"flags", c"([ILjava/util/BitSet;I)V", Void, 0, &[s[0].0, s[1].0, s[2].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[1].clone();
                    s[2] = int(4);
                    env.call(Static, c"app/kabewe/engine/Policy", c"flags", c"([ILjava/util/BitSet;I)V", Void, 0, &[s[0].0, s[1].0, s[2].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[2].clone();
                    s[2] = int(8);
                    env.call(Static, c"app/kabewe/engine/Policy", c"flags", c"([ILjava/util/BitSet;I)V", Void, 0, &[s[0].0, s[1].0, s[2].0])?;
                    s[0] = env.alloc(c"java/util/BitSet")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/BitSet", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[5] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[1].clone();
                    if s[1].p() != 0 {
                        block = 25;
                        continue;
                    }
                    s[1] = int(5);
                    block = 32;
                    continue;
                }
                25 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 30;
                        continue;
                    }
                    s[1] = int(3);
                    block = 32;
                    continue;
                }
                30 => {
                    s[1] = int(4);
                    block = 32;
                }
                32 => {
                    s[2] = int(0);
                    s[3] = int(0);
                    s[4] = int(0);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"result",
                        c"([IIIII)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[6] = s[0].clone();
                    block = 39;
                }
                39 => {
                    s[0] = local[6].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 52;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    s[0] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[0].p(), &[])?;
                    local[7] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = local[7].clone();
                    env.call(Virtual, c"java/util/BitSet", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 39;
                    continue;
                }
                52 => {
                    s[0] = local[5].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
