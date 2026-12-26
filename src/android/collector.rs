use super::jni::{Kind::*, Mode::*, *};
// Collector.rustInit()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_rustInit__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/util/HashSet")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/util/HashSet", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[1] = env.call(
                        Static,
                        c"java/util/Collections",
                        c"synchronizedSet",
                        c"(Ljava/util/Set;)Ljava/util/Set;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Collector", c"running", c"Ljava/util/Set;", Object, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.key(I)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_key__I(env: Env, this: usize, a0: i32) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("job:")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[0].clone();
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Collector.config(Landroid/content/SharedPreferences;I)Lorg/json/JSONObject;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_config__Landroid_content_SharedPreferences_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = env.alloc(c"org/json/JSONObject")?;
                            s[1] = s[0].clone();
                            s[2] = local[0].clone();
                            s[3] = local[1].clone();
                            s[3] = env.call(Static, c"app/kabewe/engine/Collector", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[3].0])?;
                            s[4] = env.text16("{}")?;
                            s[2] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"getString",
                                c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                                Object,
                                s[2].p(),
                                &[s[3].0, s[4].0],
                            )?;
                            env.call(Special, c"org/json/JSONObject", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                            block = 10;
                        }
                        10 => {
                            return Ok(s[0].clone());
                        }
                        12 => {
                            local[2] = s[0].clone();
                            s[0] = env.alloc(c"org/json/JSONObject")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"org/json/JSONObject", c"<init>", c"()V", Void, s[1].p(), &[])?;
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
            if (1..10).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 12;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// Collector.stop(Lapp/kabewe/engine/Home;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_stop__Lapp_kabewe_engine_Home_2I(env: Env, this: usize, a0: usize, a1: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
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
                    s[1] = local[1].clone();
                    s[1] = env.call(Static, c"app/kabewe/engine/Collector", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = env.class(c"android/app/job/JobScheduler")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"getSystemService",
                        c"(Ljava/lang/Class;)Ljava/lang/Object;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    env.cast(s[0].p(), c"android/app/job/JobScheduler")?;
                    s[1] = local[1].clone();
                    s[2] = bits(36410);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    env.call(Virtual, c"android/app/job/JobScheduler", c"cancel", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.stopFor(Lapp/kabewe/engine/Home;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_stopFor__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(0);
                    local[2] = s[0].clone();
                    block = 3;
                }
                3 => {
                    s[0] = local[2].clone();
                    s[1] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[1] = env.length(s[1].p())?;
                    if s[0].i() >= s[1].i() {
                        block = 24;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = local[2].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"config",
                        c"(Landroid/content/SharedPreferences;I)Lorg/json/JSONObject;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    s[2] = env.text16("group")?;
                    s[1] = env.call(
                        Virtual,
                        c"org/json/JSONObject",
                        c"optString",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 21;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.call(Static, c"app/kabewe/engine/Collector", c"stop", c"(Lapp/kabewe/engine/Home;I)V", Void, 0, &[s[0].0, s[1].0])?;
                    block = 21;
                }
                21 => {
                    local[2] = int(local[2].i().wrapping_add(1));
                    block = 3;
                    continue;
                }
                24 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.schedule(Lapp/kabewe/engine/Home;ILjava/lang/String;IZLjava/lang/String;IIZ)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_schedule__Lapp_kabewe_engine_Home_2ILjava_lang_String_2IZLjava_lang_String_2IIZ(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: i32,
    a4: u8,
    a5: usize,
    a6: i32,
    a7: i32,
    a8: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        local[4] = bits(a4 as u64);
        local[5] = bits(a5 as u64);
        local[6] = bits(a6 as u64);
        local[7] = bits(a7 as u64);
        local[8] = bits(a8 as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = env.alloc(c"org/json/JSONObject")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"org/json/JSONObject", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            s[1] = env.text16("source")?;
                            s[2] = local[1].clone();
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;I)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("q")?;
                            s[2] = local[2].clone();
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;Ljava/lang/Object;)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("period")?;
                            s[2] = local[3].clone();
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;I)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("phone")?;
                            s[2] = local[4].clone();
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;Z)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("group")?;
                            s[2] = local[5].clone();
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;Ljava/lang/Object;)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("rate")?;
                            s[2] = local[6].clone();
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;I)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("count")?;
                            s[2] = local[7].clone();
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;I)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("wifi")?;
                            s[2] = local[8].clone();
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;Z)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[1] = env.text16("generation")?;
                            s[2] = env.call(Static, c"java/util/UUID", c"randomUUID", c"()Ljava/util/UUID;", Object, 0, &[])?;
                            s[2] = env.call(Virtual, c"java/util/UUID", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"org/json/JSONObject",
                                c"put",
                                c"(Ljava/lang/String;Ljava/lang/Object;)Lorg/json/JSONObject;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            local[9] = s[0].clone();
                            s[0] = local[0].clone();
                            s[1] = env.class(c"android/app/job/JobScheduler")?;
                            s[0] = env.call(
                                Virtual,
                                c"app/kabewe/engine/Home",
                                c"getSystemService",
                                c"(Ljava/lang/Class;)Ljava/lang/Object;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            env.cast(s[0].p(), c"android/app/job/JobScheduler")?;
                            s[1] = env.alloc(c"android/app/job/JobInfo$Builder")?;
                            s[2] = s[1].clone();
                            s[3] = bits(36410);
                            s[4] = local[1].clone();
                            s[3] = bits(s[3].i().wrapping_add(s[4].i()) as u64);
                            s[4] = env.alloc(c"android/content/ComponentName")?;
                            s[5] = s[4].clone();
                            s[6] = local[0].clone();
                            s[7] = env.class(c"app/kabewe/engine/Collector")?;
                            env.call(
                                Special,
                                c"android/content/ComponentName",
                                c"<init>",
                                c"(Landroid/content/Context;Ljava/lang/Class;)V",
                                Void,
                                s[5].p(),
                                &[s[6].0, s[7].0],
                            )?;
                            env.call(
                                Special,
                                c"android/app/job/JobInfo$Builder",
                                c"<init>",
                                c"(ILandroid/content/ComponentName;)V",
                                Void,
                                s[2].p(),
                                &[s[3].0, s[4].0],
                            )?;
                            s[2] = local[8].clone();
                            if s[2].i() == 0 {
                                block = 53;
                                continue;
                            }
                            s[2] = int(2);
                            block = 55;
                            continue;
                        }
                        53 => {
                            s[2] = int(1);
                            block = 55;
                        }
                        55 => {
                            s[1] = env.call(
                                Virtual,
                                c"android/app/job/JobInfo$Builder",
                                c"setRequiredNetworkType",
                                c"(I)Landroid/app/job/JobInfo$Builder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = int(1);
                            s[1] = env.call(
                                Virtual,
                                c"android/app/job/JobInfo$Builder",
                                c"setPersisted",
                                c"(Z)Landroid/app/job/JobInfo$Builder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = int(1);
                            s[1] = env.call(
                                Virtual,
                                c"android/app/job/JobInfo$Builder",
                                c"setRequiresStorageNotLow",
                                c"(Z)Landroid/app/job/JobInfo$Builder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[6].clone();
                            s[2] = env.call(Static, c"app/kabewe/engine/Policy", c"period", c"(I)J", Long, 0, &[s[2].0])?;
                            s[1] = env.call(
                                Virtual,
                                c"android/app/job/JobInfo$Builder",
                                c"setPeriodic",
                                c"(J)Landroid/app/job/JobInfo$Builder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[1] = env.call(
                                Virtual,
                                c"android/app/job/JobInfo$Builder",
                                c"build",
                                c"()Landroid/app/job/JobInfo;",
                                Object,
                                s[1].p(),
                                &[],
                            )?;
                            s[0] = env.call(
                                Virtual,
                                c"android/app/job/JobScheduler",
                                c"schedule",
                                c"(Landroid/app/job/JobInfo;)I",
                                Int,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[1] = int(1);
                            if s[0].i() == s[1].i() {
                                block = 72;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"java/io/IOException", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        72 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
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
                            s[1] = local[1].clone();
                            s[1] = env.call(Static, c"app/kabewe/engine/Collector", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[1].0])?;
                            s[2] = local[9].clone();
                            s[2] = env.call(Virtual, c"org/json/JSONObject", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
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
                            s[2] = env.text16("log:")?;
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
                            env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[0].clone();
                            env.call(Static, c"app/kabewe/engine/Collector", c"tasks", c"(Lapp/kabewe/engine/Home;)V", Void, 0, &[s[0].0])?;
                            block = 94;
                        }
                        94 => {
                            block = 106;
                            continue;
                        }
                        96 => {
                            local[9] = s[0].clone();
                            s[0] = env.text16("KabeweJob")?;
                            s[1] = env.text16("schedule")?;
                            s[2] = local[9].clone();
                            s[0] = env.call(
                                Static,
                                c"android/util/Log",
                                c"w",
                                c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)I",
                                Int,
                                0,
                                &[s[0].0, s[1].0, s[2].0],
                            )?;
                            s[0] = bits(0);
                            s[0] = local[0].clone();
                            s[1] = env.text16("系统未能安排任务，请检查后台运行限制。")?;
                            env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                            block = 106;
                        }
                        106 => {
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
            if (1..94).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 96;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Collector.setup(Lapp/kabewe/engine/Home;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_setup__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 20] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 11] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"length", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(60);
                    if s[0].i() > s[1].i() {
                        block = 9;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = env.text16(":")?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"contains", c"(Ljava/lang/CharSequence;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 14;
                        continue;
                    }
                    block = 9;
                }
                9 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("请检查筛选条件。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                14 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"discover", c"Lapp/kabewe/engine/Discover;", Object, s[0].p(), None)?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[0].p(), None)?;
                    local[3] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"period", c"I", Int, s[0].p(), None)?;
                    local[4] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"phone", c"Z", Bool, s[0].p(), None)?;
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"keys",
                        c"(Landroid/content/SharedPreferences;)Ljava/util/List;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = int(0);
                    s[2] = env.text16("")?;
                    env.call(Virtual, c"java/util/List", c"add", c"(ILjava/lang/Object;)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = int(2);
                    local[7] = s[0].clone();
                    s[0] = int(1);
                    local[8] = s[0].clone();
                    s[0] = int(4);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(0);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = int(2);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = int(0);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = int(1);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[9] = s[0].clone();
                    s[0] = int(3);
                    local[10] = s[0].clone();
                    s[0] = int(4);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(1);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = int(3);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = int(6);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = int(12);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[11] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"card",
                        c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[12] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[12].clone();
                    s[2] = local[0].clone();
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[5] = local[3].clone();
                    s[4] = env.at(Object, s[4].p(), s[5].i(), None)?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = env.text16("   ·   ")?;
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
                    s[4] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[4].p(), &[])?;
                    if s[4].i() == 0 {
                        block = 100;
                        continue;
                    }
                    s[4] = env.text16("不筛选")?;
                    block = 102;
                    continue;
                }
                100 => {
                    s[4] = local[1].clone();
                    block = 102;
                }
                102 => {
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = env.text16("\n沿用当前榜单条件，收集第一页。每个图源保留一个计划，保存会替换同源计划。")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[3] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[3].p(), &[])?;
                    s[4] = int(14);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[5].p(), None)?;
                    s[5] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[5].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    s[3] = int(-2);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[12].clone();
                    s[2] = env.text16("收集频率与每次上限")?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"section",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = int(1);
                    local[13] = s[0].clone();
                    block = 120;
                }
                120 => {
                    s[0] = local[13].clone();
                    s[1] = local[7].clone();
                    if s[0].i() > s[1].i() {
                        block = 216;
                        continue;
                    }
                    s[0] = local[13].clone();
                    s[1] = local[8].clone();
                    if s[0].i() != s[1].i() {
                        block = 129;
                        continue;
                    }
                    s[0] = local[10].clone();
                    block = 131;
                    continue;
                }
                129 => {
                    s[0] = int(4);
                    block = 131;
                }
                131 => {
                    local[14] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[12].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[15] = s[0].clone();
                    s[0] = local[14].clone();
                    s[0] = env.array(Object, s[0].i(), Some(c"android/widget/TextView"))?;
                    local[16] = s[0].clone();
                    s[0] = int(0);
                    local[17] = s[0].clone();
                    block = 142;
                }
                142 => {
                    s[0] = local[17].clone();
                    s[1] = local[14].clone();
                    if s[0].i() >= s[1].i() {
                        block = 207;
                        continue;
                    }
                    s[0] = local[13].clone();
                    local[18] = s[0].clone();
                    s[0] = local[17].clone();
                    local[19] = s[0].clone();
                    s[0] = local[16].clone();
                    s[1] = local[17].clone();
                    s[2] = local[0].clone();
                    s[3] = local[15].clone();
                    s[4] = local[13].clone();
                    s[5] = int(1);
                    if s[4].i() != s[5].i() {
                        block = 161;
                        continue;
                    }
                    s[4] = env.field(true, c"app/kabewe/engine/Collector", c"RATE", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[5] = local[17].clone();
                    s[4] = env.at(Object, s[4].p(), s[5].i(), None)?;
                    block = 172;
                    continue;
                }
                161 => {
                    s[4] = env.alloc(c"java/lang/StringBuilder")?;
                    s[5] = s[4].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[5].p(), &[])?;
                    s[5] = local[11].clone();
                    s[6] = local[17].clone();
                    s[5] = env.at(Int, s[5].p(), s[6].i(), None)?;
                    s[4] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[4].p(), &[s[5].0])?;
                    s[5] = env.text16(" 张")?;
                    s[4] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[4].p(),
                        &[s[5].0],
                    )?;
                    s[4] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[4].p(), &[])?;
                    block = 172;
                }
                172 => {
                    s[5] = local[9].clone();
                    s[6] = local[13].clone();
                    s[5] = env.at(Int, s[5].p(), s[6].i(), None)?;
                    s[6] = local[17].clone();
                    if s[5].i() != s[6].i() {
                        block = 180;
                        continue;
                    }
                    s[5] = int(1);
                    block = 182;
                    continue;
                }
                180 => {
                    s[5] = int(0);
                    block = 182;
                }
                182 => {
                    s[6] = local[9].clone();
                    s[7] = local[18].clone();
                    s[8] = local[19].clone();
                    s[9] = local[16].clone();
                    s[10] = local[0].clone();
                    s[6] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind0",
                        c"([III[Landroid/widget/TextView;Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[6].0, s[7].0, s[8].0, s[9].0, s[10].0],
                    )?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"button",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    env.at(Object, s[0].p(), s[1].i(), Some(s[2].0))?;
                    local[17] = int(local[17].i().wrapping_add(1));
                    s[0] = local[12].clone();
                    local[12] = s[0].clone();
                    s[0] = local[4].clone();
                    local[4] = s[0].clone();
                    s[0] = local[10].clone();
                    local[10] = s[0].clone();
                    s[0] = local[14].clone();
                    local[14] = s[0].clone();
                    s[0] = local[18].clone();
                    local[13] = s[0].clone();
                    s[0] = local[5].clone();
                    local[5] = s[0].clone();
                    s[0] = local[3].clone();
                    local[3] = s[0].clone();
                    block = 142;
                    continue;
                }
                207 => {
                    local[13] = int(local[13].i().wrapping_add(1));
                    s[0] = local[4].clone();
                    local[4] = s[0].clone();
                    s[0] = int(2);
                    local[7] = s[0].clone();
                    s[0] = int(1);
                    local[8] = s[0].clone();
                    block = 120;
                    continue;
                }
                216 => {
                    s[0] = local[12].clone();
                    local[14] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[14].clone();
                    s[2] = env.text16("仅非计费网络")?;
                    s[3] = int(0);
                    s[4] = env.call(Static, c"app/kabewe/engine/Collector", c"bind1", c"()Ljava/lang/Runnable;", Object, 0, &[])?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"button",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[15] = s[0].clone();
                    s[0] = local[15].clone();
                    s[1] = local[9].clone();
                    s[2] = local[15].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind2",
                        c"([ILandroid/widget/TextView;)Landroid/view/View$OnClickListener;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setOnClickListener",
                        c"(Landroid/view/View$OnClickListener;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[14].clone();
                    s[2] = env.text16("目标画册 · 点按切换")?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"section",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[14].clone();
                    s[2] = env.text16("仅图库")?;
                    s[3] = int(0);
                    s[4] = env.call(Static, c"app/kabewe/engine/Collector", c"bind3", c"()Ljava/lang/Runnable;", Object, 0, &[])?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"button",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[16] = s[0].clone();
                    s[0] = local[16].clone();
                    s[1] = local[9].clone();
                    s[2] = local[6].clone();
                    s[3] = local[16].clone();
                    s[4] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind4",
                        c"([ILjava/util/List;Landroid/widget/TextView;Lapp/kabewe/engine/Home;)Landroid/view/View$OnClickListener;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setOnClickListener",
                        c"(Landroid/view/View$OnClickListener;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[14].clone();
                    s[2] = local[0].clone();
                    s[3] = env.text16("系统可能因省电或网络延后执行。USB 辅助图源依赖电脑在线。")?;
                    s[4] = int(12);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[5].p(), None)?;
                    s[5] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[5].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    s[3] = int(-2);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[3].clone();
                    local[17] = s[0].clone();
                    s[0] = local[4].clone();
                    local[18] = s[0].clone();
                    s[0] = local[5].clone();
                    local[19] = s[0].clone();
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.text16("02  /  SCHEDULE")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"tag",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("定时收集")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setTitle",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[14].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setView",
                        c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("取消")?;
                    s[2] = bits(0);
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setNegativeButton",
                        c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("保存并启用")?;
                    s[2] = local[0].clone();
                    s[3] = local[17].clone();
                    s[4] = local[1].clone();
                    s[5] = local[18].clone();
                    s[6] = local[19].clone();
                    s[7] = local[6].clone();
                    s[8] = local[9].clone();
                    s[9] = local[11].clone();
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind5",
                        c"(Lapp/kabewe/engine/Home;ILjava/lang/String;IZLjava/util/List;[I[I)Landroid/content/DialogInterface$OnClickListener;",
                        Object,
                        0,
                        &[s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0, s[9].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setPositiveButton",
                        c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/Sheet$Builder", c"show", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.setupAction0([III[Landroid/widget/TextView;Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_setupAction0___3III_3Landroid_widget_TextView_2Lapp_kabewe_engine_Home_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: i32,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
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
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = int(0);
                    local[5] = s[0].clone();
                    block = 7;
                }
                7 => {
                    s[0] = local[5].clone();
                    s[1] = local[3].clone();
                    s[1] = env.length(s[1].p())?;
                    if s[0].i() >= s[1].i() {
                        block = 50;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[5].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    s[1] = local[4].clone();
                    s[2] = local[5].clone();
                    s[3] = local[2].clone();
                    if s[2].i() != s[3].i() {
                        block = 21;
                        continue;
                    }
                    s[2] = int(1);
                    block = 23;
                    continue;
                }
                21 => {
                    s[2] = int(0);
                    block = 23;
                }
                23 => {
                    s[3] = local[4].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"bgSurface2", c"I", Int, s[3].p(), None)?;
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"action",
                        c"(Lapp/kabewe/engine/Home;ZI)Landroid/graphics/drawable/Drawable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setBackground",
                        c"(Landroid/graphics/drawable/Drawable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[3].clone();
                    s[1] = local[5].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    local[6] = s[0].clone();
                    s[0] = local[4].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    local[7] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = local[5].clone();
                    s[2] = local[2].clone();
                    if s[1].i() != s[2].i() {
                        block = 43;
                        continue;
                    }
                    s[1] = local[7].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"accentOn", c"I", Int, s[1].p(), None)?;
                    block = 46;
                    continue;
                }
                43 => {
                    s[1] = local[7].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[1].p(), None)?;
                    block = 46;
                }
                46 => {
                    env.call(Virtual, c"android/widget/TextView", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    local[5] = int(local[5].i().wrapping_add(1));
                    block = 7;
                    continue;
                }
                50 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.setupAction1()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_setupAction1__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.setupAction2([ILandroid/widget/TextView;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_setupAction2___3ILandroid_widget_TextView_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> () {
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
                    s[0] = local[0].clone();
                    s[1] = int(3);
                    s[2] = local[0].clone();
                    s[3] = int(3);
                    s[2] = env.at(Int, s[2].p(), s[3].i(), None)?;
                    s[3] = int(1);
                    s[2] = bits((s[2].i() ^ s[3].i()) as u64);
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[2] = int(3);
                    s[1] = env.at(Int, s[1].p(), s[2].i(), None)?;
                    s[2] = int(1);
                    if s[1].i() != s[2].i() {
                        block = 17;
                        continue;
                    }
                    s[1] = env.text16("仅非计费网络")?;
                    block = 19;
                    continue;
                }
                17 => {
                    s[1] = env.text16("允许移动数据")?;
                    block = 19;
                }
                19 => {
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.setupAction3()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_setupAction3__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.setupAction4([ILjava/util/List;Landroid/widget/TextView;Lapp/kabewe/engine/Home;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_setupAction4___3ILjava_util_List_2Landroid_widget_TextView_2Lapp_kabewe_engine_Home_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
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
                    s[1] = int(0);
                    s[2] = local[0].clone();
                    s[3] = int(0);
                    s[2] = env.at(Int, s[2].p(), s[3].i(), None)?;
                    s[3] = int(1);
                    s[2] = bits(s[2].i().wrapping_add(s[3].i()) as u64);
                    s[3] = local[1].clone();
                    s[3] = env.call(Virtual, c"java/util/List", c"size", c"()I", Int, s[3].p(), &[])?;
                    if s[3].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[2] = bits(s[2].i().wrapping_rem(s[3].i()) as u64);
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = int(0);
                    s[1] = env.at(Int, s[1].p(), s[2].i(), None)?;
                    if s[1].i() != 0 {
                        block = 19;
                        continue;
                    }
                    s[1] = env.text16("仅图库")?;
                    block = 29;
                    continue;
                }
                19 => {
                    s[1] = local[3].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[1].p(), None)?;
                    s[2] = local[1].clone();
                    s[3] = local[0].clone();
                    s[4] = int(0);
                    s[3] = env.at(Int, s[3].p(), s[4].i(), None)?;
                    s[2] = env.call(Virtual, c"java/util/List", c"get", c"(I)Ljava/lang/Object;", Object, s[2].p(), &[s[3].0])?;
                    env.cast(s[2].p(), c"java/lang/String")?;
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    block = 29;
                }
                29 => {
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.tasks(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_tasks__Lapp_kabewe_engine_Home_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"card",
                        c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[1] = s[0].clone();
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.text16("定时收集")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setTitle",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setView",
                        c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("关闭")?;
                    s[2] = bits(0);
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setPositiveButton",
                        c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"create",
                        c"()Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = int(0);
                    local[3] = s[0].clone();
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    block = 21;
                }
                21 => {
                    s[0] = local[4].clone();
                    s[1] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[1] = env.length(s[1].p())?;
                    if s[0].i() >= s[1].i() {
                        block = 159;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = local[4].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"config",
                        c"(Landroid/content/SharedPreferences;I)Lorg/json/JSONObject;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = env.text16("source")?;
                    s[0] = env.call(Virtual, c"org/json/JSONObject", c"has", c"(Ljava/lang/String;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 156;
                        continue;
                    }
                    local[3] = int(local[3].i().wrapping_add(1));
                    s[0] = local[5].clone();
                    s[1] = env.text16("group")?;
                    s[0] = env.call(
                        Virtual,
                        c"org/json/JSONObject",
                        c"optString",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[4] = local[4].clone();
                    s[3] = env.at(Object, s[3].p(), s[4].i(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = env.text16(" · ")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = env.field(true, c"app/kabewe/engine/Collector", c"RATE", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[4] = local[5].clone();
                    s[5] = env.text16("rate")?;
                    s[4] = env.call(Virtual, c"org/json/JSONObject", c"optInt", c"(Ljava/lang/String;)I", Int, s[4].p(), &[s[5].0])?;
                    s[3] = env.at(Object, s[3].p(), s[4].i(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = env.text16(" · ")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = local[5].clone();
                    s[4] = env.text16("count")?;
                    s[3] = env.call(Virtual, c"org/json/JSONObject", c"optInt", c"(Ljava/lang/String;)I", Int, s[3].p(), &[s[4].0])?;
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[3] = env.text16(" 张")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"section",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[0].clone();
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = local[6].clone();
                    s[4] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[4].p(), &[])?;
                    if s[4].i() == 0 {
                        block = 79;
                        continue;
                    }
                    s[4] = env.text16("仅图库")?;
                    block = 84;
                    continue;
                }
                79 => {
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[4].p(), None)?;
                    s[5] = local[6].clone();
                    s[4] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[4].p(),
                        &[s[5].0],
                    )?;
                    block = 84;
                }
                84 => {
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = env.text16(" · ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[5].clone();
                    s[5] = env.text16("wifi")?;
                    s[4] = env.call(Virtual, c"org/json/JSONObject", c"optBoolean", c"(Ljava/lang/String;)Z", Bool, s[4].p(), &[s[5].0])?;
                    if s[4].i() == 0 {
                        block = 94;
                        continue;
                    }
                    s[4] = env.text16("非计费网络")?;
                    block = 96;
                    continue;
                }
                94 => {
                    s[4] = env.text16("任意网络")?;
                    block = 96;
                }
                96 => {
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = env.text16(" · ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[5].clone();
                    s[5] = env.text16("q")?;
                    s[4] = env.call(
                        Virtual,
                        c"org/json/JSONObject",
                        c"optString",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[4].p(),
                        &[s[5].0],
                    )?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = env.text16("\n")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[4].p(), None)?;
                    s[4] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[4].p(), None)?;
                    s[5] = env.alloc(c"java/lang/StringBuilder")?;
                    s[6] = s[5].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[6].p(), &[])?;
                    s[6] = env.text16("log:")?;
                    s[5] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[5].p(),
                        &[s[6].0],
                    )?;
                    s[6] = local[4].clone();
                    s[5] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[5].p(), &[s[6].0])?;
                    s[5] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[5].p(), &[])?;
                    s[6] = env.text16("等待系统调度")?;
                    s[4] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[4].p(),
                        &[s[5].0, s[6].0],
                    )?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[3] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[3].p(), &[])?;
                    s[4] = int(13);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[5].p(), None)?;
                    s[5] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[5].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    s[3] = int(-2);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[7] = s[0].clone();
                    s[0] = local[4].clone();
                    local[8] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[7].clone();
                    s[2] = env.text16("立即执行")?;
                    s[3] = int(0);
                    s[4] = local[2].clone();
                    s[5] = local[0].clone();
                    s[6] = local[8].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind6",
                        c"(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;I)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"button",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[4].clone();
                    local[9] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[7].clone();
                    s[2] = env.text16("停止计划")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[9].clone();
                    s[6] = local[2].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind7",
                        c"(Lapp/kabewe/engine/Home;ILapp/kabewe/engine/Sheet;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"button",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = bits(0);
                    block = 156;
                }
                156 => {
                    local[4] = int(local[4].i().wrapping_add(1));
                    block = 21;
                    continue;
                }
                159 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 173;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[0].clone();
                    s[3] = env.text16("暂无计划。在「发现」选择图源和条件后，点「定时」创建。")?;
                    s[4] = int(14);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[5].p(), None)?;
                    s[5] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[5].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    s[3] = int(-2);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    block = 173;
                }
                173 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.text16("前往发现")?;
                    s[3] = int(1);
                    s[4] = local[2].clone();
                    s[5] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind8",
                        c"(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0, s[5].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"button",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"show", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.tasksAction6()Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_tasksAction6__(env: Env, this: usize) -> u8 {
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
// Collector.refreshTasks(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_refreshTasks__Lapp_kabewe_engine_Home_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 7;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"isFinishing", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 9;
                        continue;
                    }
                    block = 7;
                }
                7 => {
                    return Ok(bits(0));
                }
                9 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    env.call(Static, c"app/kabewe/engine/Collector", c"tasks", c"(Lapp/kabewe/engine/Home;)V", Void, 0, &[s[0].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.collectNow(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_collectNow__Lapp_kabewe_engine_Sheet_2Lapp_kabewe_engine_Home_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
) -> () {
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
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[1].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] =
                        env.call(Static, c"app/kabewe/engine/Collector", c"bind9", c"()Lapp/kabewe/engine/Collector$Cancel;", Object, 0, &[])?;
                    s[3] = local[1].clone();
                    s[3] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind10",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[3].0],
                    )?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"execute",
                        c"(Lapp/kabewe/engine/Core;ILapp/kabewe/engine/Collector$Cancel;Ljava/lang/Runnable;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.cancelCollection(Lapp/kabewe/engine/Home;ILapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_cancelCollection__Lapp_kabewe_engine_Home_2ILapp_kabewe_engine_Sheet_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(Static, c"app/kabewe/engine/Collector", c"stop", c"(Lapp/kabewe/engine/Home;I)V", Void, 0, &[s[0].0, s[1].0])?;
                    s[0] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    env.call(Static, c"app/kabewe/engine/Collector", c"tasks", c"(Lapp/kabewe/engine/Home;)V", Void, 0, &[s[0].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.openDiscover(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_openDiscover__Lapp_kabewe_engine_Sheet_2Lapp_kabewe_engine_Home_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[1].clone();
                    s[1] = int(3);
                    env.call(Virtual, c"app/kabewe/engine/Home", c"go", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.execute(Lapp/kabewe/engine/Core;ILapp/kabewe/engine/Collector$Cancel;Ljava/lang/Runnable;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_execute__Lapp_kabewe_engine_Core_2ILapp_kabewe_engine_Collector_00024Cancel_2Ljava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;8]=core::array::from_fn(|_|bits(0));let mut s:[V;8]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=env.field(true,c"app/kabewe/engine/Collector",c"active",c"Ljava/util/Set;",Object,0,None)?;
s[1]=local[1].clone();
s[1]=env.call(Static,c"java/lang/Integer",c"valueOf",c"(I)Ljava/lang/Integer;",Object,0,&[s[1].0])?;
s[0]=env.call(Virtual,c"java/util/Set",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=9;continue;}
s[0]=local[3].clone();
env.call(Virtual,c"java/lang/Runnable",c"run",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},
9=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Core",c"p",c"Landroid/content/SharedPreferences;",Object,s[0].p(),None)?;
local[4]=s[0].clone();
s[0]=local[4].clone();
s[1]=local[1].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Collector",c"key",c"(I)Ljava/lang/String;",Object,0,&[s[1].0])?;
s[2]=env.text16("")?;
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
local[5]=s[0].clone();
s[0]=local[1].clone();
local[6]=s[0].clone();
s[0]=local[4].clone();
s[1]=local[1].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Collector",c"config",c"(Landroid/content/SharedPreferences;I)Lorg/json/JSONObject;",Object,0,&[s[0].0,s[1].0])?;
local[7]=s[0].clone();
s[0]=env.field(true,c"app/kabewe/engine/Core",c"NET",c"Ljava/util/concurrent/ExecutorService;",Object,0,None)?;
s[1]=local[5].clone();
s[2]=local[2].clone();
s[3]=local[4].clone();
s[4]=local[6].clone();
s[5]=local[7].clone();
s[6]=local[0].clone();
s[7]=local[3].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Collector",c"bind11",c"(Ljava/lang/String;Lapp/kabewe/engine/Collector$Cancel;Landroid/content/SharedPreferences;ILorg/json/JSONObject;Lapp/kabewe/engine/Core;Ljava/lang/Runnable;)Ljava/lang/Runnable;",Object,0,&[s[1].0,s[2].0,s[3].0,s[4].0,s[5].0,s[6].0,s[7].0])?;
env.call(Virtual,c"java/util/concurrent/ExecutorService",c"execute",c"(Ljava/lang/Runnable;)V",Void,s[0].p(),&[s[1].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Collector.runCollection(Ljava/lang/String;Lapp/kabewe/engine/Collector$Cancel;Landroid/content/SharedPreferences;ILorg/json/JSONObject;Lapp/kabewe/engine/Core;Ljava/lang/Runnable;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_runCollection__Ljava_lang_String_2Lapp_kabewe_engine_Collector_00024Cancel_2Landroid_content_SharedPreferences_2ILorg_json_JSONObject_2Lapp_kabewe_engine_Core_2Ljava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: i32,
    a4: usize,
    a5: usize,
    a6: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;26]=core::array::from_fn(|_|bits(0));let mut s:[V;6]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
local[4]=bits(a4 as u64);
local[5]=bits(a5 as u64);
local[6]=bits(a6 as u64);
let mut block=0usize;
loop {let run=(||->R{
loop{match block {
0=>{
s[0]=int(0);
local[7]=s[0].clone();
s[0]=int(0);
local[8]=s[0].clone();
s[0]=int(0);
local[9]=s[0].clone();
s[0]=env.text16("")?;
local[10]=s[0].clone();
s[0]=env.text16("查询图源")?;
local[11]=s[0].clone();
block=11;
},
11=>{
s[0]=local[2].clone();
s[1]=local[3].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Collector",c"key",c"(I)Ljava/lang/String;",Object,0,&[s[1].0])?;
s[2]=env.text16("")?;
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
local[12]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=28;continue;}
s[0]=local[1].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Collector$Cancel",c"stopped",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=28;continue;}
s[0]=local[0].clone();
s[1]=local[12].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=92;continue;}
block=28;
},
28=>{
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=83;continue;}
s[0]=local[1].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Collector$Cancel",c"stopped",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=83;continue;}
s[0]=local[0].clone();
s[1]=local[2].clone();
s[2]=local[3].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Collector",c"key",c"(I)Ljava/lang/String;",Object,0,&[s[2].0])?;
s[3]=env.text16("")?;
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=83;continue;}
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("MM-dd HH:mm")?;
s[2]=env.alloc(c"java/util/Date")?;
s[3]=s[2].clone();
env.call(Special,c"java/util/Date",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[1]=env.call(Static,c"android/text/format/DateFormat",c"format",c"(Ljava/lang/CharSequence;Ljava/util/Date;)Ljava/lang/CharSequence;",Object,0,&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/Object;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("  新增 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · 复用 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[8].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · 失败 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[9].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[10].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[13]=s[0].clone();
s[0]=local[2].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"edit",c"()Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("log:")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[3].clone();
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[2]=local[13].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putString",c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/content/SharedPreferences$Editor",c"apply",c"()V",Void,s[0].p(),&[])?;
block=83;
},
83=>{
s[0]=env.field(true,c"app/kabewe/engine/Collector",c"active",c"Ljava/util/Set;",Object,0,None)?;
s[1]=local[3].clone();
s[1]=env.call(Static,c"java/lang/Integer",c"valueOf",c"(I)Ljava/lang/Integer;",Object,0,&[s[1].0])?;
s[0]=env.call(Virtual,c"java/util/Set",c"remove",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
s[0]=local[6].clone();
env.call(Virtual,c"java/lang/Runnable",c"run",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},
92=>{
s[0]=local[2].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"edit",c"()Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("log:")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[3].clone();
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[2]=env.text16("正在收集…")?;
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putString",c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/content/SharedPreferences$Editor",c"apply",c"()V",Void,s[0].p(),&[])?;
s[0]=local[1].clone();
s[1]=local[0].clone();
s[2]=local[2].clone();
s[3]=local[3].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Collector",c"bind12",c"(Lapp/kabewe/engine/Collector$Cancel;Ljava/lang/String;Landroid/content/SharedPreferences;I)Ljava/util/function/BooleanSupplier;",Object,0,&[s[0].0,s[1].0,s[2].0,s[3].0])?;
local[13]=s[0].clone();
s[0]=local[13].clone();
s[1]=local[3].clone();
s[2]=local[4].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Collector",c"bind13",c"(ILorg/json/JSONObject;)Ljava/util/concurrent/Callable;",Object,0,&[s[1].0,s[2].0])?;
s[0]=env.call(Static,c"app/kabewe/engine/NetworkRetry",c"read",c"(Ljava/util/function/BooleanSupplier;Ljava/util/concurrent/Callable;)Ljava/lang/Object;",Object,0,&[s[0].0,s[1].0])?;
env.cast(s[0].p(),c"java/util/ArrayList")?;
local[14]=s[0].clone();
s[0]=local[4].clone();
s[1]=env.text16("count")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optInt",c"(Ljava/lang/String;)I",Int,s[0].p(),&[s[1].0])?;
local[15]=s[0].clone();
s[0]=local[14].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"iterator",c"()Ljava/util/Iterator;",Object,s[0].p(),&[])?;
local[16]=s[0].clone();
block=126;
},
126=>{
s[0]=local[16].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"hasNext",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=287;continue;}
s[0]=local[16].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"next",c"()Ljava/lang/Object;",Object,s[0].p(),&[])?;
env.cast(s[0].p(),c"app/kabewe/engine/Discover$Item")?;
local[17]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[2].clone();
s[2]=local[3].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Collector",c"key",c"(I)Ljava/lang/String;",Object,0,&[s[2].0])?;
s[3]=env.text16("")?;
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[1]=local[1].clone();
s[1]=env.call(Virtual,c"app/kabewe/engine/Collector$Cancel",c"stopped",c"()Z",Bool,s[1].p(),&[])?;
s[2]=local[7].clone();
s[3]=local[8].clone();
s[4]=local[9].clone();
s[5]=local[15].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Policy",c"collect",c"(ZZIIII)Z",Bool,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0])?;
if s[0].i()!=0{block=150;continue;}
block=287;continue;
},
150=>{
s[0]=env.text16("下载图片")?;
local[11]=s[0].clone();
block=153;
},
153=>{
s[0]=local[5].clone();
s[0]=env.field(false,c"app/kabewe/engine/Core",c"dir",c"Ljava/io/File;",Object,s[0].p(),None)?;
s[1]=local[13].clone();
s[2]=local[17].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Collector",c"bind14",c"(Lapp/kabewe/engine/Discover$Item;)Ljava/util/concurrent/Callable;",Object,0,&[s[2].0])?;
s[0]=env.call(Static,c"app/kabewe/engine/StagedImage",c"download",c"(Ljava/io/File;Ljava/util/function/BooleanSupplier;Ljava/util/concurrent/Callable;)Lapp/kabewe/engine/StagedImage;",Object,0,&[s[0].0,s[1].0,s[2].0])?;
local[18]=s[0].clone();
block=161;
},
161=>{
s[0]=env.text16("校验入库")?;
local[11]=s[0].clone();
s[0]=env.class(c"app/kabewe/engine/Core")?;
s[1]=s[0].clone();
local[19]=s[1].clone();
env.monitor(s[0].p(),true)?;
block=168;
},
168=>{
s[0]=local[1].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Collector$Cancel",c"stopped",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=180;continue;}
s[0]=local[0].clone();
s[1]=local[2].clone();
s[2]=local[3].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Collector",c"key",c"(I)Ljava/lang/String;",Object,0,&[s[2].0])?;
s[3]=env.text16("")?;
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=190;continue;}
block=180;
},
180=>{
s[0]=local[19].clone();
env.monitor(s[0].p(),false)?;
block=183;
},
183=>{
s[0]=local[18].clone();
if s[0].p()==0{block=188;continue;}
s[0]=local[18].clone();
env.call(Virtual,c"app/kabewe/engine/StagedImage",c"close",c"()V",Void,s[0].p(),&[])?;
block=188;
},
188=>{
block=287;continue;
},
190=>{
s[0]=local[5].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"all",c"()Ljava/util/BitSet;",Object,s[0].p(),&[])?;
s[0]=env.call(Virtual,c"java/util/BitSet",c"cardinality",c"()I",Int,s[0].p(),&[])?;
local[20]=s[0].clone();
s[0]=local[5].clone();
s[1]=local[18].clone();
s[2]=local[17].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover$Item",c"title",c"Ljava/lang/String;",Object,s[2].p(),None)?;
s[3]=int(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"commitImage",c"(Lapp/kabewe/engine/StagedImage;Ljava/lang/String;Z)I",Int,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
local[21]=s[0].clone();
s[0]=env.alloc(c"java/util/BitSet")?;
s[1]=s[0].clone();
env.call(Special,c"java/util/BitSet",c"<init>",c"()V",Void,s[1].p(),&[])?;
local[22]=s[0].clone();
s[0]=local[22].clone();
s[1]=local[21].clone();
env.call(Virtual,c"java/util/BitSet",c"set",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[5].clone();
s[1]=local[4].clone();
s[2]=env.text16("group")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[22].clone();
s[3]=int(1);
env.call(Static,c"app/kabewe/engine/Library",c"change",c"(Lapp/kabewe/engine/Core;Ljava/lang/String;Ljava/util/BitSet;Z)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0])?;
s[0]=local[2].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"edit",c"()Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("source")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[21].clone();
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[2]=env.field(true,c"app/kabewe/engine/Discover",c"SOURCES",c"[Ljava/lang/String;",Object,0,None)?;
s[3]=local[3].clone();
s[2]=env.at(Object,s[2].p(),s[3].i(),None)?;
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putString",c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/content/SharedPreferences$Editor",c"apply",c"()V",Void,s[0].p(),&[])?;
s[0]=local[5].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"all",c"()Ljava/util/BitSet;",Object,s[0].p(),&[])?;
s[0]=env.call(Virtual,c"java/util/BitSet",c"cardinality",c"()I",Int,s[0].p(),&[])?;
s[1]=local[20].clone();
if s[0].i()<=s[1].i(){block=238;continue;}
local[7]=int(local[7].i().wrapping_add(1));
block=240;continue;
},
238=>{
local[8]=int(local[8].i().wrapping_add(1));
block=240;
},
240=>{
s[0]=local[19].clone();
env.monitor(s[0].p(),false)?;
block=243;
},
243=>{
block=252;continue;
},
245=>{
local[23]=s[0].clone();
s[0]=local[19].clone();
env.monitor(s[0].p(),false)?;
block=249;
},
249=>{
s[0]=local[23].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
252=>{
s[0]=local[18].clone();
if s[0].p()==0{block=275;continue;}
s[0]=local[18].clone();
env.call(Virtual,c"app/kabewe/engine/StagedImage",c"close",c"()V",Void,s[0].p(),&[])?;
block=275;continue;
},
258=>{
local[19]=s[0].clone();
s[0]=local[18].clone();
if s[0].p()==0{block=272;continue;}
block=262;
},
262=>{
s[0]=local[18].clone();
env.call(Virtual,c"app/kabewe/engine/StagedImage",c"close",c"()V",Void,s[0].p(),&[])?;
block=265;
},
265=>{
block=272;continue;
},
267=>{
local[20]=s[0].clone();
s[0]=local[19].clone();
s[1]=local[20].clone();
env.call(Virtual,c"java/lang/Throwable",c"addSuppressed",c"(Ljava/lang/Throwable;)V",Void,s[0].p(),&[s[1].0])?;
block=272;
},
272=>{
s[0]=local[19].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
275=>{
block=285;continue;
},
277=>{
local[18]=s[0].clone();
local[9]=int(local[9].i().wrapping_add(1));
s[0]=local[3].clone();
s[1]=local[11].clone();
s[2]=local[18].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Collector",c"describeFailure",c"(ILjava/lang/String;Ljava/lang/Exception;)Ljava/lang/String;",Object,0,&[s[0].0,s[1].0,s[2].0])?;
local[10]=s[0].clone();
block=285;
},
285=>{
block=126;continue;
},
287=>{
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=342;continue;}
s[0]=local[1].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Collector$Cancel",c"stopped",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=342;continue;}
s[0]=local[0].clone();
s[1]=local[2].clone();
s[2]=local[3].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Collector",c"key",c"(I)Ljava/lang/String;",Object,0,&[s[2].0])?;
s[3]=env.text16("")?;
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=342;continue;}
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("MM-dd HH:mm")?;
s[2]=env.alloc(c"java/util/Date")?;
s[3]=s[2].clone();
env.call(Special,c"java/util/Date",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[1]=env.call(Static,c"android/text/format/DateFormat",c"format",c"(Ljava/lang/CharSequence;Ljava/util/Date;)Ljava/lang/CharSequence;",Object,0,&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/Object;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("  新增 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · 复用 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[8].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · 失败 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[9].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[10].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[12]=s[0].clone();
s[0]=local[2].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"edit",c"()Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("log:")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[3].clone();
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[2]=local[12].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putString",c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/content/SharedPreferences$Editor",c"apply",c"()V",Void,s[0].p(),&[])?;
block=342;
},
342=>{
s[0]=env.field(true,c"app/kabewe/engine/Collector",c"active",c"Ljava/util/Set;",Object,0,None)?;
s[1]=local[3].clone();
s[1]=env.call(Static,c"java/lang/Integer",c"valueOf",c"(I)Ljava/lang/Integer;",Object,0,&[s[1].0])?;
s[0]=env.call(Virtual,c"java/util/Set",c"remove",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
s[0]=local[6].clone();
env.call(Virtual,c"java/lang/Runnable",c"run",c"()V",Void,s[0].p(),&[])?;
block=490;continue;
},
351=>{
local[12]=s[0].clone();
local[9]=int(local[9].i().wrapping_add(1));
s[0]=local[3].clone();
s[1]=local[11].clone();
s[2]=local[12].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Collector",c"describeFailure",c"(ILjava/lang/String;Ljava/lang/Exception;)Ljava/lang/String;",Object,0,&[s[0].0,s[1].0,s[2].0])?;
local[10]=s[0].clone();
block=359;
},
359=>{
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=414;continue;}
s[0]=local[1].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Collector$Cancel",c"stopped",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=414;continue;}
s[0]=local[0].clone();
s[1]=local[2].clone();
s[2]=local[3].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Collector",c"key",c"(I)Ljava/lang/String;",Object,0,&[s[2].0])?;
s[3]=env.text16("")?;
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=414;continue;}
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("MM-dd HH:mm")?;
s[2]=env.alloc(c"java/util/Date")?;
s[3]=s[2].clone();
env.call(Special,c"java/util/Date",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[1]=env.call(Static,c"android/text/format/DateFormat",c"format",c"(Ljava/lang/CharSequence;Ljava/util/Date;)Ljava/lang/CharSequence;",Object,0,&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/Object;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("  新增 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · 复用 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[8].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · 失败 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[9].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[10].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[12]=s[0].clone();
s[0]=local[2].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"edit",c"()Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("log:")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[3].clone();
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[2]=local[12].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putString",c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/content/SharedPreferences$Editor",c"apply",c"()V",Void,s[0].p(),&[])?;
block=414;
},
414=>{
s[0]=env.field(true,c"app/kabewe/engine/Collector",c"active",c"Ljava/util/Set;",Object,0,None)?;
s[1]=local[3].clone();
s[1]=env.call(Static,c"java/lang/Integer",c"valueOf",c"(I)Ljava/lang/Integer;",Object,0,&[s[1].0])?;
s[0]=env.call(Virtual,c"java/util/Set",c"remove",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
s[0]=local[6].clone();
env.call(Virtual,c"java/lang/Runnable",c"run",c"()V",Void,s[0].p(),&[])?;
block=490;continue;
},
423=>{
local[24]=s[0].clone();
block=425;
},
425=>{
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=480;continue;}
s[0]=local[1].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Collector$Cancel",c"stopped",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=480;continue;}
s[0]=local[0].clone();
s[1]=local[2].clone();
s[2]=local[3].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Collector",c"key",c"(I)Ljava/lang/String;",Object,0,&[s[2].0])?;
s[3]=env.text16("")?;
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=480;continue;}
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("MM-dd HH:mm")?;
s[2]=env.alloc(c"java/util/Date")?;
s[3]=s[2].clone();
env.call(Special,c"java/util/Date",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[1]=env.call(Static,c"android/text/format/DateFormat",c"format",c"(Ljava/lang/CharSequence;Ljava/util/Date;)Ljava/lang/CharSequence;",Object,0,&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/Object;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("  新增 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · 复用 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[8].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · 失败 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[9].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[10].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[25]=s[0].clone();
s[0]=local[2].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"edit",c"()Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("log:")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[3].clone();
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[2]=local[25].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putString",c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/content/SharedPreferences$Editor",c"apply",c"()V",Void,s[0].p(),&[])?;
block=480;
},
480=>{
s[0]=env.field(true,c"app/kabewe/engine/Collector",c"active",c"Ljava/util/Set;",Object,0,None)?;
s[1]=local[3].clone();
s[1]=env.call(Static,c"java/lang/Integer",c"valueOf",c"(I)Ljava/lang/Integer;",Object,0,&[s[1].0])?;
s[0]=env.call(Virtual,c"java/util/Set",c"remove",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
s[0]=local[6].clone();
env.call(Virtual,c"java/lang/Runnable",c"run",c"()V",Void,s[0].p(),&[])?;
s[0]=local[24].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
490=>{
return Ok(bits(0));
},_=>unreachable!()}}
})();let ex=match run{Ok(v)=>return Ok(v),Err(v)=>v};
if (168..183).contains(&block){s[0]=ex;block=245;continue;}
if (190..243).contains(&block){s[0]=ex;block=245;continue;}
if (245..249).contains(&block){s[0]=ex;block=245;continue;}
if (161..183).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=258;continue;}
if (190..252).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=258;continue;}
if (262..265).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=267;continue;}
if (153..188).contains(&block)&&env.instance(ex.p(),c"java/lang/Exception")?{s[0]=ex;block=277;continue;}
if (190..275).contains(&block)&&env.instance(ex.p(),c"java/lang/Exception")?{s[0]=ex;block=277;continue;}
if (11..28).contains(&block)&&env.instance(ex.p(),c"java/lang/Exception")?{s[0]=ex;block=351;continue;}
if (92..287).contains(&block)&&env.instance(ex.p(),c"java/lang/Exception")?{s[0]=ex;block=351;continue;}
if (11..28).contains(&block){s[0]=ex;block=423;continue;}
if (92..287).contains(&block){s[0]=ex;block=423;continue;}
if (351..359).contains(&block){s[0]=ex;block=423;continue;}
if (423..425).contains(&block){s[0]=ex;block=423;continue;}
return Err(ex);}
})());
    ()
}
// Collector.describeFailure(ILjava/lang/String;Ljava/lang/Exception;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_describeFailure__ILjava_lang_String_2Ljava_lang_Exception_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[2].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Transport",
                        c"error",
                        c"(Ljava/lang/Exception;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = int(env.instance(s[0].p(), c"java/util/concurrent/CancellationException")? as i32);
                    if s[0].i() != 0 {
                        block = 32;
                        continue;
                    }
                    s[0] = env.text16("KabeweJob")?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("source=")?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = local[0].clone();
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" ")?;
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
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16(" ")?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = local[2].clone();
                    s[2] = env.call(Virtual, c"java/lang/Object", c"getClass", c"()Ljava/lang/Class;", Object, s[2].p(), &[])?;
                    s[2] = env.call(Virtual, c"java/lang/Class", c"getSimpleName", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16(" ")?;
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
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    s[0] =
                        env.call(Static, c"android/util/Log", c"w", c"(Ljava/lang/String;Ljava/lang/String;)I", Int, 0, &[s[0].0, s[1].0])?;
                    s[0] = bits(0);
                    block = 32;
                }
                32 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("失败 · ")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[3].clone();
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
// Collector.onStartJob(Landroid/app/job/JobParameters;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_onStartJob__Landroid_app_job_JobParameters_2(env: Env, this: usize, a0: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Collector", c"running", c"Ljava/util/Set;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/Set", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    s[0] = env.alloc(c"app/kabewe/engine/Core")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"app/kabewe/engine/Core", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"android/app/job/JobParameters", c"getJobId", c"()I", Int, s[1].p(), &[])?;
                    s[2] = bits(36410);
                    s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                    s[2] = local[0].clone();
                    s[3] = local[1].clone();
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind15",
                        c"(Lapp/kabewe/engine/Collector;Landroid/app/job/JobParameters;)Lapp/kabewe/engine/Collector$Cancel;",
                        Object,
                        0,
                        &[s[2].0, s[3].0],
                    )?;
                    s[3] = local[0].clone();
                    s[4] = local[1].clone();
                    s[3] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind16",
                        c"(Lapp/kabewe/engine/Collector;Landroid/app/job/JobParameters;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[3].0, s[4].0],
                    )?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"execute",
                        c"(Lapp/kabewe/engine/Core;ILapp/kabewe/engine/Collector$Cancel;Ljava/lang/Runnable;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = int(1);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Collector.wasCancelled(Landroid/app/job/JobParameters;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_wasCancelled__Landroid_app_job_JobParameters_2(env: Env, this: usize, a0: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Collector", c"running", c"Ljava/util/Set;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/Set", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = int(1);
                    block = 10;
                    continue;
                }
                8 => {
                    s[0] = int(0);
                    block = 10;
                }
                10 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Collector.finishIfRunning(Landroid/app/job/JobParameters;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_finishIfRunning__Landroid_app_job_JobParameters_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Collector", c"running", c"Ljava/util/Set;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/Set", c"remove", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = int(0);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Collector",
                        c"jobFinished",
                        c"(Landroid/app/job/JobParameters;Z)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    block = 10;
                }
                10 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.postCompletion(Landroid/app/job/JobParameters;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_postCompletion__Landroid_app_job_JobParameters_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/os/Handler")?;
                    s[1] = s[0].clone();
                    s[2] = env.call(Static, c"android/os/Looper", c"getMainLooper", c"()Landroid/os/Looper;", Object, 0, &[])?;
                    env.call(Special, c"android/os/Handler", c"<init>", c"(Landroid/os/Looper;)V", Void, s[1].p(), &[s[2].0])?;
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind17",
                        c"(Lapp/kabewe/engine/Collector;Landroid/app/job/JobParameters;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = env.call(Virtual, c"android/os/Handler", c"post", c"(Ljava/lang/Runnable;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.onStopJob(Landroid/app/job/JobParameters;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_onStopJob__Landroid_app_job_JobParameters_2(env: Env, this: usize, a0: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Collector", c"running", c"Ljava/util/Set;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/Set", c"remove", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    s[0] = int(0);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Collector.lambda$postCompletion$18(Landroid/app/job/JobParameters;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024postCompletion_0002418__Landroid_app_job_JobParameters_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Collector",
                        c"finishIfRunning",
                        c"(Landroid/app/job/JobParameters;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$onStartJob$17(Landroid/app/job/JobParameters;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024onStartJob_0002417__Landroid_app_job_JobParameters_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Collector",
                        c"postCompletion",
                        c"(Landroid/app/job/JobParameters;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$onStartJob$16(Landroid/app/job/JobParameters;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024onStartJob_0002416__Landroid_app_job_JobParameters_2(
    env: Env,
    this: usize,
    a0: usize,
) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Collector",
                        c"wasCancelled",
                        c"(Landroid/app/job/JobParameters;)Z",
                        Bool,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Collector.lambda$runCollection$15(Lapp/kabewe/engine/Discover$Item;)Ljava/io/InputStream;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024runCollection_0002415__Lapp_kabewe_engine_Discover_00024Item_2(
    env: Env,
    this: usize,
    a0: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover$Item", c"url", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Core",
                        c"openOnce",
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
// Collector.lambda$runCollection$14(ILorg/json/JSONObject;)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024runCollection_0002414__ILorg_json_JSONObject_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.text16("period")?;
                    s[1] = env.call(Virtual, c"org/json/JSONObject", c"optInt", c"(Ljava/lang/String;)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[1].clone();
                    s[3] = env.text16("phone")?;
                    s[2] = env.call(Virtual, c"org/json/JSONObject", c"optBoolean", c"(Ljava/lang/String;)Z", Bool, s[2].p(), &[s[3].0])?;
                    s[3] = local[1].clone();
                    s[4] = env.text16("q")?;
                    s[3] = env.call(
                        Virtual,
                        c"org/json/JSONObject",
                        c"optString",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = int(0);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Discover",
                        c"search",
                        c"(IIZLjava/lang/String;I)Ljava/util/ArrayList;",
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
// Collector.lambda$runCollection$13(Lapp/kabewe/engine/Collector$Cancel;Ljava/lang/String;Landroid/content/SharedPreferences;I)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024runCollection_0002413__Lapp_kabewe_engine_Collector_00024Cancel_2Ljava_lang_String_2Landroid_content_SharedPreferences_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: i32,
) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Collector$Cancel", c"stopped", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[2] = local[3].clone();
                    s[2] = env.call(Static, c"app/kabewe/engine/Collector", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[2].0])?;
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
                    if s[0].i() != 0 {
                        block = 15;
                        continue;
                    }
                    block = 12;
                }
                12 => {
                    s[0] = int(1);
                    block = 17;
                    continue;
                }
                15 => {
                    s[0] = int(0);
                    block = 17;
                }
                17 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Collector.lambda$execute$12(Ljava/lang/String;Lapp/kabewe/engine/Collector$Cancel;Landroid/content/SharedPreferences;ILorg/json/JSONObject;Lapp/kabewe/engine/Core;Ljava/lang/Runnable;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024execute_0002412__Ljava_lang_String_2Lapp_kabewe_engine_Collector_00024Cancel_2Landroid_content_SharedPreferences_2ILorg_json_JSONObject_2Lapp_kabewe_engine_Core_2Ljava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: i32,
    a4: usize,
    a5: usize,
    a6: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;7]=core::array::from_fn(|_|bits(0));let mut s:[V;7]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
local[4]=bits(a4 as u64);
local[5]=bits(a5 as u64);
local[6]=bits(a6 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[1]=local[1].clone();
s[2]=local[2].clone();
s[3]=local[3].clone();
s[4]=local[4].clone();
s[5]=local[5].clone();
s[6]=local[6].clone();
env.call(Static,c"app/kabewe/engine/Collector",c"runCollection",c"(Ljava/lang/String;Lapp/kabewe/engine/Collector$Cancel;Landroid/content/SharedPreferences;ILorg/json/JSONObject;Lapp/kabewe/engine/Core;Ljava/lang/Runnable;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0,s[6].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Collector.lambda$collectNow$11(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024collectNow_0002411__Lapp_kabewe_engine_Home_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"bind18",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"runOnUiThread", c"(Ljava/lang/Runnable;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$collectNow$10(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024collectNow_0002410__Lapp_kabewe_engine_Home_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Static, c"app/kabewe/engine/Collector", c"refreshTasks", c"(Lapp/kabewe/engine/Home;)V", Void, 0, &[s[0].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$collectNow$9()Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024collectNow_000249__(env: Env, this: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.call(Static, c"app/kabewe/engine/Collector", c"tasksAction6", c"()Z", Bool, 0, &[])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Collector.lambda$tasks$8(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024tasks_000248__Lapp_kabewe_engine_Sheet_2Lapp_kabewe_engine_Home_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"openDiscover",
                        c"(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$tasks$7(Lapp/kabewe/engine/Home;ILapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024tasks_000247__Lapp_kabewe_engine_Home_2ILapp_kabewe_engine_Sheet_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"cancelCollection",
                        c"(Lapp/kabewe/engine/Home;ILapp/kabewe/engine/Sheet;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$tasks$6(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024tasks_000246__Lapp_kabewe_engine_Sheet_2Lapp_kabewe_engine_Home_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"collectNow",
                        c"(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;I)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$setup$5(Lapp/kabewe/engine/Home;ILjava/lang/String;IZLjava/util/List;[I[ILandroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024setup_000245__Lapp_kabewe_engine_Home_2ILjava_lang_String_2IZLjava_util_List_2_3I_3ILandroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: i32,
    a4: u8,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
    a9: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 10] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        local[4] = bits(a4 as u64);
        local[5] = bits(a5 as u64);
        local[6] = bits(a6 as u64);
        local[7] = bits(a7 as u64);
        local[8] = bits(a8 as u64);
        local[9] = bits(a9 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[5] = local[5].clone();
                    s[6] = local[6].clone();
                    s[7] = int(0);
                    s[6] = env.at(Int, s[6].p(), s[7].i(), None)?;
                    s[5] = env.call(Virtual, c"java/util/List", c"get", c"(I)Ljava/lang/Object;", Object, s[5].p(), &[s[6].0])?;
                    env.cast(s[5].p(), c"java/lang/String")?;
                    s[6] = local[6].clone();
                    s[7] = int(1);
                    s[6] = env.at(Int, s[6].p(), s[7].i(), None)?;
                    s[7] = local[7].clone();
                    s[8] = local[6].clone();
                    s[9] = int(2);
                    s[8] = env.at(Int, s[8].p(), s[9].i(), None)?;
                    s[7] = env.at(Int, s[7].p(), s[8].i(), None)?;
                    s[8] = local[6].clone();
                    s[9] = int(3);
                    s[8] = env.at(Int, s[8].p(), s[9].i(), None)?;
                    s[9] = int(1);
                    if s[8].i() != s[9].i() {
                        block = 27;
                        continue;
                    }
                    s[8] = int(1);
                    block = 29;
                    continue;
                }
                27 => {
                    s[8] = int(0);
                    block = 29;
                }
                29 => {
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"schedule",
                        c"(Lapp/kabewe/engine/Home;ILjava/lang/String;IZLjava/lang/String;IIZ)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$setup$4([ILjava/util/List;Landroid/widget/TextView;Lapp/kabewe/engine/Home;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024setup_000244___3ILjava_util_List_2Landroid_widget_TextView_2Lapp_kabewe_engine_Home_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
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
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"setupAction4",
                        c"([ILjava/util/List;Landroid/widget/TextView;Lapp/kabewe/engine/Home;Landroid/view/View;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$setup$3()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024setup_000243__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    env.call(Static, c"app/kabewe/engine/Collector", c"setupAction3", c"()V", Void, 0, &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$setup$2([ILandroid/widget/TextView;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024setup_000242___3ILandroid_widget_TextView_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"setupAction2",
                        c"([ILandroid/widget/TextView;Landroid/view/View;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$setup$1()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024setup_000241__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    env.call(Static, c"app/kabewe/engine/Collector", c"setupAction1", c"()V", Void, 0, &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.lambda$setup$0([III[Landroid/widget/TextView;Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_lambda_00024setup_000240___3III_3Landroid_widget_TextView_2Lapp_kabewe_engine_Home_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: i32,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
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
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"setupAction0",
                        c"([III[Landroid/widget/TextView;Lapp/kabewe/engine/Home;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Collector.rustStatic()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Collector_rustStatic__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(3);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("每小时")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("每 6 小时")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("每天")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Collector", c"RATE", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = int(3);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(1);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = int(6);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = int(24);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Collector", c"HOURS", c"[I", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"java/util/HashSet")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/HashSet", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[0] = env.call(
                        Static,
                        c"java/util/Collections",
                        c"synchronizedSet",
                        c"(Ljava/util/Set;)Ljava/util/Set;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Collector", c"active", c"Ljava/util/Set;", Object, 0, Some(s[0].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
