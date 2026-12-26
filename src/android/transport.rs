use super::jni::{Kind::*, Mode::*, *};
// Transport.usb()Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Transport_usb__(env: Env, this: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] =
                        env.field(true, c"app/kabewe/engine/Transport", c"prefs", c"Landroid/content/SharedPreferences;", Object, 0, None)?;
                    if s[0].p() == 0 {
                        block = 10;
                        continue;
                    }
                    s[0] =
                        env.field(true, c"app/kabewe/engine/Transport", c"prefs", c"Landroid/content/SharedPreferences;", Object, 0, None)?;
                    s[1] = env.text16("usb")?;
                    s[2] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getBoolean",
                        c"(Ljava/lang/String;Z)Z",
                        Bool,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = int(1);
                    block = 12;
                    continue;
                }
                10 => {
                    s[0] = int(0);
                    block = 12;
                }
                12 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Transport.routed(Ljava/lang/String;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Transport_routed__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"matches", c"(Ljava/lang/String;I)Z", Bool, 0, &[s[0].0, s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Transport.fetch(Ljava/lang/String;)Ljava/io/InputStream;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Transport_fetch__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = local[0].clone();
                            s[1] = int(1);
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"matches",
                                c"(Ljava/lang/String;I)Z",
                                Bool,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            if s[0].i() != 0 {
                                block = 10;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("url")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        10 => {
                            s[0] = env.alloc(c"java/net/Socket")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"java/net/Socket", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            local[1] = s[0].clone();
                            block = 15;
                        }
                        15 => {
                            s[0] = local[1].clone();
                            s[1] = env.alloc(c"java/net/InetSocketAddress")?;
                            s[2] = s[1].clone();
                            s[3] = env.text16("127.0.0.1")?;
                            s[4] = bits(39481);
                            env.call(
                                Special,
                                c"java/net/InetSocketAddress",
                                c"<init>",
                                c"(Ljava/lang/String;I)V",
                                Void,
                                s[2].p(),
                                &[s[3].0, s[4].0],
                            )?;
                            s[2] = int(800);
                            env.call(
                                Virtual,
                                c"java/net/Socket",
                                c"connect",
                                c"(Ljava/net/SocketAddress;I)V",
                                Void,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = local[1].clone();
                            s[1] = int(25000);
                            env.call(Virtual, c"java/net/Socket", c"setSoTimeout", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[1].clone();
                            s[0] =
                                env.call(Virtual, c"java/net/Socket", c"getOutputStream", c"()Ljava/io/OutputStream;", Object, s[0].p(), &[])?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = local[0].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16("\n")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[2] = env.text16("US-ASCII")?;
                            s[1] =
                                env.call(Virtual, c"java/lang/String", c"getBytes", c"(Ljava/lang/String;)[B", Object, s[1].p(), &[s[2].0])?;
                            env.call(Virtual, c"java/io/OutputStream", c"write", c"([B)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = env.alloc(c"java/io/DataInputStream")?;
                            s[1] = s[0].clone();
                            s[2] = local[1].clone();
                            s[2] =
                                env.call(Virtual, c"java/net/Socket", c"getInputStream", c"()Ljava/io/InputStream;", Object, s[2].p(), &[])?;
                            env.call(Special, c"java/io/DataInputStream", c"<init>", c"(Ljava/io/InputStream;)V", Void, s[1].p(), &[s[2].0])?;
                            local[2] = s[0].clone();
                            s[0] = local[2].clone();
                            s[0] = env.call(Virtual, c"java/io/DataInputStream", c"readInt", c"()I", Int, s[0].p(), &[])?;
                            local[3] = s[0].clone();
                            s[0] = local[3].clone();
                            if s[0].i() >= 0 {
                                block = 67;
                                continue;
                            }
                            s[0] = local[3].clone();
                            s[1] = int(-599);
                            if s[0].i() < s[1].i() {
                                block = 67;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.alloc(c"java/lang/StringBuilder")?;
                            s[3] = s[2].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                            s[3] = env.text16("HTTP ")?;
                            s[2] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[2].p(),
                                &[s[3].0],
                            )?;
                            s[3] = local[3].clone();
                            s[3] = int(s[3].i().wrapping_neg());
                            s[2] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[2].p(),
                                &[s[3].0],
                            )?;
                            s[2] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        67 => {
                            s[0] = local[3].clone();
                            if s[0].i() <= 0 {
                                block = 73;
                                continue;
                            }
                            s[0] = local[3].clone();
                            s[1] = bits(16777216);
                            if s[0].i() <= s[1].i() {
                                block = 79;
                                continue;
                            }
                            block = 73;
                        }
                        73 => {
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("size")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        79 => {
                            s[0] = local[3].clone();
                            s[0] = env.array(Byte, s[0].i(), None)?;
                            local[4] = s[0].clone();
                            s[0] = local[2].clone();
                            s[1] = local[4].clone();
                            env.call(Virtual, c"java/io/DataInputStream", c"readFully", c"([B)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = env.alloc(c"java/io/ByteArrayInputStream")?;
                            s[1] = s[0].clone();
                            s[2] = local[4].clone();
                            env.call(Special, c"java/io/ByteArrayInputStream", c"<init>", c"([B)V", Void, s[1].p(), &[s[2].0])?;
                            local[5] = s[0].clone();
                            s[0] = local[1].clone();
                            env.call(Virtual, c"java/net/Socket", c"close", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[5].clone();
                            block = 94;
                        }
                        94 => {
                            return Ok(s[0].clone());
                        }
                        96 => {
                            local[2] = s[0].clone();
                            block = 98;
                        }
                        98 => {
                            s[0] = local[1].clone();
                            env.call(Virtual, c"java/net/Socket", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 101;
                        }
                        101 => {
                            block = 108;
                            continue;
                        }
                        103 => {
                            local[3] = s[0].clone();
                            s[0] = local[2].clone();
                            s[1] = local[3].clone();
                            env.call(
                                Virtual,
                                c"java/lang/Throwable",
                                c"addSuppressed",
                                c"(Ljava/lang/Throwable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 108;
                        }
                        108 => {
                            s[0] = local[2].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        111 => {
                            local[1] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"direct",
                                c"(Ljava/lang/String;)Ljava/io/InputStream;",
                                Object,
                                0,
                                &[s[0].0],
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
            if (15..94).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 96;
                continue;
            }
            if (98..101).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 103;
                continue;
            }
            if (10..94).contains(&block) && env.instance(ex.p(), c"java/io/EOFException")? {
                s[0] = ex;
                block = 111;
                continue;
            }
            if (10..94).contains(&block) && env.instance(ex.p(), c"java/net/ConnectException")? {
                s[0] = ex;
                block = 111;
                continue;
            }
            if (96..111).contains(&block) && env.instance(ex.p(), c"java/io/EOFException")? {
                s[0] = ex;
                block = 111;
                continue;
            }
            if (96..111).contains(&block) && env.instance(ex.p(), c"java/net/ConnectException")? {
                s[0] = ex;
                block = 111;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// Transport.error(Ljava/lang/Exception;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Transport_error__Ljava_lang_Exception_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = int(env.instance(s[0].p(), c"java/net/SocketTimeoutException")? as i32);
                    if s[0].i() == 0 {
                        block = 6;
                        continue;
                    }
                    s[0] = env.text16("连接超时，请检查网络或在设置中开启 USB 辅助")?;
                    return Ok(s[0].clone());
                }
                6 => {
                    s[0] = local[0].clone();
                    s[0] = int(env.instance(s[0].p(), c"java/net/UnknownHostException")? as i32);
                    if s[0].i() == 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = env.text16("图源地址解析失败")?;
                    return Ok(s[0].clone());
                }
                12 => {
                    s[0] = local[0].clone();
                    s[0] = int(env.instance(s[0].p(), c"javax/net/ssl/SSLException")? as i32);
                    if s[0].i() == 0 {
                        block = 18;
                        continue;
                    }
                    s[0] = env.text16("安全连接失败，已停止请求")?;
                    return Ok(s[0].clone());
                }
                18 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"java/lang/Exception", c"getMessage", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = int(env.instance(s[0].p(), c"java/io/EOFException")? as i32);
                    if s[0].i() == 0 {
                        block = 27;
                        continue;
                    }
                    s[0] = env.text16("响应为空或传输中断")?;
                    return Ok(s[0].clone());
                }
                27 => {
                    s[0] = env.text16("limit")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 34;
                        continue;
                    }
                    s[0] = env.text16("数据超过读取限制")?;
                    return Ok(s[0].clone());
                }
                34 => {
                    s[0] = env.text16("deadline")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 41;
                        continue;
                    }
                    s[0] = env.text16("传输超过 30 秒")?;
                    return Ok(s[0].clone());
                }
                41 => {
                    s[0] = env.text16("format")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 48;
                        continue;
                    }
                    s[0] = env.text16("图片格式或尺寸不支持")?;
                    return Ok(s[0].clone());
                }
                48 => {
                    s[0] = env.text16("decode")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 55;
                        continue;
                    }
                    s[0] = env.text16("图片解码失败")?;
                    return Ok(s[0].clone());
                }
                55 => {
                    s[0] = env.text16("rename")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 62;
                        continue;
                    }
                    s[0] = env.text16("无法保存图片文件")?;
                    return Ok(s[0].clone());
                }
                62 => {
                    s[0] = env.text16("HTTP 403")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 69;
                        continue;
                    }
                    s[0] = env.text16("站点拒绝访问或要求验证（403）")?;
                    return Ok(s[0].clone());
                }
                69 => {
                    s[0] = env.text16("HTTP 429")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 76;
                        continue;
                    }
                    s[0] = env.text16("图源限流，请稍后重试")?;
                    return Ok(s[0].clone());
                }
                76 => {
                    s[0] = local[1].clone();
                    if s[0].p() == 0 {
                        block = 85;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = env.text16("HTTP [0-9]+")?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"matches", c"(Ljava/lang/String;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 85;
                        continue;
                    }
                    s[0] = local[1].clone();
                    return Ok(s[0].clone());
                }
                85 => {
                    s[0] = local[0].clone();
                    s[0] = int(env.instance(s[0].p(), c"org/json/JSONException")? as i32);
                    if s[0].i() == 0 {
                        block = 91;
                        continue;
                    }
                    s[0] = env.text16("未收到有效的公开数据")?;
                    return Ok(s[0].clone());
                }
                91 => {
                    s[0] = env.text16("full")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 98;
                        continue;
                    }
                    s[0] = env.text16("图库达到上限或存储空间不足")?;
                    block = 100;
                    continue;
                }
                98 => {
                    s[0] = env.text16("读取失败，请检查网络或图片格式")?;
                    block = 100;
                }
                100 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
