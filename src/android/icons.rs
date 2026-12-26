use super::jni::{Kind::*, Mode::*, *};
// Icons$Glyph.values()[Lapp/kabewe/engine/Icons$Glyph;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_00024Glyph_values__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"$VALUES", c"[Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    s[0] = env.call(Virtual, c"[Lapp/kabewe/engine/Icons$Glyph;", c"clone", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"[Lapp/kabewe/engine/Icons$Glyph;")?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Icons$Glyph.valueOf(Ljava/lang/String;)Lapp/kabewe/engine/Icons$Glyph;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_00024Glyph_valueOf__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.class(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"java/lang/Enum",
                        c"valueOf",
                        c"(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    env.cast(s[0].p(), c"app/kabewe/engine/Icons$Glyph")?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Icons$Glyph.$values()[Lapp/kabewe/engine/Icons$Glyph;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_00024Glyph__00024values__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(18);
                    s[0] = env.array(Object, s[0].i(), Some(c"app/kabewe/engine/Icons$Glyph"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"brandStar", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"gallery", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"batches", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"settings", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(4);
                    s[3] = env.field(true, c"app/kabewe/engine/Icons$Glyph", c"shield", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(5);
                    s[3] = env.field(true, c"app/kabewe/engine/Icons$Glyph", c"search", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(6);
                    s[3] = env.field(true, c"app/kabewe/engine/Icons$Glyph", c"close", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(7);
                    s[3] = env.field(true, c"app/kabewe/engine/Icons$Glyph", c"check", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(8);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"multiSelect", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(9);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"folderLock", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(10);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"refresh", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(11);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"history", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(12);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"activity", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(13);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"palette", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(14);
                    s[3] = env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"externalLink",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        None,
                    )?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(15);
                    s[3] = env.field(true, c"app/kabewe/engine/Icons$Glyph", c"eye", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(16);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"chevronDown", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(17);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"chevronUp", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Icons$Glyph.rustStatic()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_00024Glyph_rustStatic__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("brandStar")?;
                    s[3] = int(0);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"brandStar",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("gallery")?;
                    s[3] = int(1);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"gallery", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("batches")?;
                    s[3] = int(2);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"batches", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("settings")?;
                    s[3] = int(3);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"settings",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("shield")?;
                    s[3] = int(4);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"shield", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("search")?;
                    s[3] = int(5);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"search", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("close")?;
                    s[3] = int(6);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"close", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("check")?;
                    s[3] = int(7);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"check", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("multiSelect")?;
                    s[3] = int(8);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"multiSelect",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("folderLock")?;
                    s[3] = int(9);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"folderLock",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("refresh")?;
                    s[3] = int(10);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"refresh", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("history")?;
                    s[3] = int(11);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"history", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("activity")?;
                    s[3] = int(12);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"activity",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("palette")?;
                    s[3] = int(13);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"palette", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("externalLink")?;
                    s[3] = int(14);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"externalLink",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("eye")?;
                    s[3] = int(15);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(true, c"app/kabewe/engine/Icons$Glyph", c"eye", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("chevronDown")?;
                    s[3] = int(16);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"chevronDown",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] = env.alloc(c"app/kabewe/engine/Icons$Glyph")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("chevronUp")?;
                    s[3] = int(17);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"<init>",
                        c"(Ljava/lang/String;I)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"chevronUp",
                        c"Lapp/kabewe/engine/Icons$Glyph;",
                        Object,
                        0,
                        Some(s[0].0),
                    )?;
                    s[0] =
                        env.call(Static, c"app/kabewe/engine/Icons$Glyph", c"$values", c"()[Lapp/kabewe/engine/Icons$Glyph;", Object, 0, &[])?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Icons$Glyph",
                        c"$VALUES",
                        c"[Lapp/kabewe/engine/Icons$Glyph;",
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
// Icons.rustInit(Lapp/kabewe/engine/Icons$Glyph;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_rustInit__Lapp_kabewe_engine_Icons_00024Glyph_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 11] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/graphics/Paint")?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    env.call(Special, c"android/graphics/Paint", c"<init>", c"(I)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/graphics/Path")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"android/graphics/Path", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = bits(1072902963);
                    env.call(Virtual, c"android/graphics/Paint", c"setStrokeWidth", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = env.field(true, c"android/graphics/Paint$Cap", c"ROUND", c"Landroid/graphics/Paint$Cap;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/graphics/Paint",
                        c"setStrokeCap",
                        c"(Landroid/graphics/Paint$Cap;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = env.field(true, c"android/graphics/Paint$Join", c"ROUND", c"Landroid/graphics/Paint$Join;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/graphics/Paint",
                        c"setStrokeJoin",
                        c"(Landroid/graphics/Paint$Join;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = env.field(true, c"android/graphics/Paint$Style", c"STROKE", c"Landroid/graphics/Paint$Style;", Object, 0, None)?;
                    env.call(Virtual, c"android/graphics/Paint", c"setStyle", c"(Landroid/graphics/Paint$Style;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Icons$Glyph", c"ordinal", c"()I", Int, s[0].p(), &[])?;
                    block = match s[0].i() {
                        0 => 37,
                        1 => 53,
                        2 => 114,
                        3 => 216,
                        4 => 293,
                        5 => 373,
                        6 => 400,
                        7 => 442,
                        8 => 472,
                        9 => 512,
                        10 => 617,
                        11 => 656,
                        12 => 723,
                        13 => 777,
                        14 => 826,
                        15 => 920,
                        16 => 946,
                        17 => 976,
                        _ => 1005,
                    };
                    continue;
                }
                37 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = env.field(true, c"android/graphics/Paint$Style", c"FILL", c"Landroid/graphics/Paint$Style;", Object, 0, None)?;
                    env.call(Virtual, c"android/graphics/Paint", c"setStyle", c"(Landroid/graphics/Paint$Style;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = bits(1092616192);
                    s[2] = bits(1095761920);
                    s[3] = bits(1092616192);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"star", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    s[0] = local[0].clone();
                    s[1] = bits(1100480512);
                    s[2] = bits(1084227584);
                    s[3] = bits(1082130432);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"star", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    block = 1005;
                    continue;
                }
                53 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = float(2.0);
                    s[2] = bits(1077936128);
                    s[3] = bits(1102053376);
                    s[4] = bits(1101529088);
                    s[5] = bits(1082130432);
                    s[6] = bits(1082130432);
                    s[7] = env.field(true, c"android/graphics/Path$Direction", c"CW", c"Landroid/graphics/Path$Direction;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"addRoundRect",
                        c"(FFFFFFLandroid/graphics/Path$Direction;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = bits(1098697933);
                    s[2] = bits(1091043328);
                    s[3] = bits(1070386381);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"circle", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(10);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1099431936);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1091567616);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1093664768);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1097859072);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1099431936);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(6);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(7);
                    s[4] = bits(1096810496);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(8);
                    s[4] = bits(1102053376);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(9);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                114 => {
                    s[0] = local[0].clone();
                    s[1] = int(10);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1088421888);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1102053376);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1088421888);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(6);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(7);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(8);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(9);
                    s[4] = bits(1088421888);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1099431936);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1102053376);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1099431936);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1102053376);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1102053376);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1099431936);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                216 => {
                    s[0] = local[0].clone();
                    s[1] = bits(1094713344);
                    s[2] = bits(1094713344);
                    s[3] = bits(1079194419);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"circle", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    s[0] = int(0);
                    local[3] = s[0].clone();
                    block = 224;
                }
                224 => {
                    s[0] = local[3].clone();
                    s[1] = int(32);
                    if s[0].i() >= s[1].i() {
                        block = 288;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[0] = double(s[0].i() as f64);
                    s[1] = bits(4602678819172646912);
                    s[0] = double(s[0].d() + s[1].d());
                    s[1] = bits(4614256656552045848);
                    s[0] = double(s[0].d() * s[1].d());
                    s[1] = bits(4625196817309499392);
                    s[0] = double(s[0].d() / s[1].d());
                    local[4] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = int(4);
                    if s[1].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[0] = bits(s[0].i().wrapping_rem(s[1].i()) as u64);
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = int(1);
                    if s[0].i() == s[1].i() {
                        block = 247;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[1] = int(2);
                    if s[0].i() != s[1].i() {
                        block = 250;
                        continue;
                    }
                    block = 247;
                }
                247 => {
                    s[0] = bits(1093140480);
                    block = 252;
                    continue;
                }
                250 => {
                    s[0] = bits(1090519040);
                    block = 252;
                }
                252 => {
                    local[7] = s[0].clone();
                    s[0] = local[4].clone();
                    s[0] = env.call(Static, c"java/lang/Math", c"cos", c"(D)D", Double, 0, &[s[0].0])?;
                    s[0] = float(s[0].d() as f32);
                    s[1] = local[7].clone();
                    s[0] = float(s[0].f() * s[1].f());
                    s[1] = bits(1094713344);
                    s[0] = float(s[0].f() + s[1].f());
                    local[8] = s[0].clone();
                    s[0] = local[7].clone();
                    s[1] = local[4].clone();
                    s[1] = env.call(Static, c"java/lang/Math", c"sin", c"(D)D", Double, 0, &[s[1].0])?;
                    s[1] = float(s[1].d() as f32);
                    s[0] = float(s[0].f() * s[1].f());
                    s[1] = bits(1094713344);
                    s[0] = float(s[0].f() + s[1].f());
                    local[9] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    local[10] = s[0].clone();
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 280;
                        continue;
                    }
                    s[0] = local[10].clone();
                    s[1] = local[8].clone();
                    s[2] = local[9].clone();
                    env.call(Virtual, c"android/graphics/Path", c"moveTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    block = 285;
                    continue;
                }
                280 => {
                    s[0] = local[10].clone();
                    s[1] = local[8].clone();
                    s[2] = local[9].clone();
                    env.call(Virtual, c"android/graphics/Path", c"lineTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    block = 285;
                }
                285 => {
                    local[3] = int(local[3].i().wrapping_add(1));
                    block = 224;
                    continue;
                }
                288 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"android/graphics/Path", c"close", c"()V", Void, s[0].p(), &[])?;
                    block = 1005;
                    continue;
                }
                293 => {
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1093664768);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1101529088);
                    s[2] = bits(1099956224);
                    s[3] = bits(1094713344);
                    s[4] = bits(1102053376);
                    env.call(Virtual, c"android/graphics/Path", c"quadTo", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1077936128);
                    s[2] = bits(1099956224);
                    s[3] = bits(1077936128);
                    s[4] = bits(1093664768);
                    env.call(Virtual, c"android/graphics/Path", c"quadTo", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1077936128);
                    s[2] = bits(1086324736);
                    env.call(Virtual, c"android/graphics/Path", c"lineTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"android/graphics/Path", c"close", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1090519040);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1093664768);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1097859072);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1098907648);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1091567616);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                373 => {
                    s[0] = local[0].clone();
                    s[1] = bits(1093140480);
                    s[2] = bits(1093140480);
                    s[3] = bits(1089470464);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"circle", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(4);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1098907648);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1098907648);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                400 => {
                    s[0] = local[0].clone();
                    s[1] = int(4);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(4);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                442 => {
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1082130432);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1092616192);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1101004800);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                472 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1077936128);
                    s[2] = bits(1077936128);
                    s[3] = bits(1101529088);
                    s[4] = bits(1101529088);
                    s[5] = bits(1084227584);
                    s[6] = bits(1084227584);
                    s[7] = env.field(true, c"android/graphics/Path$Direction", c"CW", c"Landroid/graphics/Path$Direction;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"addRoundRect",
                        c"(FFFFFFLandroid/graphics/Path$Direction;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1088421888);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1093664768);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1098907648);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1099431936);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1091567616);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                512 => {
                    s[0] = local[0].clone();
                    s[1] = int(20);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1092616192);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1101004800);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1082130432);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1101004800);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(6);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(7);
                    s[4] = bits(1084227584);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(8);
                    s[4] = bits(1082130432);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(9);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(10);
                    s[4] = bits(1091567616);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(11);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(12);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(13);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(14);
                    s[4] = bits(1101004800);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(15);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(16);
                    s[4] = bits(1102053376);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(17);
                    s[4] = bits(1090519040);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(18);
                    s[4] = bits(1102053376);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(19);
                    s[4] = bits(1092616192);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1095761920);
                    s[2] = bits(1096810496);
                    s[3] = bits(1102053376);
                    s[4] = bits(1101529088);
                    s[5] = float(2.0);
                    s[6] = float(2.0);
                    s[7] = env.field(true, c"android/graphics/Path$Direction", c"CW", c"Landroid/graphics/Path$Direction;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"addRoundRect",
                        c"(FFFFFFLandroid/graphics/Path$Direction;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1097859072);
                    s[2] = bits(1091567616);
                    s[3] = bits(1101004800);
                    s[4] = bits(1099956224);
                    s[5] = bits(1127481344);
                    s[6] = bits(1127481344);
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"addArc",
                        c"(FFFFFF)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    block = 1005;
                    continue;
                }
                617 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1077936128);
                    s[2] = bits(1077936128);
                    s[3] = bits(1101529088);
                    s[4] = bits(1101529088);
                    s[5] = bits(1092616192);
                    s[6] = bits(1133903872);
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"addArc",
                        c"(FFFFFF)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1090519040);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1097859072);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1090519040);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                656 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1077936128);
                    s[2] = bits(1077936128);
                    s[3] = bits(1101529088);
                    s[4] = bits(1101529088);
                    s[5] = bits(1129775104);
                    s[6] = bits(1134034944);
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"addArc",
                        c"(FFFFFF)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = float(2.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1091567616);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1090519040);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1091567616);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1088421888);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1098907648);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1097859072);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                723 => {
                    s[0] = local[0].clone();
                    s[1] = int(12);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = float(1.0);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1095761920);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1086324736);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1095761920);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1092616192);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(6);
                    s[4] = bits(1096810496);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(7);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(8);
                    s[4] = bits(1099956224);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(9);
                    s[4] = bits(1093664768);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(10);
                    s[4] = bits(1102577664);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(11);
                    s[4] = bits(1093664768);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                777 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1094713344);
                    s[2] = bits(1102053376);
                    env.call(Virtual, c"android/graphics/Path", c"moveTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(18446744072635809792);
                    s[2] = bits(1102053376);
                    s[3] = bits(18446744072627421184);
                    s[4] = float(2.0);
                    s[5] = bits(1094713344);
                    s[6] = float(2.0);
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"cubicTo",
                        c"(FFFFFF)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1103101952);
                    s[2] = float(2.0);
                    s[3] = bits(1104150528);
                    s[4] = bits(1097859072);
                    s[5] = bits(1099431936);
                    s[6] = bits(1097859072);
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"cubicTo",
                        c"(FFFFFF)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1092616192);
                    s[2] = bits(1096810496);
                    s[3] = bits(1100480512);
                    s[4] = bits(1102053376);
                    s[5] = bits(1094713344);
                    s[6] = bits(1102053376);
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"cubicTo",
                        c"(FFFFFF)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = bits(1088421888);
                    s[2] = bits(1093664768);
                    s[3] = float(1.0);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"circle", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    s[0] = local[0].clone();
                    s[1] = bits(1093664768);
                    s[2] = bits(1088421888);
                    s[3] = float(1.0);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"circle", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    s[0] = local[0].clone();
                    s[1] = bits(1098907648);
                    s[2] = bits(1090519040);
                    s[3] = float(1.0);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"circle", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    block = 1005;
                    continue;
                }
                826 => {
                    s[0] = local[0].clone();
                    s[1] = int(10);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1092616192);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1082130432);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1082130432);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(6);
                    s[4] = bits(1101004800);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(7);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(8);
                    s[4] = bits(1101004800);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(9);
                    s[4] = bits(1096810496);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1092616192);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1096810496);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1096810496);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(4);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1077936128);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1101529088);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1092616192);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                920 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = float(1.0);
                    s[2] = bits(1094713344);
                    env.call(Virtual, c"android/graphics/Path", c"moveTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1094713344);
                    s[2] = bits(18446744072640004096);
                    s[3] = bits(1102577664);
                    s[4] = bits(1094713344);
                    env.call(Virtual, c"android/graphics/Path", c"quadTo", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = bits(1094713344);
                    s[2] = bits(1104674816);
                    s[3] = float(1.0);
                    s[4] = bits(1094713344);
                    env.call(Virtual, c"android/graphics/Path", c"quadTo", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[0].clone();
                    s[1] = bits(1094713344);
                    s[2] = bits(1094713344);
                    s[3] = bits(1077936128);
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"circle", c"(FFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0])?;
                    block = 1005;
                    continue;
                }
                946 => {
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1084227584);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1091567616);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1098907648);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1100480512);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1091567616);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                    continue;
                }
                976 => {
                    s[0] = local[0].clone();
                    s[1] = int(6);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    s[4] = bits(1084227584);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    s[4] = bits(1097859072);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(2);
                    s[4] = bits(1094713344);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(3);
                    s[4] = bits(1090519040);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(4);
                    s[4] = bits(1100480512);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    s[2] = s[1].clone();
                    s[3] = int(5);
                    s[4] = bits(1097859072);
                    env.at(Float, s[2].p(), s[3].i(), Some(s[4].0))?;
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"line", c"([F)V", Void, s[0].p(), &[s[1].0])?;
                    block = 1005;
                }
                1005 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Icons.line([F)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_line___3F(env: Env, this: usize, a0: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = int(0);
                    s[1] = env.at(Float, s[1].p(), s[2].i(), None)?;
                    s[2] = local[1].clone();
                    s[3] = int(1);
                    s[2] = env.at(Float, s[2].p(), s[3].i(), None)?;
                    env.call(Virtual, c"android/graphics/Path", c"moveTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = int(2);
                    local[2] = s[0].clone();
                    block = 12;
                }
                12 => {
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    s[1] = env.length(s[1].p())?;
                    if s[0].i() >= s[1].i() {
                        block = 30;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[1] = env.at(Float, s[1].p(), s[2].i(), None)?;
                    s[2] = local[1].clone();
                    s[3] = local[2].clone();
                    s[4] = int(1);
                    s[3] = bits(s[3].i().wrapping_add(s[4].i()) as u64);
                    s[2] = env.at(Float, s[2].p(), s[3].i(), None)?;
                    env.call(Virtual, c"android/graphics/Path", c"lineTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    local[2] = int(local[2].i().wrapping_add(2));
                    block = 12;
                    continue;
                }
                30 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Icons.circle(FFF)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_circle__FFF(env: Env, this: usize, a0: f32, a1: f32, a2: f32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = float(a0);
        local[2] = float(a1);
        local[3] = float(a2);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = env.field(true, c"android/graphics/Path$Direction", c"CW", c"Landroid/graphics/Path$Direction;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"addCircle",
                        c"(FFFLandroid/graphics/Path$Direction;)V",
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
// Icons.star(FFF)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_star__FFF(env: Env, this: usize, a0: f32, a1: f32, a2: f32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = float(a0);
        local[2] = float(a1);
        local[3] = float(a2);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[2].clone();
                    s[1] = local[3].clone();
                    s[0] = float(s[0].f() - s[1].f());
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = local[4].clone();
                    env.call(Virtual, c"android/graphics/Path", c"moveTo", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = bits(1042536202);
                    s[1] = local[3].clone();
                    s[0] = float(s[0].f() * s[1].f());
                    local[5] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[5].clone();
                    s[0] = float(s[0].f() + s[1].f());
                    local[6] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[5].clone();
                    s[0] = float(s[0].f() - s[1].f());
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = local[7].clone();
                    s[3] = local[1].clone();
                    s[4] = local[3].clone();
                    s[3] = float(s[3].f() + s[4].f());
                    s[4] = local[2].clone();
                    env.call(Virtual, c"android/graphics/Path", c"quadTo", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[2].clone();
                    s[1] = local[5].clone();
                    s[0] = float(s[0].f() + s[1].f());
                    local[8] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = local[8].clone();
                    s[3] = local[1].clone();
                    s[4] = local[2].clone();
                    s[5] = local[3].clone();
                    s[4] = float(s[4].f() + s[5].f());
                    env.call(Virtual, c"android/graphics/Path", c"quadTo", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[1].clone();
                    s[1] = local[5].clone();
                    s[0] = float(s[0].f() - s[1].f());
                    local[9] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = local[9].clone();
                    s[2] = local[8].clone();
                    s[3] = local[1].clone();
                    s[4] = local[3].clone();
                    s[3] = float(s[3].f() - s[4].f());
                    s[4] = local[2].clone();
                    env.call(Virtual, c"android/graphics/Path", c"quadTo", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    s[1] = local[9].clone();
                    s[2] = local[7].clone();
                    s[3] = local[1].clone();
                    s[4] = local[4].clone();
                    env.call(Virtual, c"android/graphics/Path", c"quadTo", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"android/graphics/Path", c"close", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Icons.draw(Landroid/graphics/Canvas;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_draw__Landroid_graphics_Canvas_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Icons", c"getBounds", c"()Landroid/graphics/Rect;", Object, s[0].p(), &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Canvas", c"save", c"()I", Int, s[0].p(), &[])?;
                    s[0] = bits(0);
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[1] = env.field(false, c"android/graphics/Rect", c"left", c"I", Int, s[1].p(), None)?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = local[2].clone();
                    s[2] = env.field(false, c"android/graphics/Rect", c"top", c"I", Int, s[2].p(), None)?;
                    s[2] = float(s[2].i() as f32);
                    env.call(Virtual, c"android/graphics/Canvas", c"translate", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[1] = env.call(Virtual, c"android/graphics/Rect", c"width", c"()I", Int, s[1].p(), &[])?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = bits(1103101952);
                    s[1] = float(s[1].f() / s[2].f());
                    s[2] = local[2].clone();
                    s[2] = env.call(Virtual, c"android/graphics/Rect", c"height", c"()I", Int, s[2].p(), &[])?;
                    s[2] = float(s[2].i() as f32);
                    s[3] = bits(1103101952);
                    s[2] = float(s[2].f() / s[3].f());
                    env.call(Virtual, c"android/graphics/Canvas", c"scale", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Icons", c"path", c"Landroid/graphics/Path;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[2].p(), None)?;
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawPath",
                        c"(Landroid/graphics/Path;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[1].clone();
                    env.call(Virtual, c"android/graphics/Canvas", c"restore", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Icons.setAlpha(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_setAlpha__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"android/graphics/Paint", c"setAlpha", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"invalidateSelf", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Icons.setColorFilter(Landroid/graphics/ColorFilter;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_setColorFilter__Landroid_graphics_ColorFilter_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Icons", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/graphics/Paint",
                        c"setColorFilter",
                        c"(Landroid/graphics/ColorFilter;)Landroid/graphics/ColorFilter;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Icons", c"invalidateSelf", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Icons.getOpacity()I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Icons_getOpacity__(env: Env, this: usize) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(-3);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
