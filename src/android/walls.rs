use super::jni::{Kind::*, Mode::*, *};
// Walls$Player$PowerModeReceiver.onReceive(Landroid/content/Context;Landroid/content/Intent;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_00024PowerModeReceiver_onReceive__Landroid_content_Context_2Landroid_content_Intent_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player$PowerModeReceiver",
                        c"this$1",
                        c"Lapp/kabewe/engine/Walls$Player;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"reset", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player$WallpaperGestures.onDown(Landroid/view/MotionEvent;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_00024WallpaperGestures_onDown__Landroid_view_MotionEvent_2(
    env: Env,
    this: usize,
    a0: usize,
) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(1);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Walls$Player$WallpaperGestures.onDoubleTap(Landroid/view/MotionEvent;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_00024WallpaperGestures_onDoubleTap__Landroid_view_MotionEvent_2(
    env: Env,
    this: usize,
    a0: usize,
) -> u8 {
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player$WallpaperGestures",
                        c"this$1",
                        c"Lapp/kabewe/engine/Walls$Player;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("tap")?;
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
                        block = 23;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player$WallpaperGestures",
                        c"this$1",
                        c"Lapp/kabewe/engine/Walls$Player;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = int(1);
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player$WallpaperGestures",
                        c"this$1",
                        c"Lapp/kabewe/engine/Walls$Player;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"portrait", c"()Z", Bool, s[2].p(), &[])?;
                    if s[2].i() != 0 {
                        block = 19;
                        continue;
                    }
                    s[2] = int(1);
                    block = 21;
                    continue;
                }
                19 => {
                    s[2] = int(0);
                    block = 21;
                }
                21 => {
                    env.call(Virtual, c"app/kabewe/engine/Core", c"step", c"(IZ)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    block = 23;
                }
                23 => {
                    s[0] = int(1);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Walls$Player.rustInit(Lapp/kabewe/engine/Walls;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_rustInit__Lapp_kabewe_engine_Walls_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 6usize;
        loop {
            match block {
                6 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/PortraitPan")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"app/kabewe/engine/PortraitPan", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = int(-1);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"lastSlot", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/os/Handler")?;
                    s[2] = s[1].clone();
                    s[3] = env.call(Static, c"android/os/Looper", c"getMainLooper", c"()Landroid/os/Looper;", Object, 0, &[])?;
                    env.call(Special, c"android/os/Handler", c"<init>", c"(Landroid/os/Looper;)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"main", c"Landroid/os/Handler;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/Core")?;
                    s[2] = s[1].clone();
                    s[3] = local[1].clone();
                    env.call(Special, c"app/kabewe/engine/Core", c"<init>", c"(Landroid/content/Context;)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/util/ArrayDeque")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/util/ArrayDeque", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"recent", c"Ljava/util/ArrayDeque;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(-1);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"slot", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Walls$Player",
                        c"bind0",
                        c"(Lapp/kabewe/engine/Walls$Player;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"frame", c"Ljava/lang/Runnable;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/view/GestureDetector")?;
                    s[2] = s[1].clone();
                    s[3] = local[1].clone();
                    s[4] = env.alloc(c"app/kabewe/engine/Walls$Player$WallpaperGestures")?;
                    s[5] = s[4].clone();
                    s[6] = local[0].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Walls$Player$WallpaperGestures",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Walls$Player;)V",
                        Void,
                        s[5].p(),
                        &[s[6].0],
                    )?;
                    env.call(
                        Special,
                        c"android/view/GestureDetector",
                        c"<init>",
                        c"(Landroid/content/Context;Landroid/view/GestureDetector$OnGestureListener;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"gesture",
                        c"Landroid/view/GestureDetector;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/Walls$Player$PowerModeReceiver")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Walls$Player$PowerModeReceiver",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Walls$Player;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"power",
                        c"Landroid/content/BroadcastReceiver;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = int(-1);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"recorded", c"I", Int, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.dump(Ljava/lang/String;Ljava/io/FileDescriptor;Ljava/io/PrintWriter;[Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_dump__Ljava_lang_String_2Ljava_io_FileDescriptor_2Ljava_io_PrintWriter_2_3Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        local[4] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = local[0].clone();
                            s[1] = local[1].clone();
                            s[2] = local[2].clone();
                            s[3] = local[3].clone();
                            s[4] = local[4].clone();
                            env.call(
                                Special,
                                c"android/service/wallpaper/WallpaperService$Engine",
                                c"dump",
                                c"(Ljava/lang/String;Ljava/io/FileDescriptor;Ljava/io/PrintWriter;[Ljava/lang/String;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0, s[2].0, s[3].0, s[4].0],
                            )?;
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"recent",
                                c"Ljava/util/ArrayDeque;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[1] = s[0].clone();
                            local[5] = s[1].clone();
                            env.monitor(s[0].p(), true)?;
                            block = 12;
                        }
                        12 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"recent",
                                c"Ljava/util/ArrayDeque;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[0] = env.call(Virtual, c"java/util/ArrayDeque", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                            local[6] = s[0].clone();
                            block = 17;
                        }
                        17 => {
                            s[0] = local[6].clone();
                            s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 34;
                                continue;
                            }
                            s[0] = local[3].clone();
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
                            s[2] = local[6].clone();
                            s[2] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[2].p(), &[])?;
                            env.cast(s[2].p(), c"java/lang/String")?;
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
                            env.call(Virtual, c"java/io/PrintWriter", c"println", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                            block = 17;
                            continue;
                        }
                        34 => {
                            s[0] = local[5].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 37;
                        }
                        37 => {
                            block = 46;
                            continue;
                        }
                        39 => {
                            local[7] = s[0].clone();
                            s[0] = local[5].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 43;
                        }
                        43 => {
                            s[0] = local[7].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        46 => {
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
            if (12..37).contains(&block) {
                s[0] = ex;
                block = 39;
                continue;
            }
            if (39..43).contains(&block) {
                s[0] = ex;
                block = 39;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Walls$Player.onCreate(Landroid/view/SurfaceHolder;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_onCreate__Landroid_view_SurfaceHolder_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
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
                    s[1] = local[1].clone();
                    env.call(
                        Special,
                        c"android/service/wallpaper/WallpaperService$Engine",
                        c"onCreate",
                        c"(Landroid/view/SurfaceHolder;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Walls$Player", c"this$0", c"Lapp/kabewe/engine/Walls;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"power",
                        c"Landroid/content/BroadcastReceiver;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.alloc(c"android/content/IntentFilter")?;
                    s[3] = s[2].clone();
                    s[4] = env.text16("android.os.action.POWER_SAVE_MODE_CHANGED")?;
                    env.call(Special, c"android/content/IntentFilter", c"<init>", c"(Ljava/lang/String;)V", Void, s[3].p(), &[s[4].0])?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Walls",
                        c"registerReceiver",
                        c"(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"registerOnSharedPreferenceChangeListener",
                        c"(Landroid/content/SharedPreferences$OnSharedPreferenceChangeListener;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"pan", c"()Z", Bool, s[1].p(), &[])?;
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"setOffsetNotificationsEnabled", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"setTouchEventsEnabled", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.onSharedPreferenceChanged(Landroid/content/SharedPreferences;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_onSharedPreferenceChanged__Landroid_content_SharedPreferences_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.text16("portraitPan")?;
                    s[1] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"pan", c"()Z", Bool, s[1].p(), &[])?;
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"setOffsetNotificationsEnabled", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"reset", c"()V", Void, s[0].p(), &[])?;
                    block = 12;
                }
                12 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = bits(0);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"last", c"Landroid/graphics/Bitmap;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"reset", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.pan()Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_pan__(env: Env, this: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("portraitPan")?;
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
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Walls$Player.portrait()Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_portrait__(env: Env, this: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Walls$Player", c"this$0", c"Lapp/kabewe/engine/Walls;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Walls",
                        c"getResources",
                        c"()Landroid/content/res/Resources;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/res/Resources",
                        c"getConfiguration",
                        c"()Landroid/content/res/Configuration;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[0] = env.field(false, c"android/content/res/Configuration", c"orientation", c"I", Int, s[0].p(), None)?;
                    s[1] = int(1);
                    if s[0].i() != s[1].i() {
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
// Walls$Player.redrawPan()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_redrawPan__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"shown", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 31;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 31;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Walls$Player", c"image", c"Landroid/graphics/Bitmap;", Object, s[0].p(), None)?;
                    if s[0].p() == 0 {
                        block = 31;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Walls$Player", c"image", c"Landroid/graphics/Bitmap;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getWidth", c"()I", Int, s[0].p(), &[])?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Walls$Player", c"image", c"Landroid/graphics/Bitmap;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"android/graphics/Bitmap", c"getHeight", c"()I", Int, s[1].p(), &[])?;
                    if s[0].i() <= s[1].i() {
                        block = 31;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"portrait", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 31;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"main", c"Landroid/os/Handler;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"frame", c"Ljava/lang/Runnable;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"android/os/Handler", c"removeCallbacks", c"(Ljava/lang/Runnable;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"main", c"Landroid/os/Handler;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"frame", c"Ljava/lang/Runnable;", Object, s[1].p(), None)?;
                    s[0] = env.call(Virtual, c"android/os/Handler", c"post", c"(Ljava/lang/Runnable;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 31;
                }
                31 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.onOffsetsChanged(FFFFII)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_onOffsetsChanged__FFFFII(
    env: Env,
    this: usize,
    a0: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    a4: i32,
    a5: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = float(a0);
        local[2] = float(a1);
        local[3] = float(a2);
        local[4] = float(a3);
        local[5] = bits(a4 as u64);
        local[6] = bits(a5 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"pan", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"portrait", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"offset", c"(F)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"redrawPan", c"()V", Void, s[0].p(), &[])?;
                    block = 14;
                }
                14 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.onTouchEvent(Landroid/view/MotionEvent;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_onTouchEvent__Landroid_view_MotionEvent_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"gesture",
                        c"Landroid/view/GestureDetector;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/view/GestureDetector",
                        c"onTouchEvent",
                        c"(Landroid/view/MotionEvent;)Z",
                        Bool,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"pan", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 16;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"portrait", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 16;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/view/MotionEvent", c"getPointerCount", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(1);
                    if s[0].i() == s[1].i() {
                        block = 21;
                        continue;
                    }
                    block = 16;
                }
                16 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"end", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                21 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/view/MotionEvent", c"getActionMasked", c"()I", Int, s[0].p(), &[])?;
                    block = match s[0].i() {
                        0 => 25,
                        2 => 34,
                        _ => 50,
                    };
                    continue;
                }
                25 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"android/view/MotionEvent", c"getX", c"()F", Float, s[1].p(), &[])?;
                    s[2] = local[1].clone();
                    s[2] = env.call(Virtual, c"android/view/MotionEvent", c"getY", c"()F", Float, s[2].p(), &[])?;
                    env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"down", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    block = 54;
                    continue;
                }
                34 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"android/view/MotionEvent", c"getX", c"()F", Float, s[1].p(), &[])?;
                    s[2] = local[1].clone();
                    s[2] = env.call(Virtual, c"android/view/MotionEvent", c"getY", c"()F", Float, s[2].p(), &[])?;
                    s[3] = local[0].clone();
                    s[3] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Walls$Player",
                        c"getSurfaceHolder",
                        c"()Landroid/view/SurfaceHolder;",
                        Object,
                        s[3].p(),
                        &[],
                    )?;
                    s[3] = env.call(
                        Virtual,
                        c"android/view/SurfaceHolder",
                        c"getSurfaceFrame",
                        c"()Landroid/graphics/Rect;",
                        Object,
                        s[3].p(),
                        &[],
                    )?;
                    s[3] = env.call(Virtual, c"android/graphics/Rect", c"width", c"()I", Int, s[3].p(), &[])?;
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"move", c"(FFI)Z", Bool, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    if s[0].i() == 0 {
                        block = 54;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"redrawPan", c"()V", Void, s[0].p(), &[])?;
                    block = 54;
                    continue;
                }
                50 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"end", c"()V", Void, s[0].p(), &[])?;
                    block = 54;
                }
                54 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.onVisibilityChanged(Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_onVisibilityChanged__Z(env: Env, this: usize, a0: u8) -> () {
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
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"shown", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    if s[0].i() != 0 {
                        block = 9;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"end", c"()V", Void, s[0].p(), &[])?;
                    block = 9;
                }
                9 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"reset", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[1].clone();
                    if s[0].i() != 0 {
                        block = 21;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("trim")?;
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
                    if s[0].i() != 0 {
                        block = 23;
                        continue;
                    }
                    block = 21;
                }
                21 => {
                    return Ok(bits(0));
                }
                23 => {
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                    env.call(Virtual, c"android/util/LruCache", c"evictAll", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.fps()I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_fps__(env: Env, this: usize) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("fps")?;
                    s[2] = int(12);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getInt",
                        c"(Ljava/lang/String;I)I",
                        Int,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = env.text16("savePower")?;
                    s[3] = int(1);
                    s[1] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getBoolean",
                        c"(Ljava/lang/String;Z)Z",
                        Bool,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    s[2] = local[0].clone();
                    s[2] =
                        env.field(false, c"app/kabewe/engine/Walls$Player", c"this$0", c"Lapp/kabewe/engine/Walls;", Object, s[2].p(), None)?;
                    s[3] = env.text16("power")?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Walls",
                        c"getSystemService",
                        c"(Ljava/lang/String;)Ljava/lang/Object;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    env.cast(s[2].p(), c"android/os/PowerManager")?;
                    s[2] = env.call(Virtual, c"android/os/PowerManager", c"isPowerSaveMode", c"()Z", Bool, s[2].p(), &[])?;
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"fps", c"(IZZ)I", Int, 0, &[s[0].0, s[1].0, s[2].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Walls$Player.onSurfaceChanged(Landroid/view/SurfaceHolder;III)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_onSurfaceChanged__Landroid_view_SurfaceHolder_2III(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: i32,
    a3: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        local[4] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"scroll",
                        c"Lapp/kabewe/engine/PortraitPan;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"reset", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"reset", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.onSurfaceDestroyed(Landroid/view/SurfaceHolder;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_onSurfaceDestroyed__Landroid_view_SurfaceHolder_2(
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
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"reset", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(
                        Special,
                        c"android/service/wallpaper/WallpaperService$Engine",
                        c"onSurfaceDestroyed",
                        c"(Landroid/view/SurfaceHolder;)V",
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
// Walls$Player.onDestroy()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_onDestroy__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Walls$Player", c"this$0", c"Lapp/kabewe/engine/Walls;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"power",
                        c"Landroid/content/BroadcastReceiver;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Walls",
                        c"unregisterReceiver",
                        c"(Landroid/content/BroadcastReceiver;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"reset", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"unregisterOnSharedPreferenceChangeListener",
                        c"(Landroid/content/SharedPreferences$OnSharedPreferenceChangeListener;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    env.call(Special, c"android/service/wallpaper/WallpaperService$Engine", c"onDestroy", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.reset()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_reset__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"surfaceFailures", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"shown", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 14;
                        continue;
                    }
                    block = 10;
                }
                10 => {
                    s[0] = local[0].clone();
                    s[1] = bits(0);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"last", c"Landroid/graphics/Bitmap;", Object, s[0].p(), Some(s[1].0))?;
                    block = 14;
                }
                14 => {
                    s[0] = local[0].clone();
                    s[1] = s[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"generation", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"generation", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(-1);
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"slot", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = bits(0);
                    env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"image",
                        c"Landroid/graphics/Bitmap;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"main", c"Landroid/os/Handler;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"frame", c"Ljava/lang/Runnable;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"android/os/Handler", c"removeCallbacks", c"(Ljava/lang/Runnable;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 44;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"shown", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 44;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"main", c"Landroid/os/Handler;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"frame", c"Ljava/lang/Runnable;", Object, s[1].p(), None)?;
                    s[0] = env.call(Virtual, c"android/os/Handler", c"post", c"(Ljava/lang/Runnable;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 44;
                }
                44 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.render()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_render__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 16] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 10] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[0].p(), None)?;
                            if s[0].i() == 0 {
                                block = 7;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"shown", c"Z", Bool, s[0].p(), None)?;
                            if s[0].i() != 0 {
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
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"portrait", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() != 0 {
                                block = 15;
                                continue;
                            }
                            s[0] = int(1);
                            block = 17;
                            continue;
                        }
                        15 => {
                            s[0] = int(0);
                            block = 17;
                        }
                        17 => {
                            local[1] = s[0].clone();
                            s[0] = env.call(Static, c"android/os/SystemClock", c"elapsedRealtime", c"()J", Long, 0, &[])?;
                            local[2] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"core",
                                c"Lapp/kabewe/engine/Core;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[1] = local[1].clone();
                            s[2] = env.call(Static, c"java/lang/System", c"currentTimeMillis", c"()J", Long, 0, &[])?;
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"schedule", c"(ZJ)J", Long, s[0].p(), &[s[1].0, s[2].0])?;
                            local[4] = s[0].clone();
                            s[0] = local[4].clone();
                            s[1] = int(32);
                            s[0] = bits((s[0].0 as u64).wrapping_shr(s[1].i() as u32) as u64);
                            s[0] = int(s[0].l() as i32);
                            local[6] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"shown", c"Z", Bool, s[1].p(), None)?;
                            s[2] = local[0].clone();
                            s[2] = env.field(false, c"app/kabewe/engine/Walls$Player", c"slot", c"I", Int, s[2].p(), None)?;
                            s[3] = local[6].clone();
                            s[4] = local[0].clone();
                            s[4] = env.field(false, c"app/kabewe/engine/Walls$Player", c"lastSlot", c"I", Int, s[4].p(), None)?;
                            s[5] = local[0].clone();
                            s[5] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"last",
                                c"Landroid/graphics/Bitmap;",
                                Object,
                                s[5].p(),
                                None,
                            )?;
                            if s[5].p() == 0 {
                                block = 46;
                                continue;
                            }
                            s[5] = int(1);
                            block = 48;
                            continue;
                        }
                        46 => {
                            s[5] = int(0);
                            block = 48;
                        }
                        48 => {
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"frame",
                                c"(ZZIIIZ)I",
                                Int,
                                0,
                                &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                            )?;
                            local[7] = s[0].clone();
                            s[0] = local[7].clone();
                            if s[0].i() != 0 {
                                block = 54;
                                continue;
                            }
                            return Ok(bits(0));
                        }
                        54 => {
                            s[0] = local[7].clone();
                            s[1] = int(1);
                            if s[0].i() == s[1].i() {
                                block = 97;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[1] = int(0);
                            env.field(false, c"app/kabewe/engine/Walls$Player", c"surfaceFailures", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[1] = local[6].clone();
                            env.field(false, c"app/kabewe/engine/Walls$Player", c"slot", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[1] = bits(0);
                            env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"image",
                                c"Landroid/graphics/Bitmap;",
                                Object,
                                s[0].p(),
                                Some(s[1].0),
                            )?;
                            s[0] = local[0].clone();
                            s[1] = env.call(Static, c"android/os/SystemClock", c"elapsedRealtime", c"()J", Long, 0, &[])?;
                            env.field(false, c"app/kabewe/engine/Walls$Player", c"begin", c"J", Long, s[0].p(), Some(s[1].0))?;
                            s[0] = local[7].clone();
                            s[1] = int(2);
                            if s[0].i() != s[1].i() {
                                block = 78;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[1] = local[0].clone();
                            s[1] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"last",
                                c"Landroid/graphics/Bitmap;",
                                Object,
                                s[1].p(),
                                None,
                            )?;
                            env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"image",
                                c"Landroid/graphics/Bitmap;",
                                Object,
                                s[0].p(),
                                Some(s[1].0),
                            )?;
                            block = 97;
                            continue;
                        }
                        78 => {
                            s[0] = local[7].clone();
                            s[1] = int(3);
                            if s[0].i() != s[1].i() {
                                block = 97;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"generation", c"I", Int, s[0].p(), None)?;
                            s[1] = int(1);
                            s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                            local[8] = s[0].clone();
                            s[0] = local[0].clone();
                            s[1] = local[8].clone();
                            env.field(false, c"app/kabewe/engine/Walls$Player", c"generation", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] =
                                env.field(true, c"app/kabewe/engine/Core", c"IO", c"Ljava/util/concurrent/ExecutorService;", Object, 0, None)?;
                            s[1] = local[0].clone();
                            s[2] = local[6].clone();
                            s[3] = local[8].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Walls$Player",
                                c"bind1",
                                c"(Lapp/kabewe/engine/Walls$Player;II)Ljava/lang/Runnable;",
                                Object,
                                0,
                                &[s[1].0, s[2].0, s[3].0],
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
                            return Ok(bits(0));
                        }
                        97 => {
                            s[0] = local[0].clone();
                            s[0] = env.call(
                                Virtual,
                                c"app/kabewe/engine/Walls$Player",
                                c"getSurfaceHolder",
                                c"()Landroid/view/SurfaceHolder;",
                                Object,
                                s[0].p(),
                                &[],
                            )?;
                            local[8] = s[0].clone();
                            s[0] = int(0);
                            local[9] = s[0].clone();
                            block = 103;
                        }
                        103 => {
                            s[0] = local[8].clone();
                            s[0] = env.call(
                                Virtual,
                                c"android/view/SurfaceHolder",
                                c"lockHardwareCanvas",
                                c"()Landroid/graphics/Canvas;",
                                Object,
                                s[0].p(),
                                &[],
                            )?;
                            local[10] = s[0].clone();
                            s[0] = local[10].clone();
                            if s[0].p() == 0 {
                                block = 169;
                                continue;
                            }
                            block = 109;
                        }
                        109 => {
                            s[0] = local[6].clone();
                            s[1] = int(3);
                            if s[0].i() < s[1].i() {
                                block = 116;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"image",
                                c"Landroid/graphics/Bitmap;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            if s[0].p() != 0 {
                                block = 131;
                                continue;
                            }
                            block = 116;
                        }
                        116 => {
                            s[0] = local[10].clone();
                            s[1] = local[6].clone();
                            s[2] = local[0].clone();
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"image",
                                c"Landroid/graphics/Bitmap;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            s[3] = local[0].clone();
                            s[3] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"fps", c"()I", Int, s[3].p(), &[])?;
                            if s[3].i() != 0 {
                                block = 126;
                                continue;
                            }
                            s[3] = int(0);
                            block = 128;
                            continue;
                        }
                        126 => {
                            s[3] = env.call(Static, c"android/os/SystemClock", c"uptimeMillis", c"()J", Long, 0, &[])?;
                            block = 128;
                        }
                        128 => {
                            env.call(
                                Static,
                                c"app/kabewe/engine/Walls",
                                c"draw",
                                c"(Landroid/graphics/Canvas;ILandroid/graphics/Bitmap;J)V",
                                Void,
                                0,
                                &[s[0].0, s[1].0, s[2].0, s[3].0],
                            )?;
                            block = 153;
                            continue;
                        }
                        131 => {
                            s[0] = env.alloc(c"app/kabewe/engine/DisplayFit")?;
                            s[1] = s[0].clone();
                            s[2] = local[0].clone();
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"core",
                                c"Lapp/kabewe/engine/Core;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            s[3] = local[6].clone();
                            s[4] = local[1].clone();
                            env.call(
                                Special,
                                c"app/kabewe/engine/DisplayFit",
                                c"<init>",
                                c"(Landroid/content/SharedPreferences;IZ)V",
                                Void,
                                s[1].p(),
                                &[s[2].0, s[3].0, s[4].0],
                            )?;
                            s[1] = local[10].clone();
                            s[2] = local[0].clone();
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"image",
                                c"Landroid/graphics/Bitmap;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            s[3] = local[10].clone();
                            s[3] = env.call(Virtual, c"android/graphics/Canvas", c"getWidth", c"()I", Int, s[3].p(), &[])?;
                            s[3] = float(s[3].i() as f32);
                            s[4] = local[10].clone();
                            s[4] = env.call(Virtual, c"android/graphics/Canvas", c"getHeight", c"()I", Int, s[4].p(), &[])?;
                            s[4] = float(s[4].i() as f32);
                            s[5] = local[0].clone();
                            s[5] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"scroll",
                                c"Lapp/kabewe/engine/PortraitPan;",
                                Object,
                                s[5].p(),
                                None,
                            )?;
                            s[5] = env.call(Virtual, c"app/kabewe/engine/PortraitPan", c"page", c"()F", Float, s[5].p(), &[])?;
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/DisplayFit",
                                c"paint",
                                c"(Landroid/graphics/Canvas;Landroid/graphics/Bitmap;FFF)V",
                                Void,
                                s[0].p(),
                                &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                            )?;
                            block = 153;
                        }
                        153 => {
                            s[0] = local[8].clone();
                            s[1] = local[10].clone();
                            env.call(
                                Virtual,
                                c"android/view/SurfaceHolder",
                                c"unlockCanvasAndPost",
                                c"(Landroid/graphics/Canvas;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 166;
                            continue;
                        }
                        158 => {
                            local[11] = s[0].clone();
                            block = 160;
                        }
                        160 => {
                            s[0] = local[8].clone();
                            s[1] = local[10].clone();
                            env.call(
                                Virtual,
                                c"android/view/SurfaceHolder",
                                c"unlockCanvasAndPost",
                                c"(Landroid/graphics/Canvas;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            s[0] = local[11].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        166 => {
                            s[0] = int(1);
                            local[9] = s[0].clone();
                            block = 169;
                        }
                        169 => {
                            block = 186;
                            continue;
                        }
                        171 => {
                            local[10] = s[0].clone();
                            s[0] = env.text16("Kabewe")?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("Wallpaper frame failed: ")?;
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
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(
                                Static,
                                c"android/util/Log",
                                c"w",
                                c"(Ljava/lang/String;Ljava/lang/String;)I",
                                Int,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            s[0] = bits(0);
                            block = 186;
                        }
                        186 => {
                            s[0] = local[6].clone();
                            s[1] = int(3);
                            if s[0].i() < s[1].i() {
                                block = 302;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"recorded", c"I", Int, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"generation", c"I", Int, s[1].p(), None)?;
                            if s[0].i() != s[1].i() {
                                block = 200;
                                continue;
                            }
                            s[0] = local[9].clone();
                            if s[0].i() == 0 {
                                block = 200;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"surfaceFailures", c"I", Int, s[0].p(), None)?;
                            if s[0].i() <= 0 {
                                block = 302;
                                continue;
                            }
                            block = 200;
                        }
                        200 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"recent",
                                c"Ljava/util/ArrayDeque;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[1] = s[0].clone();
                            local[10] = s[1].clone();
                            env.monitor(s[0].p(), true)?;
                            block = 206;
                        }
                        206 => {
                            s[0] = local[0].clone();
                            s[1] = local[0].clone();
                            s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"generation", c"I", Int, s[1].p(), None)?;
                            env.field(false, c"app/kabewe/engine/Walls$Player", c"recorded", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"recent",
                                c"Ljava/util/ArrayDeque;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[0] = env.call(Virtual, c"java/util/ArrayDeque", c"size", c"()I", Int, s[0].p(), &[])?;
                            s[1] = int(600);
                            if s[0].i() < s[1].i() {
                                block = 220;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"recent",
                                c"Ljava/util/ArrayDeque;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[0] =
                                env.call(Virtual, c"java/util/ArrayDeque", c"removeFirst", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                            s[0] = bits(0);
                            block = 220;
                        }
                        220 => {
                            s[0] = env.call(Static, c"android/os/SystemClock", c"elapsedRealtime", c"()J", Long, 0, &[])?;
                            local[11] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"recent",
                                c"Ljava/util/ArrayDeque;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("KabePerf t=")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[11].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(J)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" slot=")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[6].clone();
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" size=")?;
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
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"core",
                                c"Lapp/kabewe/engine/Core;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            s[3] = local[1].clone();
                            s[2] = env.call(
                                Virtual,
                                c"app/kabewe/engine/Core",
                                c"order",
                                c"(Z)Ljava/util/ArrayList;",
                                Object,
                                s[2].p(),
                                &[s[3].0],
                            )?;
                            s[2] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[2].p(), &[])?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" ok=")?;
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
                            if s[2].i() == 0 {
                                block = 253;
                                continue;
                            }
                            s[2] = local[0].clone();
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"image",
                                c"Landroid/graphics/Bitmap;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            if s[2].p() == 0 {
                                block = 253;
                                continue;
                            }
                            s[2] = int(1);
                            block = 255;
                            continue;
                        }
                        253 => {
                            s[2] = int(0);
                            block = 255;
                        }
                        255 => {
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Z)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" ms=")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = local[11].clone();
                            s[3] = local[0].clone();
                            s[3] = env.field(false, c"app/kabewe/engine/Walls$Player", c"begin", c"J", Long, s[3].p(), None)?;
                            s[2] = bits(s[2].l().wrapping_sub(s[3].l()) as u64);
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(J)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" cpu=")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.call(Static, c"android/os/Process", c"getElapsedCpuTime", c"()J", Long, 0, &[])?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(J)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" mode=")?;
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
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"core",
                                c"Lapp/kabewe/engine/Core;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            s[2] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[2].p(), &[])?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" seq=")?;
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
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Walls$Player",
                                c"core",
                                c"Lapp/kabewe/engine/Core;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            s[2] = env.call(Virtual, c"app/kabewe/engine/Core", c"sequence", c"()I", Int, s[2].p(), &[])?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" frameOk=")?;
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
                                c"(Z)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" retry=")?;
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
                            s[2] = env.field(false, c"app/kabewe/engine/Walls$Player", c"surfaceFailures", c"I", Int, s[2].p(), None)?;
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
                            env.call(Virtual, c"java/util/ArrayDeque", c"addLast", c"(Ljava/lang/Object;)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[10].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 293;
                        }
                        293 => {
                            block = 302;
                            continue;
                        }
                        295 => {
                            local[13] = s[0].clone();
                            s[0] = local[10].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 299;
                        }
                        299 => {
                            s[0] = local[13].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        302 => {
                            s[0] = local[4].clone();
                            s[1] = bits(4294967295);
                            s[0] = bits((s[0].l() & s[1].l()) as u64);
                            local[10] = s[0].clone();
                            s[0] = local[10].clone();
                            s[1] = local[0].clone();
                            s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"surfaceFailures", c"I", Int, s[1].p(), None)?;
                            s[2] = local[9].clone();
                            s[3] = local[9].clone();
                            if s[3].i() == 0 {
                                block = 319;
                                continue;
                            }
                            s[3] = local[6].clone();
                            s[4] = int(3);
                            if s[3].i() >= s[4].i() {
                                block = 319;
                                continue;
                            }
                            s[3] = local[0].clone();
                            s[3] = env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"fps", c"()I", Int, s[3].p(), &[])?;
                            block = 321;
                            continue;
                        }
                        319 => {
                            s[3] = int(0);
                            block = 321;
                        }
                        321 => {
                            s[4] = local[0].clone();
                            s[4] = env.field(false, c"app/kabewe/engine/Walls$Player", c"ready", c"Z", Bool, s[4].p(), None)?;
                            if s[4].i() == 0 {
                                block = 330;
                                continue;
                            }
                            s[4] = local[0].clone();
                            s[4] = env.field(false, c"app/kabewe/engine/Walls$Player", c"shown", c"Z", Bool, s[4].p(), None)?;
                            if s[4].i() == 0 {
                                block = 330;
                                continue;
                            }
                            s[4] = int(1);
                            block = 332;
                            continue;
                        }
                        330 => {
                            s[4] = int(0);
                            block = 332;
                        }
                        332 => {
                            s[5] = env.call(Static, c"android/os/SystemClock", c"elapsedRealtime", c"()J", Long, 0, &[])?;
                            s[6] = local[2].clone();
                            s[5] = bits(s[5].l().wrapping_sub(s[6].l()) as u64);
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Walls",
                                c"deadline",
                                c"(JIZIZJ)J",
                                Long,
                                0,
                                &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                            )?;
                            local[12] = s[0].clone();
                            s[0] = local[0].clone();
                            s[1] = local[12].clone();
                            s[2] = bits(3);
                            s[1] = bits((s[1].l() & s[2].l()) as u64);
                            s[1] = int(s[1].l() as i32);
                            env.field(false, c"app/kabewe/engine/Walls$Player", c"surfaceFailures", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[12].clone();
                            s[1] = int(2);
                            s[0] = bits((s[0].0 as u64).wrapping_shr(s[1].i() as u32) as u64);
                            local[14] = s[0].clone();
                            s[0] = local[14].clone();
                            s[1] = int(0);
                            s[0] = int(if s[0].l() == s[1].l() {
                                0
                            } else if s[0].l() > s[1].l() {
                                1
                            } else {
                                -1
                            });
                            if s[0].i() <= 0 {
                                block = 359;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Walls$Player", c"main", c"Landroid/os/Handler;", Object, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[1] =
                                env.field(false, c"app/kabewe/engine/Walls$Player", c"frame", c"Ljava/lang/Runnable;", Object, s[1].p(), None)?;
                            s[2] = local[14].clone();
                            s[0] = env.call(
                                Virtual,
                                c"android/os/Handler",
                                c"postDelayed",
                                c"(Ljava/lang/Runnable;J)Z",
                                Bool,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = bits(0);
                            block = 359;
                        }
                        359 => {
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
            if (109..153).contains(&block) {
                s[0] = ex;
                block = 158;
                continue;
            }
            if (158..160).contains(&block) {
                s[0] = ex;
                block = 158;
                continue;
            }
            if (103..169).contains(&block) && env.instance(ex.p(), c"java/lang/RuntimeException")? {
                s[0] = ex;
                block = 171;
                continue;
            }
            if (206..293).contains(&block) {
                s[0] = ex;
                block = 295;
                continue;
            }
            if (295..299).contains(&block) {
                s[0] = ex;
                block = 295;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Walls$Player.showDecodedBitmap(IILandroid/graphics/Bitmap;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_showDecodedBitmap__IILandroid_graphics_Bitmap_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Walls$Player", c"generation", c"I", Int, s[1].p(), None)?;
                    if s[0].i() != s[1].i() {
                        block = 16;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"lastSlot", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/Walls$Player", c"last", c"Landroid/graphics/Bitmap;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Walls$Player",
                        c"image",
                        c"Landroid/graphics/Bitmap;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"render", c"()V", Void, s[0].p(), &[])?;
                    block = 16;
                }
                16 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.decodeInBackground(II)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_decodeInBackground__II(env: Env, this: usize, a0: i32, a1: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Walls$Player", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[3] = env.text16("quality")?;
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
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Core",
                        c"read",
                        c"(II)Landroid/graphics/Bitmap;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Walls$Player", c"main", c"Landroid/os/Handler;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[3] = local[1].clone();
                    s[4] = local[3].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Walls$Player",
                        c"bind2",
                        c"(Lapp/kabewe/engine/Walls$Player;IILandroid/graphics/Bitmap;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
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
// Walls$Player.lambda$decodeInBackground$1(IILandroid/graphics/Bitmap;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_lambda_00024decodeInBackground_000241__IILandroid_graphics_Bitmap_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Walls$Player",
                        c"showDecodedBitmap",
                        c"(IILandroid/graphics/Bitmap;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls$Player.lambda$render$0(II)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_00024Player_lambda_00024render_000240__II(env: Env, this: usize, a0: i32, a1: i32) -> () {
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
                    s[2] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Walls$Player", c"decodeInBackground", c"(II)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls.draw(Landroid/graphics/Canvas;ILandroid/graphics/Bitmap;J)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_draw__Landroid_graphics_Canvas_2ILandroid_graphics_Bitmap_2J(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: i64,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 20] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 12] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Canvas", c"getWidth", c"()I", Int, s[0].p(), &[])?;
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Canvas", c"getHeight", c"()I", Int, s[0].p(), &[])?;
                    local[7] = s[0].clone();
                    s[0] = env.alloc(c"android/graphics/Paint")?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    env.call(Special, c"android/graphics/Paint", c"<init>", c"(I)V", Void, s[1].p(), &[s[2].0])?;
                    local[8] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = int(3);
                    if s[0].i() < s[1].i() {
                        block = 75;
                        continue;
                    }
                    s[0] = local[2].clone();
                    if s[0].p() == 0 {
                        block = 75;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[0] = float(s[0].i() as f32);
                    local[9] = s[0].clone();
                    s[0] = local[7].clone();
                    s[0] = float(s[0].i() as f32);
                    local[10] = s[0].clone();
                    s[0] = local[9].clone();
                    s[1] = local[2].clone();
                    s[1] = env.call(Virtual, c"android/graphics/Bitmap", c"getWidth", c"()I", Int, s[1].p(), &[])?;
                    s[1] = float(s[1].i() as f32);
                    s[0] = float(s[0].f() / s[1].f());
                    s[1] = local[10].clone();
                    s[2] = local[2].clone();
                    s[2] = env.call(Virtual, c"android/graphics/Bitmap", c"getHeight", c"()I", Int, s[2].p(), &[])?;
                    s[2] = float(s[2].i() as f32);
                    s[1] = float(s[1].f() / s[2].f());
                    s[0] = env.call(Static, c"java/lang/Math", c"max", c"(FF)F", Float, 0, &[s[0].0, s[1].0])?;
                    local[11] = s[0].clone();
                    s[0] = local[9].clone();
                    s[1] = local[2].clone();
                    s[1] = env.call(Virtual, c"android/graphics/Bitmap", c"getWidth", c"()I", Int, s[1].p(), &[])?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = local[11].clone();
                    s[1] = float(s[1].f() * s[2].f());
                    s[0] = float(s[0].f() - s[1].f());
                    s[1] = float(2.0);
                    s[0] = float(s[0].f() / s[1].f());
                    local[12] = s[0].clone();
                    s[0] = local[10].clone();
                    s[1] = local[2].clone();
                    s[1] = env.call(Virtual, c"android/graphics/Bitmap", c"getHeight", c"()I", Int, s[1].p(), &[])?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = local[11].clone();
                    s[1] = float(s[1].f() * s[2].f());
                    s[0] = float(s[0].f() - s[1].f());
                    s[1] = float(2.0);
                    s[0] = float(s[0].f() / s[1].f());
                    local[13] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = bits(0);
                    env.cast(s[2].p(), c"android/graphics/Rect")?;
                    s[3] = env.alloc(c"android/graphics/RectF")?;
                    s[4] = s[3].clone();
                    s[5] = local[12].clone();
                    s[6] = local[13].clone();
                    s[7] = local[9].clone();
                    s[8] = local[12].clone();
                    s[7] = float(s[7].f() - s[8].f());
                    s[8] = local[10].clone();
                    s[9] = local[13].clone();
                    s[8] = float(s[8].f() - s[9].f());
                    env.call(Special, c"android/graphics/RectF", c"<init>", c"(FFFF)V", Void, s[4].p(), &[s[5].0, s[6].0, s[7].0, s[8].0])?;
                    s[4] = local[8].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawBitmap",
                        c"(Landroid/graphics/Bitmap;Landroid/graphics/Rect;Landroid/graphics/RectF;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    return Ok(bits(0));
                }
                75 => {
                    s[0] = env.field(true, c"app/kabewe/engine/Walls", c"colors", c"[[I", Object, 0, None)?;
                    local[9] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = int(3);
                    if s[0].i() < s[1].i() {
                        block = 83;
                        continue;
                    }
                    s[0] = int(0);
                    local[5] = s[0].clone();
                    block = 83;
                }
                83 => {
                    s[0] = local[9].clone();
                    s[1] = local[5].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    local[10] = s[0].clone();
                    s[0] = local[7].clone();
                    s[0] = float(s[0].i() as f32);
                    local[11] = s[0].clone();
                    s[0] = local[8].clone();
                    s[1] = env.alloc(c"android/graphics/LinearGradient")?;
                    s[2] = s[1].clone();
                    s[3] = float(0.0);
                    s[4] = float(0.0);
                    s[5] = float(0.0);
                    s[6] = local[11].clone();
                    s[7] = bits(1061326684);
                    s[6] = float(s[6].f() * s[7].f());
                    s[7] = int(3);
                    s[7] = env.array(Int, s[7].i(), None)?;
                    s[8] = s[7].clone();
                    s[9] = int(0);
                    s[10] = local[10].clone();
                    s[11] = int(0);
                    s[10] = env.at(Int, s[10].p(), s[11].i(), None)?;
                    env.at(Int, s[8].p(), s[9].i(), Some(s[10].0))?;
                    s[8] = s[7].clone();
                    s[9] = int(1);
                    s[10] = local[10].clone();
                    s[11] = int(1);
                    s[10] = env.at(Int, s[10].p(), s[11].i(), None)?;
                    env.at(Int, s[8].p(), s[9].i(), Some(s[10].0))?;
                    s[8] = s[7].clone();
                    s[9] = int(2);
                    s[10] = local[10].clone();
                    s[11] = int(2);
                    s[10] = env.at(Int, s[10].p(), s[11].i(), None)?;
                    env.at(Int, s[8].p(), s[9].i(), Some(s[10].0))?;
                    s[8] = bits(0);
                    env.cast(s[8].p(), c"[F")?;
                    s[9] =
                        env.field(true, c"android/graphics/Shader$TileMode", c"CLAMP", c"Landroid/graphics/Shader$TileMode;", Object, 0, None)?;
                    env.call(
                        Special,
                        c"android/graphics/LinearGradient",
                        c"<init>",
                        c"(FFFF[I[FLandroid/graphics/Shader$TileMode;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0, s[9].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"android/graphics/Paint",
                        c"setShader",
                        c"(Landroid/graphics/Shader;)Landroid/graphics/Shader;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    env.call(Virtual, c"android/graphics/Canvas", c"drawPaint", c"(Landroid/graphics/Paint;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[8].clone();
                    s[1] = bits(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/graphics/Paint",
                        c"setShader",
                        c"(Landroid/graphics/Shader;)Landroid/graphics/Shader;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = int(1);
                    local[12] = s[0].clone();
                    block = 135;
                }
                135 => {
                    s[0] = local[12].clone();
                    s[1] = int(116);
                    if s[0].i() >= s[1].i() {
                        block = 173;
                        continue;
                    }
                    s[0] = local[8].clone();
                    s[1] = bits(18446744071998275583);
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = local[12].clone();
                    s[2] = int(317);
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    s[2] = int(997);
                    if s[2].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[1] = bits(s[1].i().wrapping_rem(s[2].i()) as u64);
                    s[2] = local[6].clone();
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    s[1] = float(s[1].i() as f32);
                    s[2] = bits(1148796928);
                    s[1] = float(s[1].f() / s[2].f());
                    s[2] = local[12].clone();
                    s[3] = local[12].clone();
                    s[2] = bits(s[2].i().wrapping_mul(s[3].i()) as u64);
                    s[3] = int(47);
                    s[2] = bits(s[2].i().wrapping_mul(s[3].i()) as u64);
                    s[3] = int(439);
                    if s[3].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[2] = bits(s[2].i().wrapping_rem(s[3].i()) as u64);
                    s[3] = local[7].clone();
                    s[2] = bits(s[2].i().wrapping_mul(s[3].i()) as u64);
                    s[2] = float(s[2].i() as f32);
                    s[3] = bits(1148846080);
                    s[2] = float(s[2].f() / s[3].f());
                    s[3] = local[6].clone();
                    s[3] = float(s[3].i() as f32);
                    s[4] = bits(978433815);
                    s[3] = float(s[3].f() * s[4].f());
                    s[4] = local[8].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawCircle",
                        c"(FFFLandroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[12] = int(local[12].i().wrapping_add(1));
                    block = 135;
                    continue;
                }
                173 => {
                    s[0] = local[6].clone();
                    s[1] = local[7].clone();
                    s[0] = env.call(Static, c"java/lang/Math", c"min", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                    s[0] = float(s[0].i() as f32);
                    s[1] = bits(1037503037);
                    s[0] = float(s[0].f() * s[1].f());
                    local[12] = s[0].clone();
                    s[0] = local[8].clone();
                    s[1] = bits(587199183);
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[6].clone();
                    s[0] = float(s[0].i() as f32);
                    local[13] = s[0].clone();
                    s[0] = bits(1060152279);
                    s[1] = local[13].clone();
                    s[0] = float(s[0].f() * s[1].f());
                    local[14] = s[0].clone();
                    s[0] = local[11].clone();
                    s[1] = bits(1052602532);
                    s[0] = float(s[0].f() * s[1].f());
                    local[15] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[14].clone();
                    s[2] = local[15].clone();
                    s[3] = bits(1069211976);
                    s[4] = local[12].clone();
                    s[3] = float(s[3].f() * s[4].f());
                    s[4] = local[8].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawCircle",
                        c"(FFFLandroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[8].clone();
                    s[1] = int(-4663);
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = local[14].clone();
                    s[2] = local[15].clone();
                    s[3] = local[12].clone();
                    s[4] = local[8].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawCircle",
                        c"(FFFLandroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = env.field(true, c"app/kabewe/engine/Walls", c"heights", c"Ljava/lang/ThreadLocal;", Object, 0, None)?;
                    s[0] = env.call(Virtual, c"java/lang/ThreadLocal", c"get", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"[I")?;
                    local[16] = s[0].clone();
                    s[0] = local[16].clone();
                    s[1] = local[3].clone();
                    env.call(Static, c"app/kabewe/engine/Policy", c"mountains", c"([IJ)V", Void, 0, &[s[0].0, s[1].0])?;
                    s[0] = int(0);
                    local[17] = s[0].clone();
                    block = 221;
                }
                221 => {
                    s[0] = local[17].clone();
                    s[1] = int(6);
                    if s[0].i() >= s[1].i() {
                        block = 296;
                        continue;
                    }
                    s[0] = env.alloc(c"android/graphics/Path")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"android/graphics/Path", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[18] = s[0].clone();
                    s[0] = local[18].clone();
                    s[1] = float(0.0);
                    s[2] = local[11].clone();
                    env.call(Virtual, c"android/graphics/Path", c"moveTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = int(0);
                    local[19] = s[0].clone();
                    block = 235;
                }
                235 => {
                    s[0] = local[19].clone();
                    s[1] = int(1000);
                    if s[0].i() > s[1].i() {
                        block = 263;
                        continue;
                    }
                    s[0] = local[18].clone();
                    s[1] = local[6].clone();
                    s[2] = local[19].clone();
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    s[1] = float(s[1].i() as f32);
                    s[2] = bits(1148846080);
                    s[1] = float(s[1].f() / s[2].f());
                    s[2] = local[16].clone();
                    s[3] = local[17].clone();
                    s[4] = int(201);
                    s[3] = bits(s[3].i().wrapping_mul(s[4].i()) as u64);
                    s[4] = local[19].clone();
                    s[5] = int(5);
                    if s[5].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[4] = bits(s[4].i().wrapping_div(s[5].i()) as u64);
                    s[3] = bits(s[3].i().wrapping_add(s[4].i()) as u64);
                    s[2] = env.at(Int, s[2].p(), s[3].i(), None)?;
                    s[3] = local[7].clone();
                    s[2] = bits(s[2].i().wrapping_mul(s[3].i()) as u64);
                    s[2] = float(s[2].i() as f32);
                    s[3] = bits(1148846080);
                    s[2] = float(s[2].f() / s[3].f());
                    env.call(Virtual, c"android/graphics/Path", c"lineTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    local[19] = int(local[19].i().wrapping_add(5));
                    block = 235;
                    continue;
                }
                263 => {
                    s[0] = local[18].clone();
                    s[1] = local[13].clone();
                    s[2] = local[11].clone();
                    env.call(Virtual, c"android/graphics/Path", c"lineTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[18].clone();
                    env.call(Virtual, c"android/graphics/Path", c"close", c"()V", Void, s[0].p(), &[])?;
                    local[17] = int(local[17].i().wrapping_add(1));
                    s[0] = local[8].clone();
                    s[1] = env.alloc(c"android/animation/ArgbEvaluator")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"android/animation/ArgbEvaluator", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = local[17].clone();
                    s[2] = float(s[2].i() as f32);
                    s[3] = bits(1086324736);
                    s[2] = float(s[2].f() / s[3].f());
                    s[3] = local[10].clone();
                    s[4] = int(1);
                    s[3] = env.at(Int, s[3].p(), s[4].i(), None)?;
                    s[3] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[3].0])?;
                    s[4] = local[10].clone();
                    s[5] = int(3);
                    s[4] = env.at(Int, s[4].p(), s[5].i(), None)?;
                    s[4] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[4].0])?;
                    s[1] = env.call(
                        Virtual,
                        c"android/animation/ArgbEvaluator",
                        c"evaluate",
                        c"(FLjava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    env.cast(s[1].p(), c"java/lang/Integer")?;
                    s[1] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[1].p(), &[])?;
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = local[18].clone();
                    s[2] = local[8].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawPath",
                        c"(Landroid/graphics/Path;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    block = 221;
                    continue;
                }
                296 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Walls.onCreateEngine()Landroid/service/wallpaper/WallpaperService$Engine;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_onCreateEngine__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"app/kabewe/engine/Walls$Player")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Walls$Player",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Walls;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Walls.lambda$static$0()[I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_lambda_00024static_000240__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(1206);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Walls.rustStatic()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Walls_rustStatic__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(3);
                    s[0] = env.array(Object, s[0].i(), Some(c"[I"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(4);
                    s[3] = env.array(Int, s[3].i(), None)?;
                    s[4] = s[3].clone();
                    s[5] = int(0);
                    s[6] = bits(18446744073694223175);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(1);
                    s[6] = bits(18446744073704531592);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(2);
                    s[6] = int(-12910);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(3);
                    s[6] = bits(18446744073694878785);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = int(4);
                    s[3] = env.array(Int, s[3].i(), None)?;
                    s[4] = s[3].clone();
                    s[5] = int(0);
                    s[6] = bits(18446744073692976949);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(1);
                    s[6] = bits(18446744073693394821);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(2);
                    s[6] = bits(18446744073701157583);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(3);
                    s[6] = bits(18446744073693307192);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = int(4);
                    s[3] = env.array(Int, s[3].i(), None)?;
                    s[4] = s[3].clone();
                    s[5] = int(0);
                    s[6] = bits(18446744073701702995);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(1);
                    s[6] = bits(18446744073708931161);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(2);
                    s[6] = int(-9066);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(3);
                    s[6] = bits(18446744073697567802);
                    env.at(Int, s[4].p(), s[5].i(), Some(s[6].0))?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Walls", c"colors", c"[[I", Object, 0, Some(s[0].0))?;
                    s[0] = env.call(Static, c"app/kabewe/engine/Walls", c"bind0", c"()Ljava/util/function/Supplier;", Object, 0, &[])?;
                    s[0] = env.call(
                        Static,
                        c"java/lang/ThreadLocal",
                        c"withInitial",
                        c"(Ljava/util/function/Supplier;)Ljava/lang/ThreadLocal;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Walls", c"heights", c"Ljava/lang/ThreadLocal;", Object, 0, Some(s[0].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
