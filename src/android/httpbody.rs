use super::jni::{Kind::*, Mode::*, *};
// HttpBody.rustInit(Ljava/net/HttpURLConnection;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_HttpBody_rustInit__Ljava_net_HttpURLConnection_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 4usize;
        loop {
            match block {
                4 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/HttpBody",
                        c"connection",
                        c"Ljava/net/HttpURLConnection;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[1] = env.call(
                        Virtual,
                        c"java/net/HttpURLConnection",
                        c"getContentEncoding",
                        c"()Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    if s[1].p() != 0 {
                        block = 19;
                        continue;
                    }
                    s[1] = local[1].clone();
                    s[2] = env.text16("Transfer-Encoding")?;
                    s[1] = env.call(
                        Virtual,
                        c"java/net/HttpURLConnection",
                        c"getHeaderField",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    if s[1].p() != 0 {
                        block = 19;
                        continue;
                    }
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"java/net/HttpURLConnection", c"getContentLengthLong", c"()J", Long, s[1].p(), &[])?;
                    block = 21;
                    continue;
                }
                19 => {
                    s[1] = bits(18446744073709551615);
                    block = 21;
                }
                21 => {
                    env.field(false, c"app/kabewe/engine/HttpBody", c"remaining", c"J", Long, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// HttpBody.record(J)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_HttpBody_record__J(env: Env, this: usize, a0: i64) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/HttpBody", c"remaining", c"J", Long, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"body", c"(JJ)J", Long, 0, &[s[0].0, s[1].0])?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = bits(18446744073709551614);
                    s[0] = int(if s[0].l() == s[1].l() {
                        0
                    } else if s[0].l() > s[1].l() {
                        1
                    } else {
                        -1
                    });
                    if s[0].i() != 0 {
                        block = 15;
                        continue;
                    }
                    s[0] = env.alloc(c"java/io/EOFException")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("truncated")?;
                    env.call(Special, c"java/io/EOFException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                }
                15 => {
                    s[0] = local[3].clone();
                    s[1] = bits(18446744073709551613);
                    s[0] = int(if s[0].l() == s[1].l() {
                        0
                    } else if s[0].l() > s[1].l() {
                        1
                    } else {
                        -1
                    });
                    if s[0].i() != 0 {
                        block = 25;
                        continue;
                    }
                    s[0] = env.alloc(c"java/io/EOFException")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("excess data")?;
                    env.call(Special, c"java/io/EOFException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                }
                25 => {
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/HttpBody", c"remaining", c"J", Long, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// HttpBody.read()I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_HttpBody_read__(env: Env, this: usize) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/HttpBody", c"in", c"Ljava/io/InputStream;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/io/InputStream", c"read", c"()I", Int, s[0].p(), &[])?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    if s[1].i() >= 0 {
                        block = 10;
                        continue;
                    }
                    s[1] = bits(18446744073709551615);
                    block = 12;
                    continue;
                }
                10 => {
                    s[1] = int(1);
                    block = 12;
                }
                12 => {
                    env.call(Virtual, c"app/kabewe/engine/HttpBody", c"record", c"(J)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// HttpBody.read([BII)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_HttpBody_read___3BII(env: Env, this: usize, a0: usize, a1: i32, a2: i32) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/HttpBody", c"in", c"Ljava/io/InputStream;", Object, s[0].p(), None)?;
                            s[1] = local[1].clone();
                            s[2] = local[2].clone();
                            s[3] = local[3].clone();
                            s[0] = env.call(Virtual, c"java/io/InputStream", c"read", c"([BII)I", Int, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                            local[4] = s[0].clone();
                            block = 9;
                        }
                        9 => {
                            block = 29;
                            continue;
                        }
                        11 => {
                            local[5] = s[0].clone();
                            s[0] = env.text16("unexpected end of stream")?;
                            s[1] = local[5].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/net/ProtocolException",
                                c"getMessage",
                                c"()Ljava/lang/String;",
                                Object,
                                s[1].p(),
                                &[],
                            )?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() != 0 {
                                block = 20;
                                continue;
                            }
                            s[0] = local[5].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        20 => {
                            s[0] = env.alloc(c"java/io/EOFException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("truncated")?;
                            env.call(Special, c"java/io/EOFException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            s[1] = local[5].clone();
                            s[0] = env.call(
                                Virtual,
                                c"java/io/EOFException",
                                c"initCause",
                                c"(Ljava/lang/Throwable;)Ljava/lang/Throwable;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            env.cast(s[0].p(), c"java/io/EOFException")?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        29 => {
                            s[0] = local[0].clone();
                            s[1] = local[4].clone();
                            s[1] = bits(s[1].i() as u64);
                            env.call(Virtual, c"app/kabewe/engine/HttpBody", c"record", c"(J)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[4].clone();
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
            if (1..9).contains(&block) && env.instance(ex.p(), c"java/net/ProtocolException")? {
                s[0] = ex;
                block = 11;
                continue;
            }
            return Err(ex);
        }
    })());
    result as i32
}
// HttpBody.skip(J)J
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_HttpBody_skip__J(env: Env, this: usize, a0: i64) -> i64 {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/HttpBody", c"in", c"Ljava/io/InputStream;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/io/InputStream", c"skip", c"(J)J", Long, s[0].p(), &[s[1].0])?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.call(Virtual, c"app/kabewe/engine/HttpBody", c"record", c"(J)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[3].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i64
}
// HttpBody.close()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_HttpBody_close__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[0].clone();
                            env.call(Special, c"java/io/FilterInputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 4;
                        }
                        4 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/HttpBody",
                                c"connection",
                                c"Ljava/net/HttpURLConnection;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            env.call(Virtual, c"java/net/HttpURLConnection", c"disconnect", c"()V", Void, s[0].p(), &[])?;
                            block = 16;
                            continue;
                        }
                        9 => {
                            local[1] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/HttpBody",
                                c"connection",
                                c"Ljava/net/HttpURLConnection;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            env.call(Virtual, c"java/net/HttpURLConnection", c"disconnect", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[1].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        16 => {
                            return Ok(bits(0));
                        }
                        _ => unreachable!(),
                    }
                }
            })();
            let ex = match run {
                Ok(v) => return Ok(v),
                Err(v) => v,
            };
            if (1..4).contains(&block) {
                s[0] = ex;
                block = 9;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
