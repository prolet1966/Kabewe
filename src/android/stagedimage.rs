use super::jni::{Kind::*, Mode::*, *};
// StagedImage.rustInit(Ljava/io/File;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_StagedImage_rustInit__Ljava_io_File_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("incoming")?;
                    s[2] = env.text16(".tmp")?;
                    s[3] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"java/io/File",
                        c"createTempFile",
                        c"(Ljava/lang/String;Ljava/lang/String;Ljava/io/File;)Ljava/io/File;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/StagedImage", c"file", c"Ljava/io/File;", Object, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// StagedImage.digest()[B
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_StagedImage_digest__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/StagedImage", c"hash", c"[B", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"[B", c"clone", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"[B")?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// StagedImage.download(Ljava/io/File;Ljava/util/function/BooleanSupplier;Ljava/util/concurrent/Callable;)Lapp/kabewe/engine/StagedImage;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_StagedImage_download__Ljava_io_File_2Ljava_util_function_BooleanSupplier_2Ljava_util_concurrent_Callable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[3] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/StagedImage",
                        c"bind0",
                        c"(Ljava/io/File;Ljava/util/concurrent/Callable;Ljava/util/function/BooleanSupplier;)Ljava/util/concurrent/Callable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/NetworkRetry",
                        c"read",
                        c"(Ljava/util/function/BooleanSupplier;Ljava/util/concurrent/Callable;)Ljava/lang/Object;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    env.cast(s[0].p(), c"app/kabewe/engine/StagedImage")?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// StagedImage.local(Ljava/io/File;Ljava/io/InputStream;)Lapp/kabewe/engine/StagedImage;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_StagedImage_local__Ljava_io_File_2Ljava_io_InputStream_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = env.alloc(c"app/kabewe/engine/StagedImage")?;
                            s[1] = s[0].clone();
                            s[2] = local[0].clone();
                            env.call(Special, c"app/kabewe/engine/StagedImage", c"<init>", c"(Ljava/io/File;)V", Void, s[1].p(), &[s[2].0])?;
                            local[2] = s[0].clone();
                            block = 6;
                        }
                        6 => {
                            s[0] = local[2].clone();
                            s[1] = local[1].clone();
                            s[2] = env.call(
                                Static,
                                c"app/kabewe/engine/StagedImage",
                                c"bind1",
                                c"()Ljava/util/function/BooleanSupplier;",
                                Object,
                                0,
                                &[],
                            )?;
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/StagedImage",
                                c"copy",
                                c"(Ljava/io/InputStream;Ljava/util/function/BooleanSupplier;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = local[2].clone();
                            block = 12;
                        }
                        12 => {
                            return Ok(s[0].clone());
                        }
                        14 => {
                            local[3] = s[0].clone();
                            s[0] = local[2].clone();
                            env.call(Virtual, c"app/kabewe/engine/StagedImage", c"close", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[3].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        _ => unreachable!(),
                    }
                }
            })();
            let ex = match run {
                Ok(v) => return Ok(v),
                Err(v) => v,
            };
            if (6..12).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 14;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// StagedImage.copy(Ljava/io/InputStream;Ljava/util/function/BooleanSupplier;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_StagedImage_copy__Ljava_io_InputStream_2Ljava_util_function_BooleanSupplier_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 11] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = local[1].clone();
                            if s[0].p() != 0 {
                                block = 8;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("empty")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        8 => {
                            s[0] = env.text16("SHA-256")?;
                            s[0] = env.call(
                                Static,
                                c"java/security/MessageDigest",
                                c"getInstance",
                                c"(Ljava/lang/String;)Ljava/security/MessageDigest;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            local[3] = s[0].clone();
                            s[0] = env.call(Static, c"java/lang/System", c"nanoTime", c"()J", Long, 0, &[])?;
                            local[4] = s[0].clone();
                            s[0] = bits(16777216);
                            local[6] = s[0].clone();
                            s[0] = bits(32768);
                            s[0] = env.array(Byte, s[0].i(), None)?;
                            local[7] = s[0].clone();
                            s[0] = env.alloc(c"java/security/DigestOutputStream")?;
                            s[1] = s[0].clone();
                            s[2] = env.alloc(c"java/io/FileOutputStream")?;
                            s[3] = s[2].clone();
                            s[4] = local[0].clone();
                            s[4] = env.field(false, c"app/kabewe/engine/StagedImage", c"file", c"Ljava/io/File;", Object, s[4].p(), None)?;
                            env.call(Special, c"java/io/FileOutputStream", c"<init>", c"(Ljava/io/File;)V", Void, s[3].p(), &[s[4].0])?;
                            s[3] = local[3].clone();
                            env.call(
                                Special,
                                c"java/security/DigestOutputStream",
                                c"<init>",
                                c"(Ljava/io/OutputStream;Ljava/security/MessageDigest;)V",
                                Void,
                                s[1].p(),
                                &[s[2].0, s[3].0],
                            )?;
                            local[8] = s[0].clone();
                            block = 29;
                        }
                        29 => {
                            s[0] = local[2].clone();
                            s[0] = env.call(Virtual, c"java/util/function/BooleanSupplier", c"getAsBoolean", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 37;
                                continue;
                            }
                            s[0] = env.alloc(c"java/util/concurrent/CancellationException")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"java/util/concurrent/CancellationException", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        37 => {
                            s[0] = local[1].clone();
                            s[1] = local[7].clone();
                            s[0] = env.call(Virtual, c"java/io/InputStream", c"read", c"([B)I", Int, s[0].p(), &[s[1].0])?;
                            local[9] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = local[9].clone();
                            s[2] = env.call(Static, c"java/lang/System", c"nanoTime", c"()J", Long, 0, &[])?;
                            s[3] = local[4].clone();
                            s[2] = bits(s[2].l().wrapping_sub(s[3].l()) as u64);
                            s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"chunk", c"(IIJ)I", Int, 0, &[s[0].0, s[1].0, s[2].0])?;
                            local[6] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = int(-1);
                            if s[0].i() != s[1].i() {
                                block = 57;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("deadline")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        57 => {
                            s[0] = local[6].clone();
                            s[1] = int(-2);
                            if s[0].i() != s[1].i() {
                                block = 66;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("limit")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        66 => {
                            s[0] = local[6].clone();
                            s[1] = int(-3);
                            if s[0].i() != s[1].i() {
                                block = 75;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/EOFException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("empty")?;
                            env.call(Special, c"java/io/EOFException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        75 => {
                            s[0] = local[9].clone();
                            if s[0].i() >= 0 {
                                block = 79;
                                continue;
                            }
                            block = 86;
                            continue;
                        }
                        79 => {
                            s[0] = local[8].clone();
                            s[1] = local[7].clone();
                            s[2] = int(0);
                            s[3] = local[9].clone();
                            env.call(Virtual, c"java/io/OutputStream", c"write", c"([BII)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                            block = 29;
                            continue;
                        }
                        86 => {
                            s[0] = local[8].clone();
                            env.call(Virtual, c"java/io/OutputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 105;
                            continue;
                        }
                        90 => {
                            local[9] = s[0].clone();
                            block = 92;
                        }
                        92 => {
                            s[0] = local[8].clone();
                            env.call(Virtual, c"java/io/OutputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 95;
                        }
                        95 => {
                            block = 102;
                            continue;
                        }
                        97 => {
                            local[10] = s[0].clone();
                            s[0] = local[9].clone();
                            s[1] = local[10].clone();
                            env.call(
                                Virtual,
                                c"java/lang/Throwable",
                                c"addSuppressed",
                                c"(Ljava/lang/Throwable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 102;
                        }
                        102 => {
                            s[0] = local[9].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        105 => {
                            s[0] = local[0].clone();
                            s[1] = local[3].clone();
                            s[1] = env.call(Virtual, c"java/security/MessageDigest", c"digest", c"()[B", Object, s[1].p(), &[])?;
                            env.field(false, c"app/kabewe/engine/StagedImage", c"hash", c"[B", Object, s[0].p(), Some(s[1].0))?;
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
            if (29..86).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 90;
                continue;
            }
            if (92..95).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 97;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// StagedImage.close()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_StagedImage_close__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/StagedImage", c"file", c"Ljava/io/File;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/io/File", c"delete", c"()Z", Bool, s[0].p(), &[])?;
                    s[0] = bits(0);
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// StagedImage.lambda$local$1()Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_StagedImage_lambda_00024local_000241__(env: Env, this: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(0);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// StagedImage.lambda$download$0(Ljava/io/File;Ljava/util/concurrent/Callable;Ljava/util/function/BooleanSupplier;)Lapp/kabewe/engine/StagedImage;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_StagedImage_lambda_00024download_000240__Ljava_io_File_2Ljava_util_concurrent_Callable_2Ljava_util_function_BooleanSupplier_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 9] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = env.alloc(c"app/kabewe/engine/StagedImage")?;
                            s[1] = s[0].clone();
                            s[2] = local[0].clone();
                            env.call(Special, c"app/kabewe/engine/StagedImage", c"<init>", c"(Ljava/io/File;)V", Void, s[1].p(), &[s[2].0])?;
                            local[3] = s[0].clone();
                            s[0] = int(0);
                            local[4] = s[0].clone();
                            block = 8;
                        }
                        8 => {
                            s[0] = local[1].clone();
                            s[0] =
                                env.call(Virtual, c"java/util/concurrent/Callable", c"call", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                            env.cast(s[0].p(), c"java/io/InputStream")?;
                            local[5] = s[0].clone();
                            block = 13;
                        }
                        13 => {
                            s[0] = local[3].clone();
                            s[1] = local[5].clone();
                            s[2] = local[2].clone();
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/StagedImage",
                                c"copy",
                                c"(Ljava/io/InputStream;Ljava/util/function/BooleanSupplier;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            block = 18;
                        }
                        18 => {
                            s[0] = local[5].clone();
                            if s[0].p() == 0 {
                                block = 41;
                                continue;
                            }
                            s[0] = local[5].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 41;
                            continue;
                        }
                        24 => {
                            local[6] = s[0].clone();
                            s[0] = local[5].clone();
                            if s[0].p() == 0 {
                                block = 38;
                                continue;
                            }
                            block = 28;
                        }
                        28 => {
                            s[0] = local[5].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 31;
                        }
                        31 => {
                            block = 38;
                            continue;
                        }
                        33 => {
                            local[7] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = local[7].clone();
                            env.call(
                                Virtual,
                                c"java/lang/Throwable",
                                c"addSuppressed",
                                c"(Ljava/lang/Throwable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 38;
                        }
                        38 => {
                            s[0] = local[6].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        41 => {
                            s[0] = int(1);
                            local[4] = s[0].clone();
                            s[0] = local[3].clone();
                            local[5] = s[0].clone();
                            block = 46;
                        }
                        46 => {
                            s[0] = local[4].clone();
                            if s[0].i() != 0 {
                                block = 51;
                                continue;
                            }
                            s[0] = local[3].clone();
                            env.call(Virtual, c"app/kabewe/engine/StagedImage", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 51;
                        }
                        51 => {
                            s[0] = local[5].clone();
                            return Ok(s[0].clone());
                        }
                        54 => {
                            local[8] = s[0].clone();
                            block = 56;
                        }
                        56 => {
                            s[0] = local[4].clone();
                            if s[0].i() != 0 {
                                block = 61;
                                continue;
                            }
                            s[0] = local[3].clone();
                            env.call(Virtual, c"app/kabewe/engine/StagedImage", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 61;
                        }
                        61 => {
                            s[0] = local[8].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        _ => unreachable!(),
                    }
                }
            })();
            let ex = match run {
                Ok(v) => return Ok(v),
                Err(v) => v,
            };
            if (13..18).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 24;
                continue;
            }
            if (28..31).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 33;
                continue;
            }
            if (8..46).contains(&block) {
                s[0] = ex;
                block = 54;
                continue;
            }
            if (54..56).contains(&block) {
                s[0] = ex;
                block = 54;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
