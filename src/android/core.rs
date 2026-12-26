use super::jni::{Kind::*, Mode::*, *};
// Core$1.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_000241_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Core$1", c"this$0", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"edit",
                                c"()Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[],
                            )?;
                            local[1] = s[0].clone();
                            s[0] = int(0);
                            local[2] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Core$1", c"this$0", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                            local[3] = s[0].clone();
                            s[0] = local[3].clone();
                            s[1] = int(3);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[4] = s[0].clone();
                            block = 17;
                        }
                        17 => {
                            s[0] = local[4].clone();
                            if s[0].i() < 0 {
                                block = 91;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Core$1", c"this$0", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("autoOrient:")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[4].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"contains",
                                c"(Ljava/lang/String;)Z",
                                Bool,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            if s[0].i() == 0 {
                                block = 34;
                                continue;
                            }
                            block = 83;
                            continue;
                        }
                        34 => {
                            s[0] = env.alloc(c"android/graphics/BitmapFactory$Options")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"android/graphics/BitmapFactory$Options", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            local[5] = s[0].clone();
                            s[0] = local[5].clone();
                            s[1] = int(1);
                            env.field(
                                false,
                                c"android/graphics/BitmapFactory$Options",
                                c"inJustDecodeBounds",
                                c"Z",
                                Bool,
                                s[0].p(),
                                Some(s[1].0),
                            )?;
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Core$1", c"this$0", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[1] = local[4].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[0].p(), &[s[1].0])?;
                            s[0] = env.call(Virtual, c"java/io/File", c"getPath", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[1] = local[5].clone();
                            s[0] = env.call(
                                Static,
                                c"android/graphics/BitmapFactory",
                                c"decodeFile",
                                c"(Ljava/lang/String;Landroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;",
                                Object,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            s[0] = bits(0);
                            s[0] = local[5].clone();
                            s[0] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outWidth", c"I", Int, s[0].p(), None)?;
                            s[1] = local[5].clone();
                            s[1] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outHeight", c"I", Int, s[1].p(), None)?;
                            s[0] = env.call(Static, c"app/kabewe/engine/Core", c"classify", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                            local[6] = s[0].clone();
                            s[0] = local[1].clone();
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("autoOrient:")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[4].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[2] = local[6].clone();
                            s[3] = int(1);
                            if s[2].i() != s[3].i() {
                                block = 70;
                                continue;
                            }
                            s[2] = env.text16("p")?;
                            block = 78;
                            continue;
                        }
                        70 => {
                            s[2] = local[6].clone();
                            s[3] = int(2);
                            if s[2].i() != s[3].i() {
                                block = 76;
                                continue;
                            }
                            s[2] = env.text16("l")?;
                            block = 78;
                            continue;
                        }
                        76 => {
                            s[2] = env.text16("b")?;
                            block = 78;
                        }
                        78 => {
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = bits(0);
                            s[0] = int(1);
                            local[2] = s[0].clone();
                            block = 83;
                        }
                        83 => {
                            s[0] = local[3].clone();
                            s[1] = local[4].clone();
                            s[2] = int(1);
                            s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[4] = s[0].clone();
                            block = 17;
                            continue;
                        }
                        91 => {
                            s[0] = local[2].clone();
                            if s[0].i() == 0 {
                                block = 96;
                                continue;
                            }
                            s[0] = local[1].clone();
                            env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                            block = 96;
                        }
                        96 => {
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Core$1", c"this$0", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                            block = 100;
                        }
                        100 => {
                            s[0] = env.field(
                                true,
                                c"app/kabewe/engine/Core",
                                c"ORIENT_SCANNING",
                                c"Ljava/util/concurrent/atomic/AtomicBoolean;",
                                Object,
                                0,
                                None,
                            )?;
                            s[1] = int(0);
                            env.call(Virtual, c"java/util/concurrent/atomic/AtomicBoolean", c"set", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                            block = 113;
                            continue;
                        }
                        105 => {
                            local[7] = s[0].clone();
                            block = 107;
                        }
                        107 => {
                            s[0] = env.field(
                                true,
                                c"app/kabewe/engine/Core",
                                c"ORIENT_SCANNING",
                                c"Ljava/util/concurrent/atomic/AtomicBoolean;",
                                Object,
                                0,
                                None,
                            )?;
                            s[1] = int(0);
                            env.call(Virtual, c"java/util/concurrent/atomic/AtomicBoolean", c"set", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[7].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        113 => {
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
            if (1..100).contains(&block) {
                s[0] = ex;
                block = 105;
                continue;
            }
            if (105..107).contains(&block) {
                s[0] = ex;
                block = 105;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Core$BitmapCache.sizeOf(Ljava/lang/String;Landroid/graphics/Bitmap;)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_00024BitmapCache_sizeOf__Ljava_lang_String_2Landroid_graphics_Bitmap_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getAllocationByteCount", c"()I", Int, s[0].p(), &[])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core$BitmapCache.sizeOf(Ljava/lang/Object;Ljava/lang/Object;)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_00024BitmapCache_sizeOf__Ljava_lang_Object_2Ljava_lang_Object_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.cast(s[1].p(), c"java/lang/String")?;
                    s[2] = local[2].clone();
                    env.cast(s[2].p(), c"android/graphics/Bitmap")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Core$BitmapCache",
                        c"sizeOf",
                        c"(Ljava/lang/String;Landroid/graphics/Bitmap;)I",
                        Int,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core.rustInit(Landroid/content/Context;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_rustInit__Landroid_content_Context_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[1] = int(2051);
                    s[1] = env.array(Int, s[1].i(), None)?;
                    env.field(false, c"app/kabewe/engine/Core", c"orientCache", c"[I", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.text16("deck")?;
                    s[3] = int(0);
                    s[1] = env.call(
                        Virtual,
                        c"android/content/Context",
                        c"getSharedPreferences",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"android/content/Context", c"getFilesDir", c"()Ljava/io/File;", Object, s[1].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Core", c"dir", c"Ljava/io/File;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    env.field(true, c"app/kabewe/engine/Transport", c"prefs", c"Landroid/content/SharedPreferences;", Object, 0, Some(s[0].0))?;
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = env.text16("memory")?;
                    s[3] = int(14);
                    s[1] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getInt",
                        c"(Ljava/lang/String;I)I",
                        Int,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    s[2] = bits(1048576);
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    env.call(Virtual, c"android/util/LruCache", c"resize", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"orientCache", c"[I", Object, s[0].p(), None)?;
                    s[1] = int(-1);
                    env.call(Static, c"java/util/Arrays", c"fill", c"([II)V", Void, 0, &[s[0].0, s[1].0])?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Core", c"ensureOrientations", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Core.encode(Ljava/util/BitSet;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_encode__Ljava_util_BitSet_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"toByteArray", c"()[B", Object, s[0].p(), &[])?;
                    s[1] = int(2);
                    s[0] =
                        env.call(Static, c"android/util/Base64", c"encodeToString", c"([BI)Ljava/lang/String;", Object, 0, &[s[0].0, s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.bits(Ljava/lang/String;)Ljava/util/BitSet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_bits__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = local[1].clone();
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16("V2")?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    s[2] = bits(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    if s[0].p() != 0 {
                        block = 36;
                        continue;
                    }
                    s[0] = int(1);
                    s[0] = env.array(Long, s[0].i(), None)?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = local[1].clone();
                    s[5] = local[1].clone();
                    s[6] = env.text16("all")?;
                    s[5] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[5].p(), &[s[6].0])?;
                    if s[5].i() == 0 {
                        block = 29;
                        continue;
                    }
                    s[5] = bits(7);
                    block = 31;
                    continue;
                }
                29 => {
                    s[5] = int(0);
                    block = 31;
                }
                31 => {
                    s[3] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getLong",
                        c"(Ljava/lang/String;J)J",
                        Long,
                        s[3].p(),
                        &[s[4].0, s[5].0],
                    )?;
                    env.at(Long, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[0] = env.call(Static, c"java/util/BitSet", c"valueOf", c"([J)Ljava/util/BitSet;", Object, 0, &[s[0].0])?;
                    return Ok(s[0].clone());
                }
                36 => {
                    s[0] = local[2].clone();
                    s[1] = int(2);
                    s[0] = env.call(Static, c"android/util/Base64", c"decode", c"(Ljava/lang/String;I)[B", Object, 0, &[s[0].0, s[1].0])?;
                    s[0] = env.call(Static, c"java/util/BitSet", c"valueOf", c"([B)Ljava/util/BitSet;", Object, 0, &[s[0].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.all()Ljava/util/BitSet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_all__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("all")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Core",
                        c"bits",
                        c"(Ljava/lang/String;)Ljava/util/BitSet;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.stars()Ljava/util/BitSet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_stars__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("stars")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Core",
                        c"bits",
                        c"(Ljava/lang/String;)Ljava/util/BitSet;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.mode()I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_mode__(env: Env, this: usize) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("mode")?;
                    s[2] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getInt",
                        c"(Ljava/lang/String;I)I",
                        Int,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core.custom()Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_custom__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    s[1] = bits(0);
                    s[2] = bits(0);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = env.text16("list")?;
                    s[5] = env.text16("")?;
                    s[3] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[3].p(),
                        &[s[4].0, s[5].0],
                    )?;
                    s[4] = int(0);
                    s[5] = int(1);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"queue",
                        c"(Ljava/util/BitSet;Ljava/util/BitSet;Ljava/util/BitSet;Ljava/lang/String;ZZ)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.invalidate()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_invalidate__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = bits(0);
                    env.field(false, c"app/kabewe/engine/Core", c"cached", c"Ljava/util/ArrayList;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = bits(0);
                    env.field(false, c"app/kabewe/engine/Core", c"cachedPortrait", c"Ljava/util/ArrayList;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = bits(0);
                    env.field(false, c"app/kabewe/engine/Core", c"cachedLandscape", c"Ljava/util/ArrayList;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"orientCache", c"[I", Object, s[0].p(), None)?;
                    s[1] = int(-1);
                    env.call(Static, c"java/util/Arrays", c"fill", c"([II)V", Void, 0, &[s[0].0, s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Core.order()Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_order__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"cached", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    if s[0].p() != 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"computeOrder", c"()Ljava/util/ArrayList;", Object, s[1].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Core", c"cached", c"Ljava/util/ArrayList;", Object, s[0].p(), Some(s[1].0))?;
                    block = 8;
                }
                8 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"cached", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.computeOrder()Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_computeOrder__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("scope")?;
                    s[2] = env.text16("")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"stars", c"()Ljava/util/BitSet;", Object, s[1].p(), &[])?;
                    s[2] = local[1].clone();
                    s[2] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[2].p(), &[])?;
                    if s[2].i() == 0 {
                        block = 16;
                        continue;
                    }
                    s[2] = bits(0);
                    block = 21;
                    continue;
                }
                16 => {
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[3] = local[1].clone();
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"members",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;",
                        Object,
                        0,
                        &[s[2].0, s[3].0],
                    )?;
                    block = 21;
                }
                21 => {
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = env.text16("custom")?;
                    s[5] = int(0);
                    s[3] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getBoolean",
                        c"(Ljava/lang/String;Z)Z",
                        Bool,
                        s[3].p(),
                        &[s[4].0, s[5].0],
                    )?;
                    if s[3].i() == 0 {
                        block = 34;
                        continue;
                    }
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = env.text16("list")?;
                    s[5] = env.text16("")?;
                    s[3] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[3].p(),
                        &[s[4].0, s[5].0],
                    )?;
                    block = 36;
                    continue;
                }
                34 => {
                    s[3] = bits(0);
                    block = 36;
                }
                36 => {
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[4].p(), None)?;
                    s[5] = env.text16("only")?;
                    s[6] = int(0);
                    s[4] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getBoolean",
                        c"(Ljava/lang/String;Z)Z",
                        Bool,
                        s[4].p(),
                        &[s[5].0, s[6].0],
                    )?;
                    s[5] = int(0);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"queue",
                        c"(Ljava/util/BitSet;Ljava/util/BitSet;Ljava/util/BitSet;Ljava/lang/String;ZZ)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.orientation(I)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_orientation__I(env: Env, this: usize, a0: i32) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[1] = int(3);
                    if s[0].i() < s[1].i() {
                        block = 7;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = int(2051);
                    if s[0].i() < s[1].i() {
                        block = 10;
                        continue;
                    }
                    block = 7;
                }
                7 => {
                    s[0] = int(0);
                    return Ok(s[0].clone());
                }
                10 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"orientCache", c"[I", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    s[1] = int(-1);
                    if s[0].i() == s[1].i() {
                        block = 22;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"orientCache", c"[I", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    return Ok(s[0].clone());
                }
                22 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("orient:")?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = local[1].clone();
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    s[2] = env.text16("")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = env.text16("p")?;
                    s[1] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 43;
                        continue;
                    }
                    s[0] = int(1);
                    local[2] = s[0].clone();
                    block = 90;
                    continue;
                }
                43 => {
                    s[0] = env.text16("l")?;
                    s[1] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 51;
                        continue;
                    }
                    s[0] = int(2);
                    local[2] = s[0].clone();
                    block = 90;
                    continue;
                }
                51 => {
                    s[0] = env.text16("b")?;
                    s[1] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 59;
                        continue;
                    }
                    s[0] = int(0);
                    local[2] = s[0].clone();
                    block = 90;
                    continue;
                }
                59 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("autoOrient:")?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = local[1].clone();
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    s[2] = env.text16("")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[4] = s[0].clone();
                    s[0] = env.text16("p")?;
                    s[1] = local[4].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 79;
                        continue;
                    }
                    s[0] = int(1);
                    block = 88;
                    continue;
                }
                79 => {
                    s[0] = env.text16("l")?;
                    s[1] = local[4].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 86;
                        continue;
                    }
                    s[0] = int(2);
                    block = 88;
                    continue;
                }
                86 => {
                    s[0] = int(0);
                    block = 88;
                }
                88 => {
                    local[2] = s[0].clone();
                    block = 90;
                }
                90 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"orientCache", c"[I", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core.suits(IZ)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_suits__IZ(env: Env, this: usize, a0: i32, a1: u8) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"orientation", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 17;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = int(2);
                    if s[0].i() != s[1].i() {
                        block = 12;
                        continue;
                    }
                    s[0] = int(1);
                    block = 14;
                    continue;
                }
                12 => {
                    s[0] = int(0);
                    block = 14;
                }
                14 => {
                    s[1] = local[2].clone();
                    if s[0].i() != s[1].i() {
                        block = 20;
                        continue;
                    }
                    block = 17;
                }
                17 => {
                    s[0] = int(1);
                    block = 22;
                    continue;
                }
                20 => {
                    s[0] = int(0);
                    block = 22;
                }
                22 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Core.classify(II)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_classify__II(env: Env, this: usize, a0: i32, a1: i32) -> i32 {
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
                    s[1] = local[1].clone();
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"classify", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core.ensureOrientations()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_ensureOrientations__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = env.field(
                                true,
                                c"app/kabewe/engine/Core",
                                c"ORIENT_SCANNING",
                                c"Ljava/util/concurrent/atomic/AtomicBoolean;",
                                Object,
                                0,
                                None,
                            )?;
                            s[1] = int(0);
                            s[2] = int(1);
                            s[0] = env.call(
                                Virtual,
                                c"java/util/concurrent/atomic/AtomicBoolean",
                                c"compareAndSet",
                                c"(ZZ)Z",
                                Bool,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            if s[0].i() != 0 {
                                block = 7;
                                continue;
                            }
                            return Ok(bits(0));
                        }
                        7 => {
                            s[0] = local[0].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                            local[1] = s[0].clone();
                            s[0] = int(0);
                            local[2] = s[0].clone();
                            s[0] = local[1].clone();
                            s[1] = int(3);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[3] = s[0].clone();
                            block = 17;
                        }
                        17 => {
                            s[0] = local[3].clone();
                            if s[0].i() < 0 {
                                block = 43;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("autoOrient:")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[3].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"contains",
                                c"(Ljava/lang/String;)Z",
                                Bool,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            if s[0].i() != 0 {
                                block = 35;
                                continue;
                            }
                            s[0] = int(1);
                            local[2] = s[0].clone();
                            block = 43;
                            continue;
                        }
                        35 => {
                            s[0] = local[1].clone();
                            s[1] = local[3].clone();
                            s[2] = int(1);
                            s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[3] = s[0].clone();
                            block = 17;
                            continue;
                        }
                        43 => {
                            s[0] = local[2].clone();
                            if s[0].i() != 0 {
                                block = 51;
                                continue;
                            }
                            s[0] = env.field(
                                true,
                                c"app/kabewe/engine/Core",
                                c"ORIENT_SCANNING",
                                c"Ljava/util/concurrent/atomic/AtomicBoolean;",
                                Object,
                                0,
                                None,
                            )?;
                            s[1] = int(0);
                            env.call(Virtual, c"java/util/concurrent/atomic/AtomicBoolean", c"set", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                            block = 49;
                        }
                        49 => {
                            return Ok(bits(0));
                        }
                        51 => {
                            s[0] = env.field(
                                true,
                                c"app/kabewe/engine/Core",
                                c"META",
                                c"Ljava/util/concurrent/ExecutorService;",
                                Object,
                                0,
                                None,
                            )?;
                            s[1] = env.alloc(c"app/kabewe/engine/Core$1")?;
                            s[2] = s[1].clone();
                            s[3] = local[0].clone();
                            env.call(
                                Special,
                                c"app/kabewe/engine/Core$1",
                                c"<init>",
                                c"(Lapp/kabewe/engine/Core;)V",
                                Void,
                                s[2].p(),
                                &[s[3].0],
                            )?;
                            env.call(
                                Virtual,
                                c"java/util/concurrent/ExecutorService",
                                c"execute",
                                c"(Ljava/lang/Runnable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 58;
                        }
                        58 => {
                            block = 65;
                            continue;
                        }
                        60 => {
                            local[1] = s[0].clone();
                            s[0] = env.field(
                                true,
                                c"app/kabewe/engine/Core",
                                c"ORIENT_SCANNING",
                                c"Ljava/util/concurrent/atomic/AtomicBoolean;",
                                Object,
                                0,
                                None,
                            )?;
                            s[1] = int(0);
                            env.call(Virtual, c"java/util/concurrent/atomic/AtomicBoolean", c"set", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                            block = 65;
                        }
                        65 => {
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
            if (7..49).contains(&block) && env.instance(ex.p(), c"java/lang/RuntimeException")? {
                s[0] = ex;
                block = 60;
                continue;
            }
            if (51..58).contains(&block) && env.instance(ex.p(), c"java/lang/RuntimeException")? {
                s[0] = ex;
                block = 60;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Core.order(Z)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_order__Z(env: Env, this: usize, a0: u8) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 9;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"cachedLandscape", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    if s[0].p() == 0 {
                        block = 9;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"cachedLandscape", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    return Ok(s[0].clone());
                }
                9 => {
                    s[0] = local[1].clone();
                    if s[0].i() != 0 {
                        block = 18;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"cachedPortrait", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    if s[0].p() == 0 {
                        block = 18;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"cachedPortrait", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    return Ok(s[0].clone());
                }
                18 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"order", c"()Ljava/util/ArrayList;", Object, s[0].p(), &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("orientFilter")?;
                    s[2] = int(1);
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
                        block = 39;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Core",
                        c"bind0",
                        c"(Lapp/kabewe/engine/Core;)Ljava/util/function/IntUnaryOperator;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    s[2] = local[1].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = env.text16("anchor")?;
                    s[5] = int(0);
                    s[3] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getInt",
                        c"(Ljava/lang/String;I)I",
                        Int,
                        s[3].p(),
                        &[s[4].0, s[5].0],
                    )?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"oriented",
                        c"(Ljava/util/ArrayList;Ljava/util/function/IntUnaryOperator;ZI)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    block = 41;
                    continue;
                }
                39 => {
                    s[0] = local[2].clone();
                    block = 41;
                }
                41 => {
                    local[3] = s[0].clone();
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 49;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/Core", c"cachedLandscape", c"Ljava/util/ArrayList;", Object, s[0].p(), Some(s[1].0))?;
                    block = 53;
                    continue;
                }
                49 => {
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/Core", c"cachedPortrait", c"Ljava/util/ArrayList;", Object, s[0].p(), Some(s[1].0))?;
                    block = 53;
                }
                53 => {
                    s[0] = local[3].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.schedule(ZJ)J
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_schedule__ZJ(env: Env, this: usize, a0: u8, a1: i64) -> i64 {
    let result = env.finish((|| -> R {
        let mut local: [V; 13] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 16] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"order", c"(Z)Ljava/util/ArrayList;", Object, s[0].p(), &[s[1].0])?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = int(0);
                    return Ok(s[0].clone());
                }
                10 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[0].p(), &[])?;
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("start")?;
                    s[2] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getLong",
                        c"(Ljava/lang/String;J)J",
                        Long,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[6] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = int(6);
                    if s[0].i() != s[1].i() {
                        block = 30;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = env.call(Static, c"java/util/TimeZone", c"getDefault", c"()Ljava/util/TimeZone;", Object, 0, &[])?;
                    s[2] = local[2].clone();
                    s[1] = env.call(Virtual, c"java/util/TimeZone", c"getOffset", c"(J)I", Int, s[1].p(), &[s[2].0])?;
                    s[1] = bits(s[1].i() as u64);
                    s[0] = bits(s[0].l().wrapping_add(s[1].l()) as u64);
                    block = 32;
                    continue;
                }
                30 => {
                    s[0] = local[2].clone();
                    block = 32;
                }
                32 => {
                    local[8] = s[0].clone();
                    s[0] = int(0);
                    s[1] = local[4].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[3] = env.text16("anchor")?;
                    s[4] = int(0);
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getInt",
                        c"(Ljava/lang/String;I)I",
                        Int,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    s[2] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"indexOf", c"(Ljava/lang/Object;)I", Int, s[1].p(), &[s[2].0])?;
                    s[0] = env.call(Static, c"java/lang/Math", c"max", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                    local[10] = s[0].clone();
                    s[0] = local[4].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[0].p(), &[])?;
                    s[1] = local[10].clone();
                    s[2] = local[2].clone();
                    s[3] = local[6].clone();
                    s[2] = bits(s[2].l().wrapping_sub(s[3].l()) as u64);
                    s[3] = local[8].clone();
                    s[4] = local[5].clone();
                    s[5] = local[0].clone();
                    s[5] = env.call(Virtual, c"app/kabewe/engine/Core", c"customMs", c"()J", Long, s[5].p(), &[])?;
                    s[6] = local[0].clone();
                    s[6] = env.call(Virtual, c"app/kabewe/engine/Core", c"sequence", c"()I", Int, s[6].p(), &[])?;
                    s[7] = local[0].clone();
                    s[7] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[7].p(), None)?;
                    s[8] = env.text16("seed")?;
                    s[9] = local[6].clone();
                    s[7] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getLong",
                        c"(Ljava/lang/String;J)J",
                        Long,
                        s[7].p(),
                        &[s[8].0, s[9].0],
                    )?;
                    s[8] = local[0].clone();
                    s[8] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[8].p(), None)?;
                    s[9] = env.text16("pos")?;
                    s[10] = int(0);
                    s[8] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getLong",
                        c"(Ljava/lang/String;J)J",
                        Long,
                        s[8].p(),
                        &[s[9].0, s[10].0],
                    )?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"schedule",
                        c"(IIJJIJIJJ)J",
                        Long,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0],
                    )?;
                    local[11] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[11].clone();
                    s[2] = int(32);
                    s[1] = bits((s[1].0 as u64).wrapping_shr(s[2].i() as u32) as u64);
                    s[1] = int(s[1].l() as i32);
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"get", c"(I)Ljava/lang/Object;", Object, s[0].p(), &[s[1].0])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    s[0] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[0].p(), &[])?;
                    s[0] = bits(s[0].i() as u64);
                    s[1] = int(32);
                    s[0] = bits(s[0].l().wrapping_shl(s[1].i() as u32) as u64);
                    s[1] = local[11].clone();
                    s[2] = bits(4294967295);
                    s[1] = bits((s[1].l() & s[2].l()) as u64);
                    s[0] = bits((s[0].l() | s[1].l()) as u64);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i64
}
// Core.customMs()J
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_customMs__(env: Env, this: usize) -> i64 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("customMs")?;
                    s[2] = bits(300000);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getLong",
                        c"(Ljava/lang/String;J)J",
                        Long,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i64
}
// Core.sequence()I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_sequence__(env: Env, this: usize) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("random")?;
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
                        block = 9;
                        continue;
                    }
                    s[0] = int(2);
                    return Ok(s[0].clone());
                }
                9 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("mix")?;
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
                        block = 18;
                        continue;
                    }
                    s[0] = int(1);
                    block = 20;
                    continue;
                }
                18 => {
                    s[0] = int(0);
                    block = 20;
                }
                20 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core.duration()Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_duration__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"customMs", c"()J", Long, s[0].p(), &[])?;
                    s[1] = bits(1000);
                    if s[1].l() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[0] = bits(s[0].l().wrapping_div(s[1].l()) as u64);
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = bits(3600);
                    if s[1].l() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[0] = bits(s[0].l().wrapping_rem(s[1].l()) as u64);
                    s[1] = int(0);
                    s[0] = int(if s[0].l() == s[1].l() {
                        0
                    } else if s[0].l() > s[1].l() {
                        1
                    } else {
                        -1
                    });
                    if s[0].i() != 0 {
                        block = 23;
                        continue;
                    }
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[3].clone();
                    s[2] = bits(3600);
                    if s[2].l() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[1] = bits(s[1].l().wrapping_div(s[2].l()) as u64);
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(J)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    local[1] = s[0].clone();
                    s[0] = env.text16(" 小时")?;
                    local[2] = s[0].clone();
                    block = 50;
                    continue;
                }
                23 => {
                    s[0] = local[3].clone();
                    s[1] = bits(60);
                    if s[1].l() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[0] = bits(s[0].l().wrapping_rem(s[1].l()) as u64);
                    s[1] = int(0);
                    s[0] = int(if s[0].l() == s[1].l() {
                        0
                    } else if s[0].l() > s[1].l() {
                        1
                    } else {
                        -1
                    });
                    if s[0].i() != 0 {
                        block = 41;
                        continue;
                    }
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[3].clone();
                    s[2] = bits(60);
                    if s[2].l() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[1] = bits(s[1].l().wrapping_div(s[2].l()) as u64);
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(J)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    local[1] = s[0].clone();
                    s[0] = env.text16(" 分钟")?;
                    local[2] = s[0].clone();
                    block = 50;
                    continue;
                }
                41 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[3].clone();
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(J)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    local[1] = s[0].clone();
                    s[0] = env.text16(" 秒")?;
                    local[2] = s[0].clone();
                    block = 50;
                }
                50 => {
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.current()I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_current__(env: Env, this: usize) -> i32 {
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
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[0].p(), &[s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core.current(Z)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_current__Z(env: Env, this: usize, a0: u8) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.call(Static, c"java/lang/System", c"currentTimeMillis", c"()J", Long, 0, &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"schedule", c"(ZJ)J", Long, s[0].p(), &[s[1].0, s[2].0])?;
                    s[1] = int(32);
                    s[0] = bits((s[0].0 as u64).wrapping_shr(s[1].i() as u32) as u64);
                    s[0] = int(s[0].l() as i32);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core.step(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_step__I(env: Env, this: usize, a0: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = int(0);
                    env.call(Virtual, c"app/kabewe/engine/Core", c"step", c"(IZ)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Core.step(IZ)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_step__IZ(env: Env, this: usize, a0: i32, a1: u8) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 9] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"order", c"(Z)Ljava/util/ArrayList;", Object, s[0].p(), &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(1);
                    if s[0].i() <= s[1].i() {
                        block = 11;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(6);
                    if s[0].i() != s[1].i() {
                        block = 13;
                        continue;
                    }
                    block = 11;
                }
                11 => {
                    return Ok(bits(0));
                }
                13 => {
                    s[0] = env.call(Static, c"java/lang/System", c"currentTimeMillis", c"()J", Long, 0, &[])?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("start")?;
                    s[2] = local[3].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getLong",
                        c"(Ljava/lang/String;J)J",
                        Long,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("pos")?;
                    s[2] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getLong",
                        c"(Ljava/lang/String;J)J",
                        Long,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = local[3].clone();
                    s[2] = local[5].clone();
                    s[1] = bits(s[1].l().wrapping_sub(s[2].l()) as u64);
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[2].p(), &[])?;
                    s[3] = local[0].clone();
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Core", c"customMs", c"()J", Long, s[3].p(), &[])?;
                    s[4] = local[1].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"step",
                        c"(JJIJI)J",
                        Long,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[1] = env.text16("seed")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[3] = env.text16("seed")?;
                    s[4] = local[5].clone();
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getLong",
                        c"(Ljava/lang/String;J)J",
                        Long,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putLong",
                        c"(Ljava/lang/String;J)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("pos")?;
                    s[2] = local[7].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putLong",
                        c"(Ljava/lang/String;J)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("start")?;
                    s[2] = local[3].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putLong",
                        c"(Ljava/lang/String;J)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Core.set(ILandroid/content/SharedPreferences$Editor;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_set__ILandroid_content_SharedPreferences_00024Editor_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[2].clone();
                    s[1] = env.text16("seed")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("pos")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("anchor")?;
                    s[2] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("start")?;
                    s[2] = env.call(Static, c"java/lang/System", c"currentTimeMillis", c"()J", Long, 0, &[])?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putLong",
                        c"(Ljava/lang/String;J)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Core.select(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_select__I(env: Env, this: usize, a0: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"order", c"()Ljava/util/ArrayList;", Object, s[0].p(), &[])?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 21;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = env.text16("scope")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("only")?;
                    s[2] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putBoolean",
                        c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("custom")?;
                    s[2] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putBoolean",
                        c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = bits(0);
                    block = 21;
                }
                21 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(6);
                    if s[0].i() != s[1].i() {
                        block = 31;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = env.text16("mode")?;
                    s[2] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = bits(0);
                    block = 31;
                }
                31 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Core",
                        c"set",
                        c"(ILandroid/content/SharedPreferences$Editor;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Core.name(I)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_name__I(env: Env, this: usize, a0: i32) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("name")?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = local[1].clone();
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    s[2] = local[1].clone();
                    s[3] = int(3);
                    if s[2].i() >= s[3].i() {
                        block = 18;
                        continue;
                    }
                    s[2] = env.field(true, c"app/kabewe/engine/Core", c"scenes", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[1].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    block = 20;
                    continue;
                }
                18 => {
                    s[2] = env.text16("本地图片")?;
                    block = 20;
                }
                20 => {
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.file(I)Ljava/io/File;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_file__I(env: Env, this: usize, a0: i32) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/io/File")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"dir", c"Ljava/io/File;", Object, s[2].p(), None)?;
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = env.text16("wall-")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[1].clone();
                    s[3] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[3].p(), &[s[4].0])?;
                    s[3] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[3].p(), &[])?;
                    env.call(Special, c"java/io/File", c"<init>", c"(Ljava/io/File;Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0, s[3].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.read(II)Landroid/graphics/Bitmap;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_read__II(env: Env, this: usize, a0: i32, a1: i32) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("hash")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = local[1].clone();
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = env.text16("")?;
                    s[1] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16(":")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[2].clone();
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                    s[1] = local[3].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/util/LruCache",
                        c"get",
                        c"(Ljava/lang/Object;)Ljava/lang/Object;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    env.cast(s[0].p(), c"android/graphics/Bitmap")?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    if s[0].p() == 0 {
                        block = 32;
                        continue;
                    }
                    s[0] = local[4].clone();
                    return Ok(s[0].clone());
                }
                32 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[0].p(), &[s[1].0])?;
                    local[5] = s[0].clone();
                    s[0] = env.alloc(c"android/graphics/BitmapFactory$Options")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"android/graphics/BitmapFactory$Options", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = int(1);
                    env.field(false, c"android/graphics/BitmapFactory$Options", c"inJustDecodeBounds", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/io/File", c"getPath", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    s[1] = local[6].clone();
                    s[0] = env.call(
                        Static,
                        c"android/graphics/BitmapFactory",
                        c"decodeFile",
                        c"(Ljava/lang/String;Landroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[6].clone();
                    s[1] = local[6].clone();
                    s[1] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outWidth", c"I", Int, s[1].p(), None)?;
                    s[2] = local[6].clone();
                    s[2] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outHeight", c"I", Int, s[2].p(), None)?;
                    s[3] = local[5].clone();
                    s[3] = env.call(Virtual, c"java/io/File", c"length", c"()J", Long, s[3].p(), &[])?;
                    s[4] = local[2].clone();
                    s[1] = env.call(Static, c"app/kabewe/engine/Core", c"sample", c"(IIJI)I", Int, 0, &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    env.field(false, c"android/graphics/BitmapFactory$Options", c"inSampleSize", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[6].clone();
                    s[0] = env.field(false, c"android/graphics/BitmapFactory$Options", c"inSampleSize", c"I", Int, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 64;
                        continue;
                    }
                    s[0] = bits(0);
                    return Ok(s[0].clone());
                }
                64 => {
                    s[0] = local[6].clone();
                    s[1] = int(0);
                    env.field(false, c"android/graphics/BitmapFactory$Options", c"inJustDecodeBounds", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/io/File", c"getPath", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    s[1] = local[6].clone();
                    s[0] = env.call(
                        Static,
                        c"android/graphics/BitmapFactory",
                        c"decodeFile",
                        c"(Ljava/lang/String;Landroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[7] = s[0].clone();
                    s[0] = local[7].clone();
                    if s[0].p() == 0 {
                        block = 85;
                        continue;
                    }
                    s[0] = local[7].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getAllocationByteCount", c"()I", Int, s[0].p(), &[])?;
                    s[1] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                    s[1] = env.call(Virtual, c"android/util/LruCache", c"maxSize", c"()I", Int, s[1].p(), &[])?;
                    if s[0].i() > s[1].i() {
                        block = 85;
                        continue;
                    }
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                    s[1] = local[3].clone();
                    s[2] = local[7].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/util/LruCache",
                        c"put",
                        c"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = bits(0);
                    block = 85;
                }
                85 => {
                    s[0] = local[7].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Core.get(Ljava/lang/String;)Ljava/io/InputStream;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_get__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[0].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"openOnce",
                                c"(Ljava/lang/String;)Ljava/io/InputStream;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            block = 4;
                        }
                        4 => {
                            return Ok(s[0].clone());
                        }
                        6 => {
                            local[1] = s[0].clone();
                            s[0] = local[0].clone();
                            s[1] = int(5);
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"matches",
                                c"(Ljava/lang/String;I)Z",
                                Bool,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            if s[0].i() == 0 {
                                block = 14;
                                continue;
                            }
                            s[0] = env.call(Static, c"app/kabewe/engine/Transport", c"usb", c"()Z", Bool, 0, &[])?;
                            if s[0].i() == 0 {
                                block = 17;
                                continue;
                            }
                            block = 14;
                        }
                        14 => {
                            s[0] = local[1].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        17 => {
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
            if (1..4).contains(&block) && env.instance(ex.p(), c"java/net/SocketException")? {
                s[0] = ex;
                block = 6;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// Core.openOnce(Ljava/lang/String;)Ljava/io/InputStream;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_openOnce__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.call(Static, c"app/kabewe/engine/Transport", c"usb", c"()Z", Bool, 0, &[])?;
                    if s[0].i() == 0 {
                        block = 13;
                        continue;
                    }
                    s[0] = env.alloc(c"java/net/URL")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"java/net/URL", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    s[0] = env.call(Virtual, c"java/net/URL", c"getHost", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Static, c"app/kabewe/engine/Transport", c"routed", c"(Ljava/lang/String;)Z", Bool, 0, &[s[0].0])?;
                    if s[0].i() == 0 {
                        block = 13;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Transport",
                        c"fetch",
                        c"(Ljava/lang/String;)Ljava/io/InputStream;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    return Ok(s[0].clone());
                }
                13 => {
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
    })());
    result as usize
}
// Core.direct(Ljava/lang/String;)Ljava/io/InputStream;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_direct__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = env.alloc(c"java/net/URL")?;
                            s[1] = s[0].clone();
                            s[2] = local[0].clone();
                            env.call(Special, c"java/net/URL", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            s[0] =
                                env.call(Virtual, c"java/net/URL", c"openConnection", c"()Ljava/net/URLConnection;", Object, s[0].p(), &[])?;
                            env.cast(s[0].p(), c"javax/net/ssl/HttpsURLConnection")?;
                            local[1] = s[0].clone();
                            s[0] = local[0].clone();
                            s[1] = int(2);
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"matches",
                                c"(Ljava/lang/String;I)Z",
                                Bool,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            if s[0].i() == 0 {
                                block = 16;
                                continue;
                            }
                            s[0] = local[1].clone();
                            s[1] = env.text16("Referer")?;
                            s[2] = env.text16("https://www.pixiv.net/")?;
                            env.call(
                                Virtual,
                                c"javax/net/ssl/HttpsURLConnection",
                                c"setRequestProperty",
                                c"(Ljava/lang/String;Ljava/lang/String;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            block = 16;
                        }
                        16 => {
                            s[0] = local[1].clone();
                            s[1] = int(0);
                            env.call(
                                Virtual,
                                c"javax/net/ssl/HttpsURLConnection",
                                c"setInstanceFollowRedirects",
                                c"(Z)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[0] = local[1].clone();
                            s[1] = int(12000);
                            env.call(Virtual, c"javax/net/ssl/HttpsURLConnection", c"setConnectTimeout", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[1].clone();
                            s[1] = int(20000);
                            env.call(Virtual, c"javax/net/ssl/HttpsURLConnection", c"setReadTimeout", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[1].clone();
                            s[1] = env.text16("User-Agent")?;
                            s[2] = env.text16("KabeweEngine/3.0 Android")?;
                            env.call(
                                Virtual,
                                c"javax/net/ssl/HttpsURLConnection",
                                c"setRequestProperty",
                                c"(Ljava/lang/String;Ljava/lang/String;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            block = 30;
                        }
                        30 => {
                            s[0] = local[0].clone();
                            s[1] = int(3);
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"matches",
                                c"(Ljava/lang/String;I)Z",
                                Bool,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            if s[0].i() == 0 {
                                block = 61;
                                continue;
                            }
                            s[0] = local[1].clone();
                            s[0] = env.call(Virtual, c"javax/net/ssl/HttpsURLConnection", c"getResponseCode", c"()I", Int, s[0].p(), &[])?;
                            s[1] = int(302);
                            if s[0].i() != s[1].i() {
                                block = 61;
                                continue;
                            }
                            s[0] = local[1].clone();
                            s[1] = env.text16("Location")?;
                            s[0] = env.call(
                                Virtual,
                                c"javax/net/ssl/HttpsURLConnection",
                                c"getHeaderField",
                                c"(Ljava/lang/String;)Ljava/lang/String;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            local[2] = s[0].clone();
                            s[0] = local[1].clone();
                            env.call(Virtual, c"javax/net/ssl/HttpsURLConnection", c"disconnect", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[2].clone();
                            if s[0].p() == 0 {
                                block = 51;
                                continue;
                            }
                            s[0] = local[2].clone();
                            s[1] = int(4);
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
                                block = 56;
                                continue;
                            }
                            block = 51;
                        }
                        51 => {
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"java/io/IOException", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        56 => {
                            s[0] = local[2].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"get",
                                c"(Ljava/lang/String;)Ljava/io/InputStream;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            block = 59;
                        }
                        59 => {
                            return Ok(s[0].clone());
                        }
                        61 => {
                            s[0] = local[1].clone();
                            s[0] = env.call(Virtual, c"javax/net/ssl/HttpsURLConnection", c"getResponseCode", c"()I", Int, s[0].p(), &[])?;
                            s[1] = int(200);
                            if s[0].i() == s[1].i() {
                                block = 79;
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
                            s[3] = local[1].clone();
                            s[3] = env.call(Virtual, c"javax/net/ssl/HttpsURLConnection", c"getResponseCode", c"()I", Int, s[3].p(), &[])?;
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
                        79 => {
                            s[0] = env.alloc(c"app/kabewe/engine/HttpBody")?;
                            s[1] = s[0].clone();
                            s[2] = local[1].clone();
                            env.call(
                                Special,
                                c"app/kabewe/engine/HttpBody",
                                c"<init>",
                                c"(Ljava/net/HttpURLConnection;)V",
                                Void,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            block = 84;
                        }
                        84 => {
                            return Ok(s[0].clone());
                        }
                        86 => {
                            local[2] = s[0].clone();
                            s[0] = local[1].clone();
                            env.call(Virtual, c"javax/net/ssl/HttpsURLConnection", c"disconnect", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[2].clone();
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
            if (30..59).contains(&block) && env.instance(ex.p(), c"java/io/IOException")? {
                s[0] = ex;
                block = 86;
                continue;
            }
            if (61..84).contains(&block) && env.instance(ex.p(), c"java/io/IOException")? {
                s[0] = ex;
                block = 86;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// Core.json(Ljava/lang/String;)Lorg/json/JSONObject;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_json__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = local[0].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"get",
                                c"(Ljava/lang/String;)Ljava/io/InputStream;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            local[1] = s[0].clone();
                            block = 4;
                        }
                        4 => {
                            s[0] = env.alloc(c"java/io/ByteArrayOutputStream")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"java/io/ByteArrayOutputStream", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            local[2] = s[0].clone();
                            s[0] = local[1].clone();
                            s[1] = local[2].clone();
                            s[2] = bits(1048576);
                            env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"transfer",
                                c"(Ljava/io/InputStream;Ljava/io/OutputStream;I)V",
                                Void,
                                0,
                                &[s[0].0, s[1].0, s[2].0],
                            )?;
                            s[0] = env.alloc(c"org/json/JSONObject")?;
                            s[1] = s[0].clone();
                            s[2] = local[2].clone();
                            s[3] = env.text16("UTF-8")?;
                            s[2] = env.call(
                                Virtual,
                                c"java/io/ByteArrayOutputStream",
                                c"toString",
                                c"(Ljava/lang/String;)Ljava/lang/String;",
                                Object,
                                s[2].p(),
                                &[s[3].0],
                            )?;
                            env.call(Special, c"org/json/JSONObject", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            local[3] = s[0].clone();
                            s[0] = local[1].clone();
                            if s[0].p() == 0 {
                                block = 24;
                                continue;
                            }
                            s[0] = local[1].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 24;
                        }
                        24 => {
                            s[0] = local[3].clone();
                            block = 26;
                        }
                        26 => {
                            return Ok(s[0].clone());
                        }
                        28 => {
                            local[2] = s[0].clone();
                            s[0] = local[1].clone();
                            if s[0].p() == 0 {
                                block = 42;
                                continue;
                            }
                            block = 32;
                        }
                        32 => {
                            s[0] = local[1].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 35;
                        }
                        35 => {
                            block = 42;
                            continue;
                        }
                        37 => {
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
                            block = 42;
                        }
                        42 => {
                            s[0] = local[2].clone();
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
            if (4..26).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 28;
                continue;
            }
            if (32..35).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 37;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// Core.transfer(Ljava/io/InputStream;Ljava/io/OutputStream;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_transfer__Ljava_io_InputStream_2Ljava_io_OutputStream_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = bits(32768);
                    s[0] = env.array(Byte, s[0].i(), None)?;
                    local[3] = s[0].clone();
                    s[0] = env.call(Static, c"android/os/SystemClock", c"elapsedRealtime", c"()J", Long, 0, &[])?;
                    s[1] = bits(30000);
                    s[0] = bits(s[0].l().wrapping_add(s[1].l()) as u64);
                    local[4] = s[0].clone();
                    block = 8;
                }
                8 => {
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/io/InputStream", c"read", c"([B)I", Int, s[0].p(), &[s[1].0])?;
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = int(-1);
                    if s[0].i() == s[1].i() {
                        block = 39;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[6].clone();
                    s[0] = bits(s[0].i().wrapping_sub(s[1].i()) as u64);
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    if s[0].i() < 0 {
                        block = 26;
                        continue;
                    }
                    s[0] = env.call(Static, c"android/os/SystemClock", c"elapsedRealtime", c"()J", Long, 0, &[])?;
                    s[1] = local[4].clone();
                    s[0] = int(if s[0].l() == s[1].l() {
                        0
                    } else if s[0].l() > s[1].l() {
                        1
                    } else {
                        -1
                    });
                    if s[0].i() <= 0 {
                        block = 32;
                        continue;
                    }
                    block = 26;
                }
                26 => {
                    s[0] = env.alloc(c"java/io/IOException")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("limit")?;
                    env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                }
                32 => {
                    s[0] = local[1].clone();
                    s[1] = local[3].clone();
                    s[2] = int(0);
                    s[3] = local[6].clone();
                    env.call(Virtual, c"java/io/OutputStream", c"write", c"([BII)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    block = 41;
                    continue;
                }
                39 => {
                    return Ok(bits(0));
                }
                41 => {
                    block = 8;
                    continue;
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Core.fetch(I)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_fetch__I(env: Env, this: usize, a0: i32) -> i32 {
    let result=env.finish((||->R{
let mut local:[V;12]=core::array::from_fn(|_|bits(0));let mut s:[V;5]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
local[1]=bits(a0 as u64);
let mut block=0usize;
loop {let run=(||->R{
loop{match block {
0=>{
s[0]=env.alloc(c"java/util/Random")?;
s[1]=s[0].clone();
env.call(Special,c"java/util/Random",c"<init>",c"()V",Void,s[1].p(),&[])?;
local[4]=s[0].clone();
s[0]=local[1].clone();
if s[0].i()!=0{block=51;continue;}
s[0]=env.text16("https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=1&mkt=zh-CN")?;
s[0]=env.call(Static,c"app/kabewe/engine/Core",c"json",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,0,&[s[0].0])?;
s[1]=env.text16("images")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONArray",c"(Ljava/lang/String;)Lorg/json/JSONArray;",Object,s[0].p(),&[s[1].0])?;
s[1]=int(0);
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[5]=s[0].clone();
s[0]=local[5].clone();
s[1]=env.text16("url")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[6]=s[0].clone();
s[0]=local[6].clone();
s[1]=env.text16("/th?id=OHR.")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=26;continue;}
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
26=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("https://www.bing.com")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[6].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[2]=s[0].clone();
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("必应 · ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[5].clone();
s[2]=env.text16("title")?;
s[3]=local[5].clone();
s[4]=env.text16("startdate")?;
s[3]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[3].p(),&[s[4].0])?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[3]=s[0].clone();
block=367;continue;
},
51=>{
s[0]=local[1].clone();
s[1]=int(1);
if s[0].i()!=s[1].i(){block=94;continue;}
s[0]=env.text16("https://wallhaven.cc/api/v1/search?q=landscape&categories=100&purity=100&sorting=random")?;
s[0]=env.call(Static,c"app/kabewe/engine/Core",c"json",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,0,&[s[0].0])?;
s[1]=env.text16("data")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONArray",c"(Ljava/lang/String;)Lorg/json/JSONArray;",Object,s[0].p(),&[s[1].0])?;
s[1]=int(0);
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[5]=s[0].clone();
s[0]=local[5].clone();
s[1]=env.text16("path")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[2]=s[0].clone();
s[0]=env.text16("sfw")?;
s[1]=local[5].clone();
s[2]=env.text16("purity")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=76;continue;}
s[0]=local[2].clone();
s[1]=env.text16("https://w.wallhaven.cc/full/")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=81;continue;}
block=76;
},
76=>{
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
81=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("Wallhaven · ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[5].clone();
s[2]=env.text16("id")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[3]=s[0].clone();
block=367;continue;
},
94=>{
s[0]=local[1].clone();
s[1]=int(2);
if s[0].i()!=s[1].i(){block=204;continue;}
s[0]=env.text16("https://images-api.nasa.gov/search?q=nebula&media_type=image&page_size=30")?;
s[0]=env.call(Static,c"app/kabewe/engine/Core",c"json",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,0,&[s[0].0])?;
s[1]=env.text16("collection")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONObject",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("items")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONArray",c"(Ljava/lang/String;)Lorg/json/JSONArray;",Object,s[0].p(),&[s[1].0])?;
local[5]=s[0].clone();
s[0]=local[5].clone();
s[1]=local[4].clone();
s[2]=local[5].clone();
s[2]=env.call(Virtual,c"org/json/JSONArray",c"length",c"()I",Int,s[2].p(),&[])?;
s[1]=env.call(Virtual,c"java/util/Random",c"nextInt",c"(I)I",Int,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("data")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONArray",c"(Ljava/lang/String;)Lorg/json/JSONArray;",Object,s[0].p(),&[s[1].0])?;
s[1]=int(0);
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("nasa_id")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[6]=s[0].clone();
s[0]=local[6].clone();
s[1]=env.text16("[a-zA-Z0-9_-]{1,100}")?;
s[0]=env.call(Virtual,c"java/lang/String",c"matches",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=126;continue;}
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
126=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("NASA · ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[6].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[7]=s[0].clone();
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("https://images-assets.nasa.gov/image/")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[6].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("/")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[6].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("~large.jpg")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[8]=s[0].clone();
block=151;
},
151=>{
s[0]=local[8].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Core",c"get",c"(Ljava/lang/String;)Ljava/io/InputStream;",Object,0,&[s[0].0])?;
local[9]=s[0].clone();
block=155;
},
155=>{
s[0]=local[0].clone();
s[1]=local[9].clone();
s[2]=local[7].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"store",c"(Ljava/io/InputStream;Ljava/lang/String;)I",Int,s[0].p(),&[s[1].0,s[2].0])?;
local[10]=s[0].clone();
s[0]=local[9].clone();
if s[0].p()==0{block=165;continue;}
s[0]=local[9].clone();
env.call(Virtual,c"java/io/InputStream",c"close",c"()V",Void,s[0].p(),&[])?;
block=165;
},
165=>{
s[0]=local[10].clone();
block=167;
},
167=>{
return Ok(s[0].clone());
},
169=>{
local[10]=s[0].clone();
s[0]=local[9].clone();
if s[0].p()==0{block=183;continue;}
block=173;
},
173=>{
s[0]=local[9].clone();
env.call(Virtual,c"java/io/InputStream",c"close",c"()V",Void,s[0].p(),&[])?;
block=176;
},
176=>{
block=183;continue;
},
178=>{
local[11]=s[0].clone();
s[0]=local[10].clone();
s[1]=local[11].clone();
env.call(Virtual,c"java/lang/Throwable",c"addSuppressed",c"(Ljava/lang/Throwable;)V",Void,s[0].p(),&[s[1].0])?;
block=183;
},
183=>{
s[0]=local[10].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
186=>{
local[9]=s[0].clone();
s[0]=env.text16("HTTP 404")?;
s[1]=local[9].clone();
s[1]=env.call(Virtual,c"java/io/IOException",c"getMessage",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=195;continue;}
s[0]=local[9].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
195=>{
s[0]=local[8].clone();
s[1]=env.text16("~large.jpg")?;
s[2]=env.text16("~medium.jpg")?;
s[0]=env.call(Virtual,c"java/lang/String",c"replace",c"(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
local[2]=s[0].clone();
s[0]=local[7].clone();
local[3]=s[0].clone();
block=367;continue;
},
204=>{
s[0]=local[1].clone();
s[1]=int(3);
if s[0].i()!=s[1].i(){block=258;continue;}
s[0]=env.text16("https://commons.wikimedia.org/w/api.php?action=query&format=json&generator=categorymembers&gcmtitle=Category:Featured_pictures_of_landscapes&gcmtype=file&gcmlimit=10&prop=imageinfo&iiprop=url&iiurlwidth=1920")?;
s[0]=env.call(Static,c"app/kabewe/engine/Core",c"json",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,0,&[s[0].0])?;
s[1]=env.text16("query")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONObject",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("pages")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONObject",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[5]=s[0].clone();
s[0]=local[5].clone();
s[1]=local[5].clone();
s[1]=env.call(Virtual,c"org/json/JSONObject",c"names",c"()Lorg/json/JSONArray;",Object,s[1].p(),&[])?;
s[2]=local[4].clone();
s[3]=local[5].clone();
s[3]=env.call(Virtual,c"org/json/JSONObject",c"length",c"()I",Int,s[3].p(),&[])?;
s[2]=env.call(Virtual,c"java/util/Random",c"nextInt",c"(I)I",Int,s[2].p(),&[s[3].0])?;
s[1]=env.call(Virtual,c"org/json/JSONArray",c"getString",c"(I)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONObject",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[6]=s[0].clone();
s[0]=local[6].clone();
s[1]=env.text16("imageinfo")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONArray",c"(Ljava/lang/String;)Lorg/json/JSONArray;",Object,s[0].p(),&[s[1].0])?;
s[1]=int(0);
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("thumburl")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[2]=s[0].clone();
s[0]=local[2].clone();
s[1]=env.text16("https://upload.wikimedia.org/")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=251;continue;}
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("Commons · ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[6].clone();
s[2]=env.text16("title")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[2]=int(5);
s[1]=env.call(Virtual,c"java/lang/String",c"substring",c"(I)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[3]=s[0].clone();
block=256;continue;
},
251=>{
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
256=>{
block=367;continue;
},
258=>{
s[0]=local[1].clone();
s[1]=int(4);
if s[0].i()!=s[1].i(){block=362;continue;}
s[0]=int(18);
s[0]=env.array(Int,s[0].i(),None)?;
s[1]=s[0].clone();
s[2]=int(0);
s[3]=int(10);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(1);
s[3]=int(11);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(2);
s[3]=int(12);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(3);
s[3]=int(13);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(4);
s[3]=int(14);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(5);
s[3]=int(15);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(6);
s[3]=int(16);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(7);
s[3]=int(17);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(8);
s[3]=int(18);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(9);
s[3]=int(19);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(10);
s[3]=int(28);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(11);
s[3]=int(29);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(12);
s[3]=int(37);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(13);
s[3]=int(39);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(14);
s[3]=int(62);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(15);
s[3]=int(1015);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(16);
s[3]=int(1016);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(17);
s[3]=int(1018);
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=local[4].clone();
s[2]=int(18);
s[1]=env.call(Virtual,c"java/util/Random",c"nextInt",c"(I)I",Int,s[1].p(),&[s[2].0])?;
s[0]=env.at(Int,s[0].p(),s[1].i(),None)?;
local[5]=s[0].clone();
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("https://picsum.photos/id/")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[5].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("/2560/1600")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[2]=s[0].clone();
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("Picsum · ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[5].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[3]=s[0].clone();
block=367;continue;
},
362=>{
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
367=>{
s[0]=local[2].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Core",c"get",c"(Ljava/lang/String;)Ljava/io/InputStream;",Object,0,&[s[0].0])?;
local[5]=s[0].clone();
block=371;
},
371=>{
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=local[3].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"store",c"(Ljava/io/InputStream;Ljava/lang/String;)I",Int,s[0].p(),&[s[1].0,s[2].0])?;
local[6]=s[0].clone();
s[0]=local[5].clone();
if s[0].p()==0{block=381;continue;}
s[0]=local[5].clone();
env.call(Virtual,c"java/io/InputStream",c"close",c"()V",Void,s[0].p(),&[])?;
block=381;
},
381=>{
s[0]=local[6].clone();
block=383;
},
383=>{
return Ok(s[0].clone());
},
385=>{
local[6]=s[0].clone();
s[0]=local[5].clone();
if s[0].p()==0{block=399;continue;}
block=389;
},
389=>{
s[0]=local[5].clone();
env.call(Virtual,c"java/io/InputStream",c"close",c"()V",Void,s[0].p(),&[])?;
block=392;
},
392=>{
block=399;continue;
},
394=>{
local[7]=s[0].clone();
s[0]=local[6].clone();
s[1]=local[7].clone();
env.call(Virtual,c"java/lang/Throwable",c"addSuppressed",c"(Ljava/lang/Throwable;)V",Void,s[0].p(),&[s[1].0])?;
block=399;
},
399=>{
s[0]=local[6].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},_=>unreachable!()}}
})();let ex=match run{Ok(v)=>return Ok(v),Err(v)=>v};
if (155..167).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=169;continue;}
if (173..176).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=178;continue;}
if (151..167).contains(&block)&&env.instance(ex.p(),c"java/io/IOException")?{s[0]=ex;block=186;continue;}
if (169..186).contains(&block)&&env.instance(ex.p(),c"java/io/IOException")?{s[0]=ex;block=186;continue;}
if (371..383).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=385;continue;}
if (389..392).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=394;continue;}
return Err(ex);}
})());
    result as i32
}
// Core.store(Ljava/io/InputStream;Ljava/lang/String;)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_store__Ljava_io_InputStream_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Core",
                        c"store",
                        c"(Ljava/io/InputStream;Ljava/lang/String;Z)I",
                        Int,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Core.store(Ljava/io/InputStream;Ljava/lang/String;Z)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_store__Ljava_io_InputStream_2Ljava_lang_String_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Core", c"dir", c"Ljava/io/File;", Object, s[0].p(), None)?;
                            s[1] = local[1].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/StagedImage",
                                c"local",
                                c"(Ljava/io/File;Ljava/io/InputStream;)Lapp/kabewe/engine/StagedImage;",
                                Object,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            local[4] = s[0].clone();
                            block = 6;
                        }
                        6 => {
                            s[0] = local[0].clone();
                            s[1] = local[4].clone();
                            s[2] = local[2].clone();
                            s[3] = local[3].clone();
                            s[0] = env.call(
                                Virtual,
                                c"app/kabewe/engine/Core",
                                c"commitImage",
                                c"(Lapp/kabewe/engine/StagedImage;Ljava/lang/String;Z)I",
                                Int,
                                s[0].p(),
                                &[s[1].0, s[2].0, s[3].0],
                            )?;
                            local[5] = s[0].clone();
                            block = 13;
                        }
                        13 => {
                            s[0] = local[4].clone();
                            if s[0].p() == 0 {
                                block = 18;
                                continue;
                            }
                            s[0] = local[4].clone();
                            env.call(Virtual, c"app/kabewe/engine/StagedImage", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 18;
                        }
                        18 => {
                            s[0] = local[5].clone();
                            return Ok(s[0].clone());
                        }
                        21 => {
                            local[5] = s[0].clone();
                            s[0] = local[4].clone();
                            if s[0].p() == 0 {
                                block = 35;
                                continue;
                            }
                            block = 25;
                        }
                        25 => {
                            s[0] = local[4].clone();
                            env.call(Virtual, c"app/kabewe/engine/StagedImage", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 28;
                        }
                        28 => {
                            block = 35;
                            continue;
                        }
                        30 => {
                            local[6] = s[0].clone();
                            s[0] = local[5].clone();
                            s[1] = local[6].clone();
                            env.call(
                                Virtual,
                                c"java/lang/Throwable",
                                c"addSuppressed",
                                c"(Ljava/lang/Throwable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 35;
                        }
                        35 => {
                            s[0] = local[5].clone();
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
            if (6..13).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 21;
                continue;
            }
            if (25..28).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 30;
                continue;
            }
            return Err(ex);
        }
    })());
    result as i32
}
// Core.commitImage(Lapp/kabewe/engine/StagedImage;Ljava/lang/String;Z)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_commitImage__Lapp_kabewe_engine_StagedImage_2Ljava_lang_String_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 16] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = local[1].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/StagedImage", c"file", c"Ljava/io/File;", Object, s[0].p(), None)?;
                            local[4] = s[0].clone();
                            s[0] = local[1].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/StagedImage", c"digest", c"()[B", Object, s[0].p(), &[])?;
                            s[1] = int(2);
                            s[0] = env.call(
                                Static,
                                c"android/util/Base64",
                                c"encodeToString",
                                c"([BI)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            local[5] = s[0].clone();
                            s[0] = env.alloc(c"android/graphics/BitmapFactory$Options")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"android/graphics/BitmapFactory$Options", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            local[6] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = int(1);
                            env.field(
                                false,
                                c"android/graphics/BitmapFactory$Options",
                                c"inJustDecodeBounds",
                                c"Z",
                                Bool,
                                s[0].p(),
                                Some(s[1].0),
                            )?;
                            s[0] = local[4].clone();
                            s[0] = env.call(Virtual, c"java/io/File", c"getPath", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[1] = local[6].clone();
                            s[0] = env.call(
                                Static,
                                c"android/graphics/BitmapFactory",
                                c"decodeFile",
                                c"(Ljava/lang/String;Landroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;",
                                Object,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            s[0] = bits(0);
                            s[0] = local[6].clone();
                            s[0] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outWidth", c"I", Int, s[0].p(), None)?;
                            local[7] = s[0].clone();
                            s[0] = local[6].clone();
                            s[0] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outHeight", c"I", Int, s[0].p(), None)?;
                            local[8] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = local[6].clone();
                            s[1] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outWidth", c"I", Int, s[1].p(), None)?;
                            s[2] = local[6].clone();
                            s[2] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outHeight", c"I", Int, s[2].p(), None)?;
                            s[3] = local[4].clone();
                            s[3] = env.call(Virtual, c"java/io/File", c"length", c"()J", Long, s[3].p(), &[])?;
                            s[4] = int(1);
                            s[1] =
                                env.call(Static, c"app/kabewe/engine/Core", c"sample", c"(IIJI)I", Int, 0, &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                            env.field(false, c"android/graphics/BitmapFactory$Options", c"inSampleSize", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[6].clone();
                            s[0] = env.field(false, c"android/graphics/BitmapFactory$Options", c"inSampleSize", c"I", Int, s[0].p(), None)?;
                            if s[0].i() == 0 {
                                block = 59;
                                continue;
                            }
                            s[0] = int(3);
                            s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                            s[1] = s[0].clone();
                            s[2] = int(0);
                            s[3] = env.text16("image/jpeg")?;
                            env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                            s[1] = s[0].clone();
                            s[2] = int(1);
                            s[3] = env.text16("image/webp")?;
                            env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                            s[1] = s[0].clone();
                            s[2] = int(2);
                            s[3] = env.text16("image/png")?;
                            env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                            s[0] = env.call(
                                Static,
                                c"java/util/Arrays",
                                c"asList",
                                c"([Ljava/lang/Object;)Ljava/util/List;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            s[1] = local[6].clone();
                            s[1] = env.field(
                                false,
                                c"android/graphics/BitmapFactory$Options",
                                c"outMimeType",
                                c"Ljava/lang/String;",
                                Object,
                                s[1].p(),
                                None,
                            )?;
                            s[0] = env.call(Virtual, c"java/util/List", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() != 0 {
                                block = 65;
                                continue;
                            }
                            block = 59;
                        }
                        59 => {
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("format")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        65 => {
                            s[0] = local[6].clone();
                            s[1] = int(0);
                            env.field(
                                false,
                                c"android/graphics/BitmapFactory$Options",
                                c"inJustDecodeBounds",
                                c"Z",
                                Bool,
                                s[0].p(),
                                Some(s[1].0),
                            )?;
                            s[0] = local[4].clone();
                            s[0] = env.call(Virtual, c"java/io/File", c"getPath", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[1] = local[6].clone();
                            s[0] = env.call(
                                Static,
                                c"android/graphics/BitmapFactory",
                                c"decodeFile",
                                c"(Ljava/lang/String;Landroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;",
                                Object,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            local[9] = s[0].clone();
                            s[0] = local[9].clone();
                            if s[0].p() != 0 {
                                block = 81;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("decode")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        81 => {
                            s[0] = local[9].clone();
                            env.call(Virtual, c"android/graphics/Bitmap", c"recycle", c"()V", Void, s[0].p(), &[])?;
                            s[0] = env.class(c"app/kabewe/engine/Core")?;
                            s[1] = s[0].clone();
                            local[10] = s[1].clone();
                            env.monitor(s[0].p(), true)?;
                            block = 88;
                        }
                        88 => {
                            s[0] = local[0].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                            local[11] = s[0].clone();
                            s[0] = local[4].clone();
                            s[0] = env.call(Virtual, c"java/io/File", c"length", c"()J", Long, s[0].p(), &[])?;
                            local[12] = s[0].clone();
                            s[0] = local[11].clone();
                            s[1] = int(3);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[14] = s[0].clone();
                            block = 99;
                        }
                        99 => {
                            s[0] = local[14].clone();
                            if s[0].i() < 0 {
                                block = 148;
                                continue;
                            }
                            s[0] = local[5].clone();
                            s[1] = local[0].clone();
                            s[1] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[1].p(),
                                None,
                            )?;
                            s[2] = env.alloc(c"java/lang/StringBuilder")?;
                            s[3] = s[2].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                            s[3] = env.text16("hash")?;
                            s[2] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[2].p(),
                                &[s[3].0],
                            )?;
                            s[3] = local[14].clone();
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
                            s[3] = env.text16("")?;
                            s[1] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"getString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                                Object,
                                s[1].p(),
                                &[s[2].0, s[3].0],
                            )?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() == 0 {
                                block = 125;
                                continue;
                            }
                            s[0] = local[3].clone();
                            if s[0].i() == 0 {
                                block = 134;
                                continue;
                            }
                            s[0] = local[2].clone();
                            s[1] = local[0].clone();
                            s[2] = local[14].clone();
                            s[1] =
                                env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[1].p(), &[s[2].0])?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() != 0 {
                                block = 134;
                                continue;
                            }
                            block = 125;
                        }
                        125 => {
                            s[0] = local[12].clone();
                            s[1] = local[0].clone();
                            s[2] = local[14].clone();
                            s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[1].p(), &[s[2].0])?;
                            s[1] = env.call(Virtual, c"java/io/File", c"length", c"()J", Long, s[1].p(), &[])?;
                            s[0] = bits(s[0].l().wrapping_add(s[1].l()) as u64);
                            local[12] = s[0].clone();
                            block = 140;
                            continue;
                        }
                        134 => {
                            s[0] = local[14].clone();
                            s[1] = local[10].clone();
                            env.monitor(s[1].p(), false)?;
                            block = 138;
                        }
                        138 => {
                            return Ok(s[0].clone());
                        }
                        140 => {
                            s[0] = local[11].clone();
                            s[1] = local[14].clone();
                            s[2] = int(1);
                            s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[14] = s[0].clone();
                            block = 99;
                            continue;
                        }
                        148 => {
                            s[0] = local[11].clone();
                            s[1] = int(3);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextClearBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[14] = s[0].clone();
                            s[0] = local[11].clone();
                            s[1] = local[14].clone();
                            env.call(Virtual, c"java/util/BitSet", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[14].clone();
                            s[1] = local[12].clone();
                            s[2] = local[0].clone();
                            s[2] = env.field(false, c"app/kabewe/engine/Core", c"dir", c"Ljava/io/File;", Object, s[2].p(), None)?;
                            s[2] = env.call(Virtual, c"java/io/File", c"getUsableSpace", c"()J", Long, s[2].p(), &[])?;
                            s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"accept", c"(IJJ)Z", Bool, 0, &[s[0].0, s[1].0, s[2].0])?;
                            if s[0].i() != 0 {
                                block = 168;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("full")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        168 => {
                            s[0] = local[4].clone();
                            s[1] = local[0].clone();
                            s[2] = local[14].clone();
                            s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[1].p(), &[s[2].0])?;
                            s[0] = env.call(Virtual, c"java/io/File", c"renameTo", c"(Ljava/io/File;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() != 0 {
                                block = 180;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            s[2] = env.text16("rename")?;
                            env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        180 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"edit",
                                c"()Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[],
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("name")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[14].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[2] = local[2].clone();
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("hash")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[14].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[2] = local[5].clone();
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("allV2")?;
                            s[2] = local[11].clone();
                            s[2] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"encode",
                                c"(Ljava/util/BitSet;)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[2].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("autoOrient:")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[14].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[2] = local[7].clone();
                            s[3] = local[8].clone();
                            s[2] = env.call(Static, c"app/kabewe/engine/Core", c"classify", c"(II)I", Int, 0, &[s[2].0, s[3].0])?;
                            s[3] = int(1);
                            if s[2].i() != s[3].i() {
                                block = 223;
                                continue;
                            }
                            s[2] = env.text16("p")?;
                            block = 233;
                            continue;
                        }
                        223 => {
                            s[2] = local[7].clone();
                            s[3] = local[8].clone();
                            s[2] = env.call(Static, c"app/kabewe/engine/Core", c"classify", c"(II)I", Int, 0, &[s[2].0, s[3].0])?;
                            s[3] = int(2);
                            if s[2].i() != s[3].i() {
                                block = 231;
                                continue;
                            }
                            s[2] = env.text16("l")?;
                            block = 233;
                            continue;
                        }
                        231 => {
                            s[2] = env.text16("b")?;
                            block = 233;
                        }
                        233 => {
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[14].clone();
                            s[1] = local[10].clone();
                            env.monitor(s[1].p(), false)?;
                            block = 239;
                        }
                        239 => {
                            return Ok(s[0].clone());
                        }
                        241 => {
                            local[15] = s[0].clone();
                            s[0] = local[10].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 245;
                        }
                        245 => {
                            s[0] = local[15].clone();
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
            if (88..138).contains(&block) {
                s[0] = ex;
                block = 241;
                continue;
            }
            if (140..239).contains(&block) {
                s[0] = ex;
                block = 241;
                continue;
            }
            if (241..245).contains(&block) {
                s[0] = ex;
                block = 241;
                continue;
            }
            return Err(ex);
        }
    })());
    result as i32
}
// Core.remove(Ljava/util/BitSet;)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_remove__Ljava_util_BitSet_2(env: Env, this: usize, a0: usize) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 13] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = env.class(c"app/kabewe/engine/Core")?;
                            s[1] = s[0].clone();
                            local[3] = s[1].clone();
                            env.monitor(s[0].p(), true)?;
                            block = 5;
                        }
                        5 => {
                            s[0] = local[0].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                            local[4] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"stars", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                            local[5] = s[0].clone();
                            s[0] = local[4].clone();
                            s[1] = bits(0);
                            s[2] = local[1].clone();
                            s[3] = int(0);
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"membership",
                                c"(Ljava/util/BitSet;Ljava/util/BitSet;Ljava/util/BitSet;Z)Ljava/util/BitSet;",
                                Object,
                                0,
                                &[s[0].0, s[1].0, s[2].0, s[3].0],
                            )?;
                            local[6] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = int(3);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[7] = s[0].clone();
                            block = 22;
                        }
                        22 => {
                            s[0] = local[7].clone();
                            if s[0].i() < 0 {
                                block = 46;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[1] = local[7].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[0].p(), &[s[1].0])?;
                            s[0] = env.call(Virtual, c"java/io/File", c"exists", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 38;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[1] = local[7].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[0].p(), &[s[1].0])?;
                            s[0] = env.call(Virtual, c"java/io/File", c"delete", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() != 0 {
                                block = 38;
                                continue;
                            }
                            s[0] = local[6].clone();
                            s[1] = local[7].clone();
                            env.call(Virtual, c"java/util/BitSet", c"clear", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                            block = 38;
                        }
                        38 => {
                            s[0] = local[6].clone();
                            s[1] = local[7].clone();
                            s[2] = int(1);
                            s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[7] = s[0].clone();
                            block = 22;
                            continue;
                        }
                        46 => {
                            s[0] = local[0].clone();
                            s[0] =
                                env.call(Virtual, c"app/kabewe/engine/Core", c"custom", c"()Ljava/util/ArrayList;", Object, s[0].p(), &[])?;
                            local[7] = s[0].clone();
                            s[0] = local[7].clone();
                            s[1] = local[6].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"bind1",
                                c"(Ljava/util/BitSet;)Ljava/util/function/Predicate;",
                                Object,
                                0,
                                &[s[1].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"java/util/ArrayList",
                                c"removeIf",
                                c"(Ljava/util/function/Predicate;)Z",
                                Bool,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[0] = bits(0);
                            s[0] = local[4].clone();
                            s[1] = local[6].clone();
                            env.call(Virtual, c"java/util/BitSet", c"andNot", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[5].clone();
                            s[1] = local[6].clone();
                            env.call(Virtual, c"java/util/BitSet", c"andNot", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"edit",
                                c"()Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[],
                            )?;
                            s[1] = env.text16("allV2")?;
                            s[2] = local[4].clone();
                            s[2] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"encode",
                                c"(Ljava/util/BitSet;)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[2].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("starsV2")?;
                            s[2] = local[5].clone();
                            s[2] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"encode",
                                c"(Ljava/util/BitSet;)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[2].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("list")?;
                            s[2] = env.text16(",")?;
                            s[3] = local[7].clone();
                            s[2] = env.call(
                                Static,
                                c"android/text/TextUtils",
                                c"join",
                                c"(Ljava/lang/CharSequence;Ljava/lang/Iterable;)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[2].0, s[3].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            local[8] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = int(3);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[9] = s[0].clone();
                            block = 82;
                        }
                        82 => {
                            s[0] = local[9].clone();
                            if s[0].i() < 0 {
                                block = 150;
                                continue;
                            }
                            s[0] = local[8].clone();
                            s[1] = local[9].clone();
                            s[1] = env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[1].0])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = local[9].clone();
                            s[2] = int(0);
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/DisplayFit",
                                c"key",
                                c"(IZ)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = local[9].clone();
                            s[2] = int(1);
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/DisplayFit",
                                c"key",
                                c"(IZ)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("autoOrient:")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[9].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("orient:")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[9].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("name")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[9].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("source")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[9].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("hash")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[9].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[0] = bits(0);
                            s[0] = local[6].clone();
                            s[1] = local[9].clone();
                            s[2] = int(1);
                            s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[9] = s[0].clone();
                            block = 82;
                            continue;
                        }
                        150 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Library",
                                c"keys",
                                c"(Landroid/content/SharedPreferences;)Ljava/util/List;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            s[0] = env.call(Virtual, c"java/util/List", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                            local[9] = s[0].clone();
                            block = 156;
                        }
                        156 => {
                            s[0] = local[9].clone();
                            s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 202;
                                continue;
                            }
                            s[0] = local[9].clone();
                            s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                            env.cast(s[0].p(), c"java/lang/String")?;
                            local[10] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[1] = local[10].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Library",
                                c"members",
                                c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;",
                                Object,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            local[11] = s[0].clone();
                            s[0] = local[11].clone();
                            s[1] = local[6].clone();
                            env.call(Virtual, c"java/util/BitSet", c"andNot", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[8].clone();
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("items:")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[10].clone();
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
                            s[2] = local[11].clone();
                            s[2] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"encode",
                                c"(Ljava/util/BitSet;)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[2].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = bits(0);
                            s[0] = local[11].clone();
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 200;
                                continue;
                            }
                            s[0] = local[10].clone();
                            s[1] = local[0].clone();
                            s[1] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[1].p(),
                                None,
                            )?;
                            s[2] = env.text16("scope")?;
                            s[3] = env.text16("")?;
                            s[1] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"getString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                                Object,
                                s[1].p(),
                                &[s[2].0, s[3].0],
                            )?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() == 0 {
                                block = 200;
                                continue;
                            }
                            s[0] = local[8].clone();
                            s[1] = env.text16("scope")?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[0] = bits(0);
                            block = 200;
                        }
                        200 => {
                            block = 156;
                            continue;
                        }
                        202 => {
                            s[0] = local[7].clone();
                            s[0] = env.call(Virtual, c"java/util/ArrayList", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 211;
                                continue;
                            }
                            s[0] = local[8].clone();
                            s[1] = env.text16("custom")?;
                            s[2] = int(0);
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putBoolean",
                                c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = bits(0);
                            block = 211;
                        }
                        211 => {
                            s[0] = local[5].clone();
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 220;
                                continue;
                            }
                            s[0] = local[8].clone();
                            s[1] = env.text16("only")?;
                            s[2] = int(0);
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putBoolean",
                                c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = bits(0);
                            block = 220;
                        }
                        220 => {
                            s[0] = local[6].clone();
                            s[1] = local[0].clone();
                            s[1] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[1].p(),
                                None,
                            )?;
                            s[2] = env.text16("anchor")?;
                            s[3] = int(0);
                            s[1] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"getInt",
                                c"(Ljava/lang/String;I)I",
                                Int,
                                s[1].p(),
                                &[s[2].0, s[3].0],
                            )?;
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"get", c"(I)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() == 0 {
                                block = 240;
                                continue;
                            }
                            s[0] = local[8].clone();
                            s[1] = env.text16("anchor")?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = env.text16("pos")?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = env.text16("seed")?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"remove",
                                c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = env.text16("start")?;
                            s[2] = env.call(Static, c"java/lang/System", c"currentTimeMillis", c"()J", Long, 0, &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putLong",
                                c"(Ljava/lang/String;J)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = bits(0);
                            block = 240;
                        }
                        240 => {
                            s[0] = local[8].clone();
                            env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[0].clone();
                            env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                            s[0] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                            env.call(Virtual, c"android/util/LruCache", c"evictAll", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[6].clone();
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[0].p(), &[])?;
                            local[2] = s[0].clone();
                            s[0] = local[3].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 252;
                        }
                        252 => {
                            block = 261;
                            continue;
                        }
                        254 => {
                            local[12] = s[0].clone();
                            s[0] = local[3].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 258;
                        }
                        258 => {
                            s[0] = local[12].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        261 => {
                            s[0] = local[2].clone();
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
            if (5..252).contains(&block) {
                s[0] = ex;
                block = 254;
                continue;
            }
            if (254..258).contains(&block) {
                s[0] = ex;
                block = 254;
                continue;
            }
            return Err(ex);
        }
    })());
    result as i32
}
// Core.lambda$remove$0(Ljava/util/BitSet;Ljava/lang/Integer;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_lambda_00024remove_000240__Ljava_util_BitSet_2Ljava_lang_Integer_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> u8 {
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
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"get", c"(I)Z", Bool, s[0].p(), &[s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Core.rustStatic()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Core_rustStatic__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/util/concurrent/atomic/AtomicBoolean")?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    env.call(Special, c"java/util/concurrent/atomic/AtomicBoolean", c"<init>", c"(Z)V", Void, s[1].p(), &[s[2].0])?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Core",
                        c"ORIENT_SCANNING",
                        c"Ljava/util/concurrent/atomic/AtomicBoolean;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] = env.call(
                        Static,
                        c"java/util/concurrent/Executors",
                        c"newSingleThreadExecutor",
                        c"()Ljava/util/concurrent/ExecutorService;",
                        Object,
                        0,
                        &[],
                    )?;
                    env.field(true, c"app/kabewe/engine/Core", c"IO", c"Ljava/util/concurrent/ExecutorService;", Object, 0, Some(s[0].0))?;
                    s[0] = int(7);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("固定")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("10 秒")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("1 分钟")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("15 分钟")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(4);
                    s[3] = env.text16("1 小时")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(5);
                    s[3] = env.text16("每天")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(6);
                    s[3] = env.text16("按时段")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Core", c"modes", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = int(3);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("暮色山海")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("青蓝极夜")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("琥珀日出")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Core", c"scenes", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = env.call(
                        Static,
                        c"java/util/concurrent/Executors",
                        c"newSingleThreadExecutor",
                        c"()Ljava/util/concurrent/ExecutorService;",
                        Object,
                        0,
                        &[],
                    )?;
                    env.field(true, c"app/kabewe/engine/Core", c"NET", c"Ljava/util/concurrent/ExecutorService;", Object, 0, Some(s[0].0))?;
                    s[0] = env.call(
                        Static,
                        c"java/util/concurrent/Executors",
                        c"newSingleThreadExecutor",
                        c"()Ljava/util/concurrent/ExecutorService;",
                        Object,
                        0,
                        &[],
                    )?;
                    env.field(true, c"app/kabewe/engine/Core", c"META", c"Ljava/util/concurrent/ExecutorService;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Core$BitmapCache")?;
                    s[1] = s[0].clone();
                    s[2] = bits(14680064);
                    env.call(Special, c"app/kabewe/engine/Core$BitmapCache", c"<init>", c"(I)V", Void, s[1].p(), &[s[2].0])?;
                    env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, Some(s[0].0))?;
                    s[0] = int(5);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("必应每日")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("Wallhaven")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("NASA 星空")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("维基共享资源")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(4);
                    s[3] = env.text16("Picsum 摄影")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Core", c"sources", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
