use super::jni::{Kind::*, Mode::*, *};
// FitPresets$Entry.rustInit(Ljava/lang/String;Ljava/lang/String;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_FitPresets_00024Entry_rustInit__Ljava_lang_String_2Ljava_lang_String_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/FitPresets$Entry", c"name", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/FitPresets$Entry", c"value", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/FitPresets$Entry", c"custom", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// FitPresets.all(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_FitPresets_all__Landroid_content_SharedPreferences_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[1] = s[0].clone();
                    s[0] = env.field(
                        true,
                        c"app/kabewe/engine/FitPresets",
                        c"BUILTIN",
                        c"[Lapp/kabewe/engine/FitPresets$Entry;",
                        Object,
                        0,
                        None,
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.length(s[0].p())?;
                    local[3] = s[0].clone();
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    block = 12;
                }
                12 => {
                    s[0] = local[4].clone();
                    s[1] = local[3].clone();
                    if s[0].i() >= s[1].i() {
                        block = 26;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[4].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    local[5] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    local[4] = int(local[4].i().wrapping_add(1));
                    block = 12;
                    continue;
                }
                26 => {
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/FitPresets",
                        c"custom",
                        c"(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"addAll", c"(Ljava/util/Collection;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    s[0] = local[1].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// FitPresets.custom(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_FitPresets_custom__Landroid_content_SharedPreferences_2(
    env: Env,
    this: usize,
    a0: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/FitPresets",
                        c"read",
                        c"(Landroid/content/SharedPreferences;)Lorg/json/JSONArray;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = int(0);
                    local[3] = s[0].clone();
                    block = 10;
                }
                10 => {
                    s[0] = local[3].clone();
                    s[1] = local[2].clone();
                    s[1] = env.call(Virtual, c"org/json/JSONArray", c"length", c"()I", Int, s[1].p(), &[])?;
                    if s[0].i() >= s[1].i() {
                        block = 51;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[3].clone();
                    s[0] =
                        env.call(Virtual, c"org/json/JSONArray", c"optJSONObject", c"(I)Lorg/json/JSONObject;", Object, s[0].p(), &[s[1].0])?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    if s[0].p() != 0 {
                        block = 22;
                        continue;
                    }
                    block = 48;
                    continue;
                }
                22 => {
                    s[0] = local[4].clone();
                    s[1] = env.text16("name")?;
                    s[2] = env.text16("")?;
                    s[0] = env.call(
                        Virtual,
                        c"org/json/JSONObject",
                        c"optString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = env.text16("value")?;
                    s[2] = env.text16("")?;
                    s[0] = env.call(
                        Virtual,
                        c"org/json/JSONObject",
                        c"optString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[6] = s[0].clone();
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 48;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 48;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/FitPresets$Entry")?;
                    s[2] = s[1].clone();
                    s[3] = local[5].clone();
                    s[4] = local[6].clone();
                    s[5] = int(1);
                    env.call(
                        Special,
                        c"app/kabewe/engine/FitPresets$Entry",
                        c"<init>",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 48;
                }
                48 => {
                    local[3] = int(local[3].i().wrapping_add(1));
                    block = 10;
                    continue;
                }
                51 => {
                    s[0] = local[1].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// FitPresets.validationError(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_FitPresets_validationError__Landroid_content_SharedPreferences_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    if s[0].p() != 0 {
                        block = 5;
                        continue;
                    }
                    s[0] = env.text16("")?;
                    block = 8;
                    continue;
                }
                5 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    block = 8;
                }
                8 => {
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 15;
                        continue;
                    }
                    s[0] = env.text16("请输入预设名称")?;
                    return Ok(s[0].clone());
                }
                15 => {
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"length", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(24);
                    if s[0].i() <= s[1].i() {
                        block = 22;
                        continue;
                    }
                    s[0] = env.text16("名称不超过 24 个字符")?;
                    return Ok(s[0].clone());
                }
                22 => {
                    s[0] = env.field(
                        true,
                        c"app/kabewe/engine/FitPresets",
                        c"BUILTIN",
                        c"[Lapp/kabewe/engine/FitPresets$Entry;",
                        Object,
                        0,
                        None,
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    s[0] = env.length(s[0].p())?;
                    local[4] = s[0].clone();
                    s[0] = int(0);
                    local[5] = s[0].clone();
                    block = 30;
                }
                30 => {
                    s[0] = local[5].clone();
                    s[1] = local[4].clone();
                    if s[0].i() >= s[1].i() {
                        block = 48;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[5].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/FitPresets$Entry", c"name", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 45;
                        continue;
                    }
                    s[0] = env.text16("该名称已被内置预设使用")?;
                    return Ok(s[0].clone());
                }
                45 => {
                    local[5] = int(local[5].i().wrapping_add(1));
                    block = 30;
                    continue;
                }
                48 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/FitPresets",
                        c"custom",
                        c"(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    block = 53;
                }
                53 => {
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 70;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"app/kabewe/engine/FitPresets$Entry")?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/FitPresets$Entry", c"name", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 68;
                        continue;
                    }
                    s[0] = env.text16("名称已存在")?;
                    return Ok(s[0].clone());
                }
                68 => {
                    block = 53;
                    continue;
                }
                70 => {
                    s[0] = bits(0);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// FitPresets.save(Landroid/content/SharedPreferences;Ljava/lang/String;Ljava/lang/String;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_FitPresets_save__Landroid_content_SharedPreferences_2Ljava_lang_String_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = local[0].clone();
                            s[1] = local[1].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/FitPresets",
                                c"validationError",
                                c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/lang/String;",
                                Object,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            if s[0].p() == 0 {
                                block = 7;
                                continue;
                            }
                            s[0] = int(0);
                            return Ok(s[0].clone());
                        }
                        7 => {
                            s[0] = local[1].clone();
                            s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            local[3] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/FitPresets",
                                c"read",
                                c"(Landroid/content/SharedPreferences;)Lorg/json/JSONArray;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            local[4] = s[0].clone();
                            block = 14;
                        }
                        14 => {
                            s[0] = local[4].clone();
                            s[1] = env.alloc(c"org/json/JSONObject")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"org/json/JSONObject", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("name")?;
                            s[3] = local[3].clone();
                            s[1] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;Ljava/lang/Object;)Lorg/json/JSONObject;",
                                Object,
                                s[1].p(),
                                &[s[2].0, s[3].0],
                            )?;
                            s[2] = env.text16("value")?;
                            s[3] = local[2].clone();
                            s[1] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;Ljava/lang/Object;)Lorg/json/JSONObject;",
                                Object,
                                s[1].p(),
                                &[s[2].0, s[3].0],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONArray",
                                c"put",
                                c"(Ljava/lang/Object;)Lorg/json/JSONArray;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[0] = bits(0);
                            block = 27;
                        }
                        27 => {
                            block = 33;
                            continue;
                        }
                        29 => {
                            local[5] = s[0].clone();
                            s[0] = int(0);
                            return Ok(s[0].clone());
                        }
                        33 => {
                            s[0] = local[0].clone();
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"edit",
                                c"()Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[],
                            )?;
                            s[1] = env.text16("fitPresets")?;
                            s[2] = local[4].clone();
                            s[2] = env.call(Virtual, c"org/json/JSONArray", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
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
                            s[0] = int(1);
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
            if (14..27).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 29;
                continue;
            }
            return Err(ex);
        }
    })());
    result as u8
}
// FitPresets.remove(Landroid/content/SharedPreferences;Ljava/lang/String;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_FitPresets_remove__Landroid_content_SharedPreferences_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    if s[0].p() != 0 {
                        block = 5;
                        continue;
                    }
                    s[0] = env.text16("")?;
                    block = 8;
                    continue;
                }
                5 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    block = 8;
                }
                8 => {
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/FitPresets",
                        c"read",
                        c"(Landroid/content/SharedPreferences;)Lorg/json/JSONArray;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = env.alloc(c"org/json/JSONArray")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"org/json/JSONArray", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = int(0);
                    local[5] = s[0].clone();
                    s[0] = int(0);
                    local[6] = s[0].clone();
                    block = 21;
                }
                21 => {
                    s[0] = local[6].clone();
                    s[1] = local[3].clone();
                    s[1] = env.call(Virtual, c"org/json/JSONArray", c"length", c"()I", Int, s[1].p(), &[])?;
                    if s[0].i() >= s[1].i() {
                        block = 52;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[6].clone();
                    s[0] =
                        env.call(Virtual, c"org/json/JSONArray", c"optJSONObject", c"(I)Lorg/json/JSONObject;", Object, s[0].p(), &[s[1].0])?;
                    local[7] = s[0].clone();
                    s[0] = local[7].clone();
                    if s[0].p() == 0 {
                        block = 42;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[7].clone();
                    s[2] = env.text16("name")?;
                    s[3] = env.text16("")?;
                    s[1] = env.call(
                        Virtual,
                        c"org/json/JSONObject",
                        c"optString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 42;
                        continue;
                    }
                    s[0] = int(1);
                    local[5] = s[0].clone();
                    block = 49;
                    continue;
                }
                42 => {
                    s[0] = local[7].clone();
                    if s[0].p() == 0 {
                        block = 49;
                        continue;
                    }
                    s[0] = local[4].clone();
                    s[1] = local[7].clone();
                    s[0] = env.call(
                        Virtual,
                        c"org/json/JSONArray",
                        c"put",
                        c"(Ljava/lang/Object;)Lorg/json/JSONArray;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = bits(0);
                    block = 49;
                }
                49 => {
                    local[6] = int(local[6].i().wrapping_add(1));
                    block = 21;
                    continue;
                }
                52 => {
                    s[0] = local[5].clone();
                    if s[0].i() == 0 {
                        block = 62;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[1] = env.text16("fitPresets")?;
                    s[2] = local[4].clone();
                    s[2] = env.call(Virtual, c"org/json/JSONArray", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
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
                    block = 62;
                }
                62 => {
                    s[0] = local[5].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// FitPresets.read(Landroid/content/SharedPreferences;)Lorg/json/JSONArray;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_FitPresets_read__Landroid_content_SharedPreferences_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[0].clone();
                            s[1] = env.text16("fitPresets")?;
                            s[2] = env.text16("[]")?;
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
                            s[0] = local[1].clone();
                            if s[0].p() != 0 {
                                block = 13;
                                continue;
                            }
                            s[0] = env.alloc(c"org/json/JSONArray")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"org/json/JSONArray", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            block = 18;
                            continue;
                        }
                        13 => {
                            s[0] = env.alloc(c"org/json/JSONArray")?;
                            s[1] = s[0].clone();
                            s[2] = local[1].clone();
                            env.call(Special, c"org/json/JSONArray", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            block = 18;
                        }
                        18 => {
                            return Ok(s[0].clone());
                        }
                        20 => {
                            local[1] = s[0].clone();
                            s[0] = env.alloc(c"org/json/JSONArray")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"org/json/JSONArray", c"<init>", c"()V", Void, s[1].p(), &[])?;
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
            if (1..18).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 20;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// FitPresets.rustStatic()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_FitPresets_rustStatic__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(4);
                    s[0] = env.array(Object, s[0].i(), Some(c"app/kabewe/engine/FitPresets$Entry"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.alloc(c"app/kabewe/engine/FitPresets$Entry")?;
                    s[4] = s[3].clone();
                    s[5] = env.text16("均衡")?;
                    s[6] = env.text16("0,3,100,0,0")?;
                    s[7] = int(0);
                    env.call(
                        Special,
                        c"app/kabewe/engine/FitPresets$Entry",
                        c"<init>",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[4].p(),
                        &[s[5].0, s[6].0, s[7].0],
                    )?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.alloc(c"app/kabewe/engine/FitPresets$Entry")?;
                    s[4] = s[3].clone();
                    s[5] = env.text16("完整深色")?;
                    s[6] = env.text16("1,1,100,0,0")?;
                    s[7] = int(0);
                    env.call(
                        Special,
                        c"app/kabewe/engine/FitPresets$Entry",
                        c"<init>",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[4].p(),
                        &[s[5].0, s[6].0, s[7].0],
                    )?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.alloc(c"app/kabewe/engine/FitPresets$Entry")?;
                    s[4] = s[3].clone();
                    s[5] = env.text16("铺满亚克力")?;
                    s[6] = env.text16("2,4,100,0,0")?;
                    s[7] = int(0);
                    env.call(
                        Special,
                        c"app/kabewe/engine/FitPresets$Entry",
                        c"<init>",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[4].p(),
                        &[s[5].0, s[6].0, s[7].0],
                    )?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.alloc(c"app/kabewe/engine/FitPresets$Entry")?;
                    s[4] = s[3].clone();
                    s[5] = env.text16("纯黑")?;
                    s[6] = env.text16("0,2,100,0,0")?;
                    s[7] = int(0);
                    env.call(
                        Special,
                        c"app/kabewe/engine/FitPresets$Entry",
                        c"<init>",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[4].p(),
                        &[s[5].0, s[6].0, s[7].0],
                    )?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(
                        true,
                        c"app/kabewe/engine/FitPresets",
                        c"BUILTIN",
                        c"[Lapp/kabewe/engine/FitPresets$Entry;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
