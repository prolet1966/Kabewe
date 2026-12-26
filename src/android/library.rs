use super::jni::{Kind::*, Mode::*, *};
// Library$1.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_000241_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library$1", c"this$0", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library$1", c"val$value", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 23;
                        continue;
                    }
                    s[0] = local[1].clone();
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
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library$1", c"val$i", c"I", Int, s[2].p(), None)?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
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
                    block = 38;
                    continue;
                }
                23 => {
                    s[0] = local[1].clone();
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
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library$1", c"val$i", c"I", Int, s[2].p(), None)?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library$1", c"val$value", c"Ljava/lang/String;", Object, s[2].p(), None)?;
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
                    block = 38;
                }
                38 => {
                    s[0] = local[1].clone();
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library$1", c"this$0", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Library$1",
                        c"val$sheetCreate",
                        c"Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library$1", c"this$0", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library$1", c"this$0", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library$1", c"val$i", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"details", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.rustInit(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_rustInit__Lapp_kabewe_engine_Home_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/util/BitSet")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/util/BitSet", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Library",
                        c"p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.keys(Landroid/content/SharedPreferences;)Ljava/util/List;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_keys__Landroid_content_SharedPreferences_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[3] = env.text16("groups")?;
                    s[4] = env.call(Static, c"java/util/Collections", c"emptySet", c"()Ljava/util/Set;", Object, 0, &[])?;
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getStringSet",
                        c"(Ljava/lang/String;Ljava/util/Set;)Ljava/util/Set;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"(Ljava/util/Collection;)V", Void, s[1].p(), &[s[2].0])?;
                    local[1] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind0",
                        c"(Landroid/content/SharedPreferences;)Ljava/util/function/Function;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    s[1] = env.call(
                        Static,
                        c"java/util/Comparator",
                        c"comparing",
                        c"(Ljava/util/function/Function;)Ljava/util/Comparator;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    env.call(
                        Static,
                        c"java/util/Collections",
                        c"sort",
                        c"(Ljava/util/List;Ljava/util/Comparator;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    s[0] = local[1].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Library.keysAction0(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_keysAction0__Landroid_content_SharedPreferences_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[1].clone();
                    s[2] = int(0);
                    s[3] = int(1);
                    s[1] =
                        env.call(Virtual, c"java/lang/String", c"substring", c"(II)Ljava/lang/String;", Object, s[1].p(), &[s[2].0, s[3].0])?;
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
                    s[2] = local[1].clone();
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
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Library.members(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_members__Landroid_content_SharedPreferences_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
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
// Library.change(Lapp/kabewe/engine/Core;Ljava/lang/String;Ljava/util/BitSet;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_change__Lapp_kabewe_engine_Core_2Ljava_lang_String_2Ljava_util_BitSet_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = env.class(c"app/kabewe/engine/Core")?;
                            s[1] = s[0].clone();
                            local[4] = s[1].clone();
                            env.monitor(s[0].p(), true)?;
                            block = 5;
                        }
                        5 => {
                            s[0] = local[1].clone();
                            s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() != 0 {
                                block = 59;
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
                            s[1] = local[1].clone();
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
                                block = 59;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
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
                            s[2] = local[1].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Library",
                                c"members",
                                c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;",
                                Object,
                                0,
                                &[s[1].0, s[2].0],
                            )?;
                            s[2] = local[2].clone();
                            s[3] = local[3].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"membership",
                                c"(Ljava/util/BitSet;Ljava/util/BitSet;Ljava/util/BitSet;Z)Ljava/util/BitSet;",
                                Object,
                                0,
                                &[s[0].0, s[1].0, s[2].0, s[3].0],
                            )?;
                            local[5] = s[0].clone();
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
                            s[1] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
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
                            local[6] = s[0].clone();
                            s[0] = local[5].clone();
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 54;
                                continue;
                            }
                            s[0] = local[1].clone();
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
                                block = 54;
                                continue;
                            }
                            s[0] = local[6].clone();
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
                            block = 54;
                        }
                        54 => {
                            s[0] = local[6].clone();
                            env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[0].clone();
                            env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                            block = 59;
                        }
                        59 => {
                            s[0] = local[4].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 62;
                        }
                        62 => {
                            block = 71;
                            continue;
                        }
                        64 => {
                            local[7] = s[0].clone();
                            s[0] = local[4].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 68;
                        }
                        68 => {
                            s[0] = local[7].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        71 => {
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
            if (5..62).contains(&block) {
                s[0] = ex;
                block = 64;
                continue;
            }
            if (64..68).contains(&block) {
                s[0] = ex;
                block = 64;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Library.label(Ljava/lang/String;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_label__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("画册 · ")?;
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
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = local[1].clone();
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
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Library.exit()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_exit__(env: Env, this: usize) -> () {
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
                    env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Library", c"adding", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"java/util/BitSet", c"clear", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.finish(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_finish__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Library", c"exit", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.toggle(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_toggle__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"java/util/BitSet", c"flip", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"adding", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"exit", c"()V", Void, s[0].p(), &[])?;
                    block = 14;
                }
                14 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.open(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_open__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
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
                    env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"exit", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.call(Virtual, c"app/kabewe/engine/Home", c"go", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.filter()Ljava/util/BitSet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_filter__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[1].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Library", c"filter", c"(Z)Ljava/util/BitSet;", Object, s[0].p(), &[s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Library.filter(Z)Ljava/util/BitSet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_filter__Z(env: Env, this: usize, a0: u8) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 17;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[1].p(), None)?;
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
                        block = 17;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"members",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    block = 19;
                    continue;
                }
                17 => {
                    s[0] = bits(0);
                    block = 19;
                }
                19 => {
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    s[1] = local[1].clone();
                    if s[1].i() == 0 {
                        block = 30;
                        continue;
                    }
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"stars", c"()Ljava/util/BitSet;", Object, s[1].p(), &[])?;
                    block = 32;
                    continue;
                }
                30 => {
                    s[1] = bits(0);
                    block = 32;
                }
                32 => {
                    s[2] = local[2].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"adding", c"Z", Bool, s[3].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"visible",
                        c"(Ljava/util/BitSet;Ljava/util/BitSet;Ljava/util/BitSet;Z)Ljava/util/BitSet;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 101;
                        continue;
                    }
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    block = 44;
                }
                44 => {
                    s[0] = local[3].clone();
                    s[1] = local[4].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[5] = s[0].clone();
                    s[0] = local[5].clone();
                    if s[0].i() >= 0 {
                        block = 52;
                        continue;
                    }
                    block = 101;
                    continue;
                }
                52 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[5].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[1].p(), &[s[2].0])?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16(" ")?;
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
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("source")?;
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
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = local[5].clone();
                    s[4] = int(3);
                    if s[3].i() >= s[4].i() {
                        block = 78;
                        continue;
                    }
                    s[3] = env.text16("内置")?;
                    block = 80;
                    continue;
                }
                78 => {
                    s[3] = env.text16("本地")?;
                    block = 80;
                }
                80 => {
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
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    s[1] = env.field(true, c"java/util/Locale", c"ROOT", c"Ljava/util/Locale;", Object, 0, None)?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/String",
                        c"toLowerCase",
                        c"(Ljava/util/Locale;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    s[2] = env.field(true, c"java/util/Locale", c"ROOT", c"Ljava/util/Locale;", Object, 0, None)?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/String",
                        c"toLowerCase",
                        c"(Ljava/util/Locale;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"contains", c"(Ljava/lang/CharSequence;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 95;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[5].clone();
                    env.call(Virtual, c"java/util/BitSet", c"clear", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 95;
                }
                95 => {
                    s[0] = local[5].clone();
                    s[1] = int(1);
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    local[4] = s[0].clone();
                    block = 44;
                    continue;
                }
                101 => {
                    s[0] = local[3].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Library.sorted(Ljava/util/BitSet;)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_sorted__Ljava_util_BitSet_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = int(0);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[3] = s[0].clone();
                    block = 9;
                }
                9 => {
                    s[0] = local[3].clone();
                    if s[0].i() < 0 {
                        block = 24;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[3].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    s[0] = local[1].clone();
                    s[1] = local[3].clone();
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[3] = s[0].clone();
                    block = 9;
                    continue;
                }
                24 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("sort")?;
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
                    s[1] = int(1);
                    if s[0].i() != s[1].i() {
                        block = 38;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind1",
                        c"(Lapp/kabewe/engine/Library;)Ljava/util/function/Function;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    s[2] = env.field(true, c"java/lang/String", c"CASE_INSENSITIVE_ORDER", c"Ljava/util/Comparator;", Object, 0, None)?;
                    s[1] = env.call(
                        Static,
                        c"java/util/Comparator",
                        c"comparing",
                        c"(Ljava/util/function/Function;Ljava/util/Comparator;)Ljava/util/Comparator;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(Virtual, c"java/util/ArrayList", c"sort", c"(Ljava/util/Comparator;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 38;
                }
                38 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("sort")?;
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
                    s[1] = int(2);
                    if s[0].i() != s[1].i() {
                        block = 52;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind2",
                        c"(Lapp/kabewe/engine/Library;)Ljava/util/function/ToLongFunction;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    s[1] = env.call(
                        Static,
                        c"java/util/Comparator",
                        c"comparingLong",
                        c"(Ljava/util/function/ToLongFunction;)Ljava/util/Comparator;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    s[1] = env.call(Virtual, c"java/util/Comparator", c"reversed", c"()Ljava/util/Comparator;", Object, s[1].p(), &[])?;
                    env.call(Virtual, c"java/util/ArrayList", c"sort", c"(Ljava/util/Comparator;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 52;
                }
                52 => {
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Library.itemName(Ljava/lang/Integer;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_itemName__Ljava_lang_Integer_2(env: Env, this: usize, a0: usize) -> usize {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[0].p(), &[s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Library.modifiedAt(Ljava/lang/Integer;)J
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_modifiedAt__Ljava_lang_Integer_2(env: Env, this: usize, a0: usize) -> i64 {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[0].p(), &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/io/File", c"lastModified", c"()J", Long, s[0].p(), &[])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i64
}
// Library.input(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_input__I(env: Env, this: usize, a0: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/widget/EditText")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(Special, c"android/widget/EditText", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    env.call(Virtual, c"android/widget/EditText", c"setSingleLine", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/EditText", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/EditText", c"setHintTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    if s[1].i() >= 0 {
                        block = 26;
                        continue;
                    }
                    s[1] = env.text16("输入图片名或来源")?;
                    block = 28;
                    continue;
                }
                26 => {
                    s[1] = env.text16("图片名称")?;
                    block = 28;
                }
                28 => {
                    env.call(Virtual, c"android/widget/EditText", c"setHint", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    if s[1].i() >= 0 {
                        block = 36;
                        continue;
                    }
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    block = 41;
                    continue;
                }
                36 => {
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[1].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[1].p(), &[s[2].0])?;
                    block = 41;
                }
                41 => {
                    env.call(Virtual, c"android/widget/EditText", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    env.call(Virtual, c"android/widget/EditText", c"selectAll", c"()V", Void, s[0].p(), &[])?;
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = local[1].clone();
                    if s[1].i() >= 0 {
                        block = 54;
                        continue;
                    }
                    s[1] = env.text16("搜索当前范围")?;
                    block = 56;
                    continue;
                }
                54 => {
                    s[1] = env.text16("修改图片名称")?;
                    block = 56;
                }
                56 => {
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setTitle",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[2].clone();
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
                    s[1] = local[1].clone();
                    if s[1].i() >= 0 {
                        block = 67;
                        continue;
                    }
                    s[1] = env.text16("搜索")?;
                    block = 69;
                    continue;
                }
                67 => {
                    s[1] = env.text16("保存")?;
                    block = 69;
                }
                69 => {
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
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"show", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Sheet", c"primary", c"()Landroid/widget/TextView;", Object, s[0].p(), &[])?;
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[3] = local[1].clone();
                    s[4] = local[3].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind3",
                        c"(Lapp/kabewe/engine/Library;Landroid/widget/EditText;ILapp/kabewe/engine/Sheet;)Landroid/view/View$OnClickListener;",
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
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.submitInput(Landroid/widget/EditText;ILapp/kabewe/engine/Sheet;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_submitInput__Landroid_widget_EditText_2ILapp_kabewe_engine_Sheet_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        local[4] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/widget/EditText", c"getText", c"()Landroid/text/Editable;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"android/text/Editable", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[5] = s[0].clone();
                    s[0] = local[2].clone();
                    if s[0].i() < 0 {
                        block = 20;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 15;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"length", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(160);
                    if s[0].i() <= s[1].i() {
                        block = 20;
                        continue;
                    }
                    block = 15;
                }
                15 => {
                    s[0] = local[1].clone();
                    s[1] = env.text16("输入 1 到 160 个字符")?;
                    env.call(Virtual, c"android/widget/EditText", c"setError", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                20 => {
                    s[0] = local[2].clone();
                    if s[0].i() >= 0 {
                        block = 31;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[5].clone();
                    env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    block = 46;
                    continue;
                }
                31 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    s[2] = local[2].clone();
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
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
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    block = 46;
                }
                46 => {
                    s[0] = local[3].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.tools(Landroid/widget/LinearLayout;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_tools__Landroid_widget_LinearLayout_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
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
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 116;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = env.text16("退出多选")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind4",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = env.text16("全选当前结果")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind5",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = env.text16("反选")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind6",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"adding", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 67;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("加入「")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = local[0].clone();
                    s[3] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[4].p(), None)?;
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
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = env.text16("」 · ")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[3].p(), &[])?;
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = int(1);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind7",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    return Ok(bits(0));
                }
                67 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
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
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("整理画册 · ")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[3].p(), &[])?;
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = int(1);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind8",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("批量操作")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind9",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 114;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("移出画册")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind10",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    return Ok(bits(0));
                }
                114 => {
                    return Ok(bits(0));
                }
                116 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[2].p(), &[])?;
                    if s[2].i() == 0 {
                        block = 126;
                        continue;
                    }
                    s[2] = env.text16("我的画册")?;
                    block = 131;
                    continue;
                }
                126 => {
                    s[2] = local[0].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[3].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    block = 131;
                }
                131 => {
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[3].p(), &[])?;
                    if s[3].i() != 0 {
                        block = 138;
                        continue;
                    }
                    s[3] = int(1);
                    block = 140;
                    continue;
                }
                138 => {
                    s[3] = int(0);
                    block = 140;
                }
                140 => {
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind11",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = env.text16("多选整理")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind12",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = env.text16("定时收集")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind13",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 199;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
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
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("返回全库")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind14",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("从图库添加")?;
                    s[3] = int(1);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind15",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("轮播此画册")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind16",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    block = 199;
                }
                199 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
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
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[2].p(), &[])?;
                    if s[2].i() == 0 {
                        block = 214;
                        continue;
                    }
                    s[2] = env.text16("搜索图片")?;
                    block = 217;
                    continue;
                }
                214 => {
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    block = 217;
                }
                217 => {
                    s[3] = int(1);
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[4].p(), None)?;
                    s[4] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[4].p(), &[])?;
                    s[3] = bits((s[3].i() ^ s[4].i()) as u64);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind17",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 240;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("清除搜索")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind18",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    block = 240;
                }
                240 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("sort")?;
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
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = int(3);
                    s[3] = env.array(Object, s[3].i(), Some(c"java/lang/String"))?;
                    s[4] = s[3].clone();
                    s[5] = int(0);
                    s[6] = env.text16("默认排序")?;
                    env.at(Object, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(1);
                    s[6] = env.text16("按名称")?;
                    env.at(Object, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(2);
                    s[6] = env.text16("最近添加")?;
                    env.at(Object, s[4].p(), s[5].i(), Some(s[6].0))?;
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
                    s[3] = env.text16(" ↕")?;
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
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[4].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind19",
                        c"(Lapp/kabewe/engine/Library;I)Ljava/lang/Runnable;",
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("＋ 新建画册")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind20",
                        c"(Lapp/kabewe/engine/Library;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0],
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
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.leaveSelection()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_leaveSelection__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.selectVisible()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_selectVisible__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Library", c"filter", c"()Ljava/util/BitSet;", Object, s[1].p(), &[])?;
                    env.call(Virtual, c"java/util/BitSet", c"or", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.invertVisible()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_invertVisible__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Library", c"filter", c"()Ljava/util/BitSet;", Object, s[1].p(), &[])?;
                    env.call(Virtual, c"java/util/BitSet", c"xor", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.addToCurrentAlbum()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_addToCurrentAlbum__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Library", c"ready", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 25;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[2].p(), None)?;
                    s[3] = int(1);
                    env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"change",
                        c"(Lapp/kabewe/engine/Core;Ljava/lang/String;Ljava/util/BitSet;Z)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("已加入 ")?;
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
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[3].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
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
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 25;
                }
                25 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.organizeSelection()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_organizeSelection__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Library", c"ready", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 7;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Library", c"manage", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    block = 7;
                }
                7 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.batchSelection()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_batchSelection__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Library", c"ready", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 6;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"batch", c"()V", Void, s[0].p(), &[])?;
                    block = 6;
                }
                6 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.detachSelection()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_detachSelection__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Library", c"ready", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"detachSelected", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 8;
                }
                8 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.showAlbums()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_showAlbums__(env: Env, this: usize) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Library", c"manage", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.startSelection()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_startSelection__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"exit", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.showSchedules()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_showSchedules__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Static, c"app/kabewe/engine/Collector", c"tasks", c"(Lapp/kabewe/engine/Home;)V", Void, 0, &[s[0].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.returnToLibrary()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_returnToLibrary__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.chooseAlbumItems()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_chooseAlbumItems__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"exit", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Library", c"adding", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.playCurrentAlbum()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_playCurrentAlbum__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"play", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.showSearch()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_showSearch__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(-1);
                    env.call(Virtual, c"app/kabewe/engine/Library", c"input", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.clearSearch()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_clearSearch__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.cycleSort(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_cycleSort__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[1] = env.text16("sort")?;
                    s[2] = local[1].clone();
                    s[3] = int(1);
                    s[2] = bits(s[2].i().wrapping_add(s[3].i()) as u64);
                    s[3] = int(3);
                    if s[3].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[2] = bits(s[2].i().wrapping_rem(s[3].i()) as u64);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.createAlbum()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_createAlbum__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    s[2] = int(0);
                    env.call(Virtual, c"app/kabewe/engine/Library", c"name", c"(Ljava/lang/String;Z)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.ready()Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_ready__(env: Env, this: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 9;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = env.text16("请先选择图片。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 9;
                }
                9 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 16;
                        continue;
                    }
                    s[0] = int(1);
                    block = 18;
                    continue;
                }
                16 => {
                    s[0] = int(0);
                    block = 18;
                }
                18 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Library.detachSelected(Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_detachSelected__Ljava_util_BitSet_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"clone", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/util/BitSet")?;
                    local[2] = s[0].clone();
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.text16("移出当前画册？")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setTitle",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("将移出 ")?;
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
                    s[2] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[2].p(), &[])?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张，保留图库和其他画册里的图片。")?;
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
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setMessage",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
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
                    s[1] = env.text16("移出")?;
                    s[2] = local[0].clone();
                    s[3] = local[2].clone();
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind21",
                        c"(Lapp/kabewe/engine/Library;Ljava/util/BitSet;)Landroid/content/DialogInterface$OnClickListener;",
                        Object,
                        0,
                        &[s[2].0, s[3].0],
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
// Library.detachConfirmed(Ljava/util/BitSet;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_detachConfirmed__Ljava_util_BitSet_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    s[2] = local[1].clone();
                    s[3] = int(0);
                    env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"change",
                        c"(Lapp/kabewe/engine/Core;Ljava/lang/String;Ljava/util/BitSet;Z)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("已移出画册")?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.remove(Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_remove__Ljava_util_BitSet_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"clone", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/util/BitSet")?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = int(0);
                    s[2] = int(3);
                    env.call(Virtual, c"java/util/BitSet", c"clear", c"(II)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 17;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = env.text16("内置场景无法删除。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 46;
                    continue;
                }
                17 => {
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("从图库删除 ")?;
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
                    s[2] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[2].p(), &[])?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张？")?;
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
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setTitle",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("删除应用内副本，同时从所有画册、收藏和播放列表移除。设备原图和内置场景会保留。")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setMessage",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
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
                    s[1] = env.text16("删除")?;
                    s[2] = local[0].clone();
                    s[3] = local[2].clone();
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind22",
                        c"(Lapp/kabewe/engine/Library;Ljava/util/BitSet;)Landroid/content/DialogInterface$OnClickListener;",
                        Object,
                        0,
                        &[s[2].0, s[3].0],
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
                    block = 46;
                }
                46 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.confirmRemoval(Ljava/util/BitSet;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_confirmRemoval__Ljava_util_BitSet_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"discover", c"Lapp/kabewe/engine/Discover;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 16;
                        continue;
                    }
                    block = 10;
                }
                10 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = env.text16("请等待图片添加完成。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                16 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"exit", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"NET", c"Ljava/util/concurrent/ExecutorService;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind23",
                        c"(Lapp/kabewe/engine/Library;Ljava/util/BitSet;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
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
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.finishRemoval(ILjava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_finishRemoval__ILjava_util_BitSet_2(env: Env, this: usize, a0: i32, a1: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    return Ok(bits(0));
                }
                10 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("已删除 ")?;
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
                    s[2] = env.text16(" 张，失败 ")?;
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
                    s[2] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[2].p(), &[])?;
                    s[3] = local[1].clone();
                    s[2] = bits(s[2].i().wrapping_sub(s[3].i()) as u64);
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张")?;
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
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.removeInBackground(Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_removeInBackground__Ljava_util_BitSet_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"remove", c"(Ljava/util/BitSet;)I", Int, s[0].p(), &[s[1].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[3] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind24",
                        c"(Lapp/kabewe/engine/Library;ILjava/util/BitSet;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0],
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
// Library.enqueue(Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_enqueue__Ljava_util_BitSet_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"custom", c"()Ljava/util/ArrayList;", Object, s[0].p(), &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"sorted",
                        c"(Ljava/util/BitSet;)Ljava/util/ArrayList;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    block = 10;
                }
                10 => {
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 31;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    s[0] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[0].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[4].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 29;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[4].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 29;
                }
                29 => {
                    block = 10;
                    continue;
                }
                31 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[1] = env.text16("list")?;
                    s[2] = env.text16(",")?;
                    s[3] = local[2].clone();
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
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("播放列表共 ")?;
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
                    s[2] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[2].p(), &[])?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张")?;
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
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.batch()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_batch__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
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
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("已选 ")?;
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
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[2].p(), &[])?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张")?;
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
                    s[1] = env.text16("返回")?;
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
                    s[0] = int(2);
                    s[0] = env.array(Bool, s[0].i(), None)?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(1);
                    env.at(Bool, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = int(0);
                    env.at(Bool, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[3] = s[0].clone();
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    block = 43;
                }
                43 => {
                    s[0] = local[4].clone();
                    s[1] = int(2);
                    if s[0].i() >= s[1].i() {
                        block = 70;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[4].clone();
                    s[0] = env.at(Bool, s[0].p(), s[1].i(), None)?;
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = local[5].clone();
                    if s[2].i() == 0 {
                        block = 58;
                        continue;
                    }
                    s[2] = env.text16("全部收藏")?;
                    block = 60;
                    continue;
                }
                58 => {
                    s[2] = env.text16("取消收藏")?;
                    block = 60;
                }
                60 => {
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[5].clone();
                    s[6] = local[2].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind25",
                        c"(Lapp/kabewe/engine/Library;ZLapp/kabewe/engine/Sheet;)Ljava/lang/Runnable;",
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
                    local[4] = int(local[4].i().wrapping_add(1));
                    block = 43;
                    continue;
                }
                70 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = env.text16("追加到播放列表")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[2].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind26",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;)Ljava/lang/Runnable;",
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = env.text16("从图库删除")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[2].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind27",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;)Ljava/lang/Runnable;",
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
// Library.batchAction25(ZLapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_batchAction25__ZLapp_kabewe_engine_Sheet_2(
    env: Env,
    this: usize,
    a0: u8,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"stars", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"java/util/BitSet", c"or", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 17;
                    continue;
                }
                12 => {
                    s[0] = local[3].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"java/util/BitSet", c"andNot", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 17;
                }
                17 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[0].p(), &[s[1].0])?;
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[1] = env.text16("starsV2")?;
                    s[2] = local[3].clone();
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
                    local[6] = s[0].clone();
                    s[0] = int(0);
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("only")?;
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
                        block = 49;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 49;
                        continue;
                    }
                    s[0] = int(1);
                    local[7] = s[0].clone();
                    block = 49;
                }
                49 => {
                    s[0] = local[4].clone();
                    s[1] = local[5].clone();
                    s[2] = local[6].clone();
                    s[3] = env.text16("only")?;
                    s[4] = local[7].clone();
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putBoolean",
                        c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Core",
                        c"set",
                        c"(ILandroid/content/SharedPreferences$Editor;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("收藏已更新")?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.batchAction26(Lapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_batchAction26__Lapp_kabewe_engine_Sheet_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"enqueue", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.batchAction27(Lapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_batchAction27__Lapp_kabewe_engine_Sheet_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"remove", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.details(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_details__I(env: Env, this: usize, a0: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 14] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 10] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/util/BitSet")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/BitSet", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    env.call(Virtual, c"java/util/BitSet", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"card",
                        c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = env.alloc(c"android/widget/ImageView")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(Special, c"android/widget/ImageView", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = local[4].clone();
                    s[3] = int(210);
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[4].clone();
                    s[2] = local[1].clone();
                    s[3] = int(0);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"bind",
                        c"(Landroid/widget/ImageView;IZ)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[4].clone();
                    s[1] = env.field(
                        true,
                        c"android/widget/ImageView$ScaleType",
                        c"FIT_CENTER",
                        c"Landroid/widget/ImageView$ScaleType;",
                        Object,
                        0,
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setScaleType",
                        c"(Landroid/widget/ImageView$ScaleType;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    s[2] = local[1].clone();
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    s[2] = local[1].clone();
                    s[3] = int(3);
                    if s[2].i() >= s[3].i() {
                        block = 48;
                        continue;
                    }
                    s[2] = env.text16("内置场景")?;
                    block = 50;
                    continue;
                }
                48 => {
                    s[2] = env.text16("图库图片")?;
                    block = 50;
                }
                50 => {
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = int(3);
                    if s[0].i() < s[1].i() {
                        block = 153;
                        continue;
                    }
                    s[0] = env.alloc(c"android/graphics/BitmapFactory$Options")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"android/graphics/BitmapFactory$Options", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = int(1);
                    env.field(false, c"android/graphics/BitmapFactory$Options", c"inJustDecodeBounds", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[0].p(), &[s[1].0])?;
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
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[5].clone();
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16(" · ")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[6].clone();
                    s[1] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outWidth", c"I", Int, s[1].p(), None)?;
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(" × ")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[6].clone();
                    s[1] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outHeight", c"I", Int, s[1].p(), None)?;
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(" · ")?;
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
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[1].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/io/File", c"length", c"()J", Long, s[1].p(), &[])?;
                    s[2] = bits(1024);
                    if s[2].l() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[1] = bits(s[1].l().wrapping_div(s[2].l()) as u64);
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(J)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(" KiB")?;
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
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"orientation", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[7] = s[0].clone();
                    s[0] = local[7].clone();
                    s[1] = int(1);
                    if s[0].i() != s[1].i() {
                        block = 110;
                        continue;
                    }
                    s[0] = env.text16("竖屏")?;
                    block = 118;
                    continue;
                }
                110 => {
                    s[0] = local[7].clone();
                    s[1] = int(2);
                    if s[0].i() != s[1].i() {
                        block = 116;
                        continue;
                    }
                    s[0] = env.text16("横屏")?;
                    block = 118;
                    continue;
                }
                116 => {
                    s[0] = env.text16("通用")?;
                    block = 118;
                }
                118 => {
                    local[8] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    local[9] = s[0].clone();
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[5].clone();
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16(" · 适配")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[8].clone();
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[9].clone();
                    s[1] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[1].p(), &[])?;
                    if s[1].i() == 0 {
                        block = 147;
                        continue;
                    }
                    s[1] = env.text16("（自动）")?;
                    block = 149;
                    continue;
                }
                147 => {
                    s[1] = env.text16("（手动）")?;
                    block = 149;
                }
                149 => {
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
                    local[5] = s[0].clone();
                    block = 153;
                }
                153 => {
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    local[7] = s[0].clone();
                    block = 163;
                }
                163 => {
                    s[0] = local[7].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 188;
                        continue;
                    }
                    s[0] = local[7].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/String")?;
                    local[8] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = local[8].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"members",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"get", c"(I)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 186;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = local[8].clone();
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
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 186;
                }
                186 => {
                    block = 163;
                    continue;
                }
                188 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[4].p(), None)?;
                    s[5] = local[1].clone();
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[4].p(), &[s[5].0])?;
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
                    s[4] = local[5].clone();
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
                    s[4] = local[6].clone();
                    s[4] = env.call(Virtual, c"java/util/ArrayList", c"isEmpty", c"()Z", Bool, s[4].p(), &[])?;
                    if s[4].i() == 0 {
                        block = 213;
                        continue;
                    }
                    s[4] = env.text16("尚未加入画册")?;
                    block = 217;
                    continue;
                }
                213 => {
                    s[4] = env.text16(" · ")?;
                    s[5] = local[6].clone();
                    s[4] = env.call(
                        Static,
                        c"android/text/TextUtils",
                        c"join",
                        c"(Ljava/lang/CharSequence;Ljava/lang/Iterable;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[4].0, s[5].0],
                    )?;
                    block = 217;
                }
                217 => {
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
                    s[5] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[5].p(), None)?;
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
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.text16("图片详情")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setTitle",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[3].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setView",
                        c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("完成")?;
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
                    local[7] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = int(3);
                    if s[0].i() < s[1].i() {
                        block = 358;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("适配方向")?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[8] = s[0].clone();
                    s[0] = int(4);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("自动")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("竖屏")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("横屏")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("通用")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[9] = s[0].clone();
                    s[0] = int(4);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("p")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("l")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("b")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[10] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    local[11] = s[0].clone();
                    s[0] = int(0);
                    local[12] = s[0].clone();
                    block = 308;
                }
                308 => {
                    s[0] = local[12].clone();
                    s[1] = local[9].clone();
                    s[1] = env.length(s[1].p())?;
                    if s[0].i() >= s[1].i() {
                        block = 343;
                        continue;
                    }
                    s[0] = local[10].clone();
                    s[1] = local[12].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    local[13] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[8].clone();
                    s[2] = local[9].clone();
                    s[3] = local[12].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[3] = local[11].clone();
                    if s[3].p() != 0 {
                        block = 327;
                        continue;
                    }
                    s[3] = env.text16("")?;
                    block = 329;
                    continue;
                }
                327 => {
                    s[3] = local[11].clone();
                    block = 329;
                }
                329 => {
                    s[4] = local[13].clone();
                    s[3] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[3].p(), &[s[4].0])?;
                    s[4] = env.alloc(c"app/kabewe/engine/Library$1")?;
                    s[5] = s[4].clone();
                    s[6] = local[0].clone();
                    s[7] = local[13].clone();
                    s[8] = local[1].clone();
                    s[9] = local[7].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Library$1",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Library;Ljava/lang/String;ILapp/kabewe/engine/Sheet;)V",
                        Void,
                        s[5].p(),
                        &[s[6].0, s[7].0, s[8].0, s[9].0],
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
                    local[12] = int(local[12].i().wrapping_add(1));
                    block = 308;
                    continue;
                }
                343 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[3] = env.text16("自动按宽高比分类；手动覆盖只影响按方向筛选的轮播，不改图片本身。")?;
                    s[4] = int(12);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[5].p(), None)?;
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
                    block = 358;
                }
                358 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[8] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = int(3);
                    if s[0].i() < s[1].i() {
                        block = 378;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("调整大小与显示")?;
                    s[3] = int(1);
                    s[4] = local[0].clone();
                    s[5] = local[7].clone();
                    s[6] = local[1].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind28",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;I)Ljava/lang/Runnable;",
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
                    block = 378;
                }
                378 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[8].clone();
                    s[2] = env.text16("改名")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[7].clone();
                    s[6] = local[1].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind29",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;I)Ljava/lang/Runnable;",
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[8].clone();
                    s[2] = env.text16("整理画册")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[7].clone();
                    s[6] = local[1].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind30",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;I)Ljava/lang/Runnable;",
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("追加到播放列表")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[7].clone();
                    s[6] = local[2].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind31",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)Ljava/lang/Runnable;",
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 427;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("移出当前画册")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[7].clone();
                    s[6] = local[2].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind32",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)Ljava/lang/Runnable;",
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
                    block = 427;
                }
                427 => {
                    s[0] = local[1].clone();
                    s[1] = int(3);
                    if s[0].i() < s[1].i() {
                        block = 442;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("从图库删除")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[7].clone();
                    s[6] = local[2].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind33",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)Ljava/lang/Runnable;",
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
                    block = 442;
                }
                442 => {
                    s[0] = local[7].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"show", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.editFraming(Lapp/kabewe/engine/Sheet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_editFraming__Lapp_kabewe_engine_Sheet_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    env.call(Static, c"app/kabewe/engine/DisplayFit", c"edit", c"(Lapp/kabewe/engine/Home;I)V", Void, 0, &[s[0].0, s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.editName(Lapp/kabewe/engine/Sheet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_editName__Lapp_kabewe_engine_Sheet_2I(env: Env, this: usize, a0: usize, a1: i32) -> () {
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"input", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.organizeItem(Lapp/kabewe/engine/Sheet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_organizeItem__Lapp_kabewe_engine_Sheet_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"java/util/BitSet", c"clear", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    env.call(Virtual, c"java/util/BitSet", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Library", c"manage", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.enqueueItem(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_enqueueItem__Lapp_kabewe_engine_Sheet_2Ljava_util_BitSet_2(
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"enqueue", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.detachItem(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_detachItem__Lapp_kabewe_engine_Sheet_2Ljava_util_BitSet_2(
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"detachSelected", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.removeItem(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_removeItem__Lapp_kabewe_engine_Sheet_2Ljava_util_BitSet_2(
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"remove", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.play(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_play__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"members",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = env.text16("请先在图库多选壁纸加入此组。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 37;
                    continue;
                }
                14 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = int(0);
                    s[1] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[2] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[],
                    )?;
                    s[3] = env.text16("scope")?;
                    s[4] = local[1].clone();
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    s[3] = env.text16("only")?;
                    s[4] = int(0);
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putBoolean",
                        c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    s[3] = env.text16("custom")?;
                    s[4] = int(0);
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putBoolean",
                        c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Core",
                        c"set",
                        c"(ILandroid/content/SharedPreferences$Editor;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Home", c"go", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 37;
                }
                37 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.name(Ljava/lang/String;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_name__Ljava_lang_String_2Z(env: Env, this: usize, a0: usize, a1: u8) -> () {
    let result=env.finish((||->R{
let mut local:[V;4]=core::array::from_fn(|_|bits(0));let mut s:[V;6]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
local[1]=bits(a0 as u64);
local[2]=bits(a1 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=env.alloc(c"android/widget/EditText")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Library",c"a",c"Lapp/kabewe/engine/Home;",Object,s[2].p(),None)?;
env.call(Special,c"android/widget/EditText",c"<init>",c"(Landroid/content/Context;)V",Void,s[1].p(),&[s[2].0])?;
local[3]=s[0].clone();
s[0]=local[3].clone();
env.call(Virtual,c"android/widget/EditText",c"setSingleLine",c"()V",Void,s[0].p(),&[])?;
s[0]=local[3].clone();
s[1]=env.text16("最多 24 个字符")?;
env.call(Virtual,c"android/widget/EditText",c"setHint",c"(Ljava/lang/CharSequence;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[3].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Library",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[1].p(),None)?;
env.call(Virtual,c"android/widget/EditText",c"setHintTextColor",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[3].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Library",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Theme",c"textPrimary",c"I",Int,s[1].p(),None)?;
env.call(Virtual,c"android/widget/EditText",c"setTextColor",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[3].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Library",c"p",c"Landroid/content/SharedPreferences;",Object,s[1].p(),None)?;
s[2]=local[1].clone();
s[3]=env.text16("")?;
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
env.call(Virtual,c"android/widget/EditText",c"setText",c"(Ljava/lang/CharSequence;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[3].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Library",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[2]=int(20);
s[1]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[1].p(),&[s[2].0])?;
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Library",c"a",c"Lapp/kabewe/engine/Home;",Object,s[2].p(),None)?;
s[3]=int(12);
s[2]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[2].p(),&[s[3].0])?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Library",c"a",c"Lapp/kabewe/engine/Home;",Object,s[3].p(),None)?;
s[4]=int(20);
s[3]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[3].p(),&[s[4].0])?;
s[4]=local[0].clone();
s[4]=env.field(false,c"app/kabewe/engine/Library",c"a",c"Lapp/kabewe/engine/Home;",Object,s[4].p(),None)?;
s[5]=int(12);
s[4]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[4].p(),&[s[5].0])?;
env.call(Virtual,c"android/widget/EditText",c"setPadding",c"(IIII)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Library",c"a",c"Lapp/kabewe/engine/Home;",Object,s[2].p(),None)?;
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=local[1].clone();
s[2]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[2].p(),&[])?;
if s[2].i()==0{block=62;continue;}
s[2]=env.text16("新建")?;
block=64;continue;
},
62=>{
s[2]=env.text16("重命名")?;
block=64;
},
64=>{
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=env.text16("画册")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[3].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setView",c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("取消")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setNegativeButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=local[2].clone();
if s[1].i()==0{block=79;continue;}
s[1]=env.text16("保存并加入")?;
block=81;continue;
},
79=>{
s[1]=env.text16("保存")?;
block=81;
},
81=>{
s[2]=local[0].clone();
s[3]=local[3].clone();
s[4]=local[1].clone();
s[5]=local[2].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Library",c"bind34",c"(Lapp/kabewe/engine/Library;Landroid/widget/EditText;Ljava/lang/String;Z)Landroid/content/DialogInterface$OnClickListener;",Object,0,&[s[2].0,s[3].0,s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"show",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Library.saveAlbumName(Landroid/widget/EditText;Ljava/lang/String;Ljava/lang/String;ZLandroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_saveAlbumName__Landroid_widget_EditText_2Ljava_lang_String_2Ljava_lang_String_2ZLandroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: u8,
    a4: usize,
    a5: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 11] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        local[4] = bits(a3 as u64);
        local[5] = bits(a4 as u64);
        local[6] = bits(a5 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/widget/EditText", c"getText", c"()Landroid/text/Editable;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"android/text/Editable", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[7] = s[0].clone();
                    s[0] = local[7].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 13;
                        continue;
                    }
                    s[0] = local[7].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"length", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(24);
                    if s[0].i() <= s[1].i() {
                        block = 19;
                        continue;
                    }
                    block = 13;
                }
                13 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = env.text16("名称需要 1 到 24 个字符。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                19 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"keys",
                        c"(Landroid/content/SharedPreferences;)Ljava/util/List;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[8] = s[0].clone();
                    s[0] = local[8].clone();
                    s[0] = env.call(Virtual, c"java/util/List", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[9] = s[0].clone();
                    block = 27;
                }
                27 => {
                    s[0] = local[9].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 58;
                        continue;
                    }
                    s[0] = local[9].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/String")?;
                    local[10] = s[0].clone();
                    s[0] = local[10].clone();
                    s[1] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"startsWith", c"(Ljava/lang/String;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 56;
                        continue;
                    }
                    s[0] = local[10].clone();
                    s[1] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 56;
                        continue;
                    }
                    s[0] = local[7].clone();
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = local[10].clone();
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
                    s[0] = env.call(Virtual, c"java/lang/String", c"equalsIgnoreCase", c"(Ljava/lang/String;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 56;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = env.text16("名称已存在。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                56 => {
                    block = 27;
                    continue;
                }
                58 => {
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 71;
                        continue;
                    }
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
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
                    s[1] = env.call(Static, c"java/util/UUID", c"randomUUID", c"()Ljava/util/UUID;", Object, 0, &[])?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/Object;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    block = 73;
                    continue;
                }
                71 => {
                    s[0] = local[3].clone();
                    block = 73;
                }
                73 => {
                    local[9] = s[0].clone();
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 82;
                        continue;
                    }
                    s[0] = local[8].clone();
                    s[1] = local[9].clone();
                    s[0] = env.call(Virtual, c"java/util/List", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 82;
                }
                82 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[1] = local[9].clone();
                    s[2] = local[7].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("groups")?;
                    s[2] = env.alloc(c"java/util/HashSet")?;
                    s[3] = s[2].clone();
                    s[4] = local[8].clone();
                    env.call(Special, c"java/util/HashSet", c"<init>", c"(Ljava/util/Collection;)V", Void, s[3].p(), &[s[4].0])?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putStringSet",
                        c"(Ljava/lang/String;Ljava/util/Set;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[4].clone();
                    if s[0].i() == 0 {
                        block = 105;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[9].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[2].p(), None)?;
                    s[3] = int(1);
                    env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"change",
                        c"(Lapp/kabewe/engine/Core;Ljava/lang/String;Ljava/util/BitSet;Z)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    block = 105;
                }
                105 => {
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 111;
                        continue;
                    }
                    s[0] = local[4].clone();
                    if s[0].i() == 0 {
                        block = 125;
                        continue;
                    }
                    block = 111;
                }
                111 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("已保存 ")?;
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
                    s[3] = local[9].clone();
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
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
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 129;
                    continue;
                }
                125 => {
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 129;
                }
                129 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.delete(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_delete__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("删除")?;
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
                    s[3] = local[1].clone();
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16("？")?;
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
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setTitle",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("图库文件会保留。使用此画册的定时收集将停止，正在轮播此画册时将切回全库。")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setMessage",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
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
                    s[1] = env.text16("删除")?;
                    s[2] = local[0].clone();
                    s[3] = local[1].clone();
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind35",
                        c"(Lapp/kabewe/engine/Library;Ljava/lang/String;)Landroid/content/DialogInterface$OnClickListener;",
                        Object,
                        0,
                        &[s[2].0, s[3].0],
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
// Library.deleteAlbumConfirmed(Ljava/lang/String;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_deleteAlbumConfirmed__Ljava_lang_String_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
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
                            s[0] = env.class(c"app/kabewe/engine/Core")?;
                            s[1] = s[0].clone();
                            local[4] = s[1].clone();
                            env.monitor(s[0].p(), true)?;
                            block = 5;
                        }
                        5 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                            s[1] = local[1].clone();
                            env.call(
                                Static,
                                c"app/kabewe/engine/Collector",
                                c"stopFor",
                                c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)V",
                                Void,
                                0,
                                &[s[0].0, s[1].0],
                            )?;
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Library",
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
                            local[5] = s[0].clone();
                            s[0] = local[5].clone();
                            s[1] = local[1].clone();
                            s[0] = env.call(Virtual, c"java/util/List", c"remove", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                            s[0] = bits(0);
                            s[0] = local[0].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Library",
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
                            s[2] = env.text16("tree:")?;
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
                            s[1] = env.text16("groups")?;
                            s[2] = env.alloc(c"java/util/HashSet")?;
                            s[3] = s[2].clone();
                            s[4] = local[5].clone();
                            env.call(Special, c"java/util/HashSet", c"<init>", c"(Ljava/util/Collection;)V", Void, s[3].p(), &[s[4].0])?;
                            s[0] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putStringSet",
                                c"(Ljava/lang/String;Ljava/util/Set;)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            local[6] = s[0].clone();
                            s[0] = local[1].clone();
                            s[1] = local[0].clone();
                            s[1] = env.field(
                                false,
                                c"app/kabewe/engine/Library",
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
                                block = 60;
                                continue;
                            }
                            s[0] = local[6].clone();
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
                            block = 60;
                        }
                        60 => {
                            s[0] = local[6].clone();
                            env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[4].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 65;
                        }
                        65 => {
                            block = 74;
                            continue;
                        }
                        67 => {
                            local[7] = s[0].clone();
                            s[0] = local[4].clone();
                            env.monitor(s[0].p(), false)?;
                            block = 71;
                        }
                        71 => {
                            s[0] = local[7].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        74 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                            s[1] = local[1].clone();
                            s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() == 0 {
                                block = 90;
                                continue;
                            }
                            s[0] = local[0].clone();
                            s[1] = env.text16("")?;
                            env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[1] = env.text16("")?;
                            env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                            s[1] = int(0);
                            env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                            block = 90;
                        }
                        90 => {
                            s[0] = local[0].clone();
                            s[1] = env.text16("画册已删除，图库图片已保留")?;
                            env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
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
            if (5..65).contains(&block) {
                s[0] = ex;
                block = 67;
                continue;
            }
            if (67..71).contains(&block) {
                s[0] = ex;
                block = 67;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Library.manage(Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_manage__Z(env: Env, this: usize, a0: u8) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 13] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"card",
                        c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.text16("01  /  LIBRARY")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"tag",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[1].clone();
                    if s[1].i() == 0 {
                        block = 27;
                        continue;
                    }
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("整理 ")?;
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
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[2].p(), &[])?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张壁纸")?;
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
                    block = 29;
                    continue;
                }
                27 => {
                    s[1] = env.text16("我的画册")?;
                    block = 29;
                }
                29 => {
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setTitle",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[2].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"setView",
                        c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("完成")?;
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
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[2] = local[2].clone();
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16("＋ 新建画册")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[3].clone();
                    s[6] = local[1].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind36",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;Z)Ljava/lang/Runnable;",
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
                    s[0] = local[1].clone();
                    if s[0].i() != 0 {
                        block = 66;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = env.text16("全部壁纸")?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[3].p(), &[])?;
                    s[4] = local[0].clone();
                    s[5] = local[3].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind37",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;)Ljava/lang/Runnable;",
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
                    block = 66;
                }
                66 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    local[4] = s[0].clone();
                    block = 72;
                }
                72 => {
                    s[0] = local[4].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 220;
                        continue;
                    }
                    s[0] = local[4].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/String")?;
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Library", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = local[5].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"members",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[7] = s[0].clone();
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[0].clone();
                    s[2] = local[5].clone();
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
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
                    s[1] = env.text16("  ")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[7].clone();
                    s[1] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[1].p(), &[])?;
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[8] = s[0].clone();
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 181;
                        continue;
                    }
                    s[0] = local[7].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"clone", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/util/BitSet")?;
                    local[9] = s[0].clone();
                    s[0] = local[9].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"java/util/BitSet", c"and", c"(Ljava/util/BitSet;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = local[8].clone();
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = env.text16(" · 已含 ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[9].clone();
                    s[4] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[4].p(), &[])?;
                    s[3] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[3].p(), &[s[4].0])?;
                    s[3] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[3].p(), &[])?;
                    s[4] = int(13);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[5].p(), None)?;
                    s[5] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[5].p(), None)?;
                    s[5] = env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[5].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    s[3] = int(48);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = int(2);
                    s[0] = env.array(Bool, s[0].i(), None)?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(1);
                    env.at(Bool, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = int(0);
                    env.at(Bool, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[10] = s[0].clone();
                    s[0] = int(0);
                    local[11] = s[0].clone();
                    block = 151;
                }
                151 => {
                    s[0] = local[11].clone();
                    s[1] = int(2);
                    if s[0].i() >= s[1].i() {
                        block = 179;
                        continue;
                    }
                    s[0] = local[10].clone();
                    s[1] = local[11].clone();
                    s[0] = env.at(Bool, s[0].p(), s[1].i(), None)?;
                    local[12] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = local[12].clone();
                    if s[2].i() == 0 {
                        block = 166;
                        continue;
                    }
                    s[2] = env.text16("加入")?;
                    block = 168;
                    continue;
                }
                166 => {
                    s[2] = env.text16("移出")?;
                    block = 168;
                }
                168 => {
                    s[3] = local[12].clone();
                    s[4] = local[0].clone();
                    s[5] = local[5].clone();
                    s[6] = local[12].clone();
                    s[7] = local[3].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind38",
                        c"(Lapp/kabewe/engine/Library;Ljava/lang/String;ZLapp/kabewe/engine/Sheet;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[4].0, s[5].0, s[6].0, s[7].0],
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
                    local[11] = int(local[11].i().wrapping_add(1));
                    block = 151;
                    continue;
                }
                179 => {
                    block = 218;
                    continue;
                }
                181 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = local[8].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[3].p(), None)?;
                    s[4] = local[5].clone();
                    s[3] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[3].p(), &[s[4].0])?;
                    s[4] = local[0].clone();
                    s[5] = local[3].clone();
                    s[6] = local[5].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind39",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;Ljava/lang/String;)Ljava/lang/Runnable;",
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = env.text16("改名")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[3].clone();
                    s[6] = local[5].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind40",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;Ljava/lang/String;)Ljava/lang/Runnable;",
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = env.text16("删除")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[3].clone();
                    s[6] = local[5].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"bind41",
                        c"(Lapp/kabewe/engine/Library;Lapp/kabewe/engine/Sheet;Ljava/lang/String;)Ljava/lang/Runnable;",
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
                    block = 218;
                }
                218 => {
                    block = 72;
                    continue;
                }
                220 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[3] = env.text16("图片可属于多个画册。长按图库图片可快速整理。")?;
                    s[4] = int(13);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Library", c"a", c"Lapp/kabewe/engine/Home;", Object, s[5].p(), None)?;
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
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"show", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.manageAction36(Lapp/kabewe/engine/Sheet;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_manageAction36__Lapp_kabewe_engine_Sheet_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: u8,
) -> () {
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    s[2] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"name", c"(Ljava/lang/String;Z)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.manageAction37(Lapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_manageAction37__Lapp_kabewe_engine_Sheet_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.updateMembership(Ljava/lang/String;ZLapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_updateMembership__Ljava_lang_String_2ZLapp_kabewe_engine_Sheet_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: u8,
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
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"c", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[2].p(), None)?;
                    s[3] = local[2].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"change",
                        c"(Lapp/kabewe/engine/Core;Ljava/lang/String;Ljava/util/BitSet;Z)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[3].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("已更新 ")?;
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
                    s[3] = local[1].clone();
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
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
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.openAlbum(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_openAlbum__Lapp_kabewe_engine_Sheet_2Ljava_lang_String_2(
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.renameAlbum(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_renameAlbum__Lapp_kabewe_engine_Sheet_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = int(0);
                    env.call(Virtual, c"app/kabewe/engine/Library", c"name", c"(Ljava/lang/String;Z)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.confirmDeleteAlbum(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_confirmDeleteAlbum__Lapp_kabewe_engine_Sheet_2Ljava_lang_String_2(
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"delete", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.lambda$manage$25(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024manage_0002425__Lapp_kabewe_engine_Sheet_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"confirmDeleteAlbum",
                        c"(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V",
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
// Library.lambda$manage$24(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024manage_0002424__Lapp_kabewe_engine_Sheet_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"renameAlbum",
                        c"(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V",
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
// Library.lambda$manage$23(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024manage_0002423__Lapp_kabewe_engine_Sheet_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"openAlbum",
                        c"(Lapp/kabewe/engine/Sheet;Ljava/lang/String;)V",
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
// Library.lambda$manage$22(Ljava/lang/String;ZLapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024manage_0002422__Ljava_lang_String_2ZLapp_kabewe_engine_Sheet_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: u8,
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
                        c"app/kabewe/engine/Library",
                        c"updateMembership",
                        c"(Ljava/lang/String;ZLapp/kabewe/engine/Sheet;)V",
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
// Library.lambda$manage$21(Lapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024manage_0002421__Lapp_kabewe_engine_Sheet_2(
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
                        c"app/kabewe/engine/Library",
                        c"manageAction37",
                        c"(Lapp/kabewe/engine/Sheet;)V",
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
// Library.lambda$manage$20(Lapp/kabewe/engine/Sheet;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024manage_0002420__Lapp_kabewe_engine_Sheet_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: u8,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"manageAction36",
                        c"(Lapp/kabewe/engine/Sheet;Z)V",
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
// Library.lambda$delete$19(Ljava/lang/String;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024delete_0002419__Ljava_lang_String_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                        c"app/kabewe/engine/Library",
                        c"deleteAlbumConfirmed",
                        c"(Ljava/lang/String;Landroid/content/DialogInterface;I)V",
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
// Library.lambda$name$18(Landroid/widget/EditText;Ljava/lang/String;ZLandroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024name_0002418__Landroid_widget_EditText_2Ljava_lang_String_2ZLandroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
    a3: usize,
    a4: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        local[4] = bits(a3 as u64);
        local[5] = bits(a4 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.text16("a:")?;
                    s[3] = local[2].clone();
                    s[4] = local[3].clone();
                    s[5] = local[4].clone();
                    s[6] = local[5].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"saveAlbumName",
                        c"(Landroid/widget/EditText;Ljava/lang/String;Ljava/lang/String;ZLandroid/content/DialogInterface;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.lambda$details$17(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024details_0002417__Lapp_kabewe_engine_Sheet_2Ljava_util_BitSet_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"removeItem",
                        c"(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V",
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
// Library.lambda$details$16(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024details_0002416__Lapp_kabewe_engine_Sheet_2Ljava_util_BitSet_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"detachItem",
                        c"(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V",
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
// Library.lambda$details$15(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024details_0002415__Lapp_kabewe_engine_Sheet_2Ljava_util_BitSet_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"enqueueItem",
                        c"(Lapp/kabewe/engine/Sheet;Ljava/util/BitSet;)V",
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
// Library.lambda$details$14(Lapp/kabewe/engine/Sheet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024details_0002414__Lapp_kabewe_engine_Sheet_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"organizeItem",
                        c"(Lapp/kabewe/engine/Sheet;I)V",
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
// Library.lambda$details$13(Lapp/kabewe/engine/Sheet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024details_0002413__Lapp_kabewe_engine_Sheet_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"editName",
                        c"(Lapp/kabewe/engine/Sheet;I)V",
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
// Library.lambda$details$12(Lapp/kabewe/engine/Sheet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024details_0002412__Lapp_kabewe_engine_Sheet_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"editFraming",
                        c"(Lapp/kabewe/engine/Sheet;I)V",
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
// Library.lambda$batch$11(Lapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024batch_0002411__Lapp_kabewe_engine_Sheet_2(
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
                        c"app/kabewe/engine/Library",
                        c"batchAction27",
                        c"(Lapp/kabewe/engine/Sheet;)V",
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
// Library.lambda$batch$10(Lapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024batch_0002410__Lapp_kabewe_engine_Sheet_2(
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
                        c"app/kabewe/engine/Library",
                        c"batchAction26",
                        c"(Lapp/kabewe/engine/Sheet;)V",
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
// Library.lambda$batch$9(ZLapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024batch_000249__ZLapp_kabewe_engine_Sheet_2(
    env: Env,
    this: usize,
    a0: u8,
    a1: usize,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"batchAction25",
                        c"(ZLapp/kabewe/engine/Sheet;)V",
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
// Library.lambda$removeInBackground$8(ILjava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024removeInBackground_000248__ILjava_util_BitSet_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
) -> () {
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
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"finishRemoval",
                        c"(ILjava/util/BitSet;)V",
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
// Library.lambda$confirmRemoval$7(Ljava/util/BitSet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024confirmRemoval_000247__Ljava_util_BitSet_2(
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
                        c"app/kabewe/engine/Library",
                        c"removeInBackground",
                        c"(Ljava/util/BitSet;)V",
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
// Library.lambda$remove$6(Ljava/util/BitSet;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024remove_000246__Ljava_util_BitSet_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                        c"app/kabewe/engine/Library",
                        c"confirmRemoval",
                        c"(Ljava/util/BitSet;Landroid/content/DialogInterface;I)V",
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
// Library.lambda$detachSelected$5(Ljava/util/BitSet;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024detachSelected_000245__Ljava_util_BitSet_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                        c"app/kabewe/engine/Library",
                        c"detachConfirmed",
                        c"(Ljava/util/BitSet;Landroid/content/DialogInterface;I)V",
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
// Library.lambda$tools$4(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024tools_000244__I(env: Env, this: usize, a0: i32) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Library", c"cycleSort", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.lambda$input$3(Landroid/widget/EditText;ILapp/kabewe/engine/Sheet;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024input_000243__Landroid_widget_EditText_2ILapp_kabewe_engine_Sheet_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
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
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"submitInput",
                        c"(Landroid/widget/EditText;ILapp/kabewe/engine/Sheet;Landroid/view/View;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Library.lambda$sorted$2(Ljava/lang/Object;)J
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024sorted_000242__Ljava_lang_Object_2(env: Env, this: usize, a0: usize) -> i64 {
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
                    env.cast(s[1].p(), c"java/lang/Integer")?;
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Library", c"modifiedAt", c"(Ljava/lang/Integer;)J", Long, s[0].p(), &[s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i64
}
// Library.lambda$sorted$1(Ljava/lang/Integer;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024sorted_000241__Ljava_lang_Integer_2(
    env: Env,
    this: usize,
    a0: usize,
) -> usize {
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
                        c"app/kabewe/engine/Library",
                        c"itemName",
                        c"(Ljava/lang/Integer;)Ljava/lang/String;",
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
// Library.lambda$keys$0(Landroid/content/SharedPreferences;Ljava/lang/Object;)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Library_lambda_00024keys_000240__Landroid_content_SharedPreferences_2Ljava_lang_Object_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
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
                    env.cast(s[1].p(), c"java/lang/String")?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"keysAction0",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
