use super::jni::{Kind::*, Mode::*, *};
// Discover$Item.rustInit(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_00024Item_rustInit__Ljava_lang_String_2Ljava_lang_String_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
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
                    env.field(false, c"app/kabewe/engine/Discover$Item", c"title", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/Discover$Item", c"thumb", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/Discover$Item", c"url", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.rustInit(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_rustInit__Lapp_kabewe_engine_Home_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/util/ArrayList")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Discover", c"results", c"Ljava/util/ArrayList;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/util/LinkedHashSet")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/util/LinkedHashSet", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("先浏览缩略图，再选择想要收藏的作品。")?;
                    env.field(false, c"app/kabewe/engine/Discover", c"note", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/util/HashMap")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/util/HashMap", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Discover", c"views", c"Ljava/util/HashMap;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Discover", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = env.text16("provider")?;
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
                    s[2] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[2] = env.length(s[2].p())?;
                    s[1] = env.call(Static, c"app/kabewe/engine/Policy", c"source", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[3] = env.text16("period")?;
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
                    s[1] = env.call(Static, c"app/kabewe/engine/Policy", c"periodIndex", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Discover", c"period", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = env.text16("portrait")?;
                    s[3] = int(0);
                    s[1] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getBoolean",
                        c"(Ljava/lang/String;Z)Z",
                        Bool,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Discover", c"phone", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = env.text16("query")?;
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
                    env.field(false, c"app/kabewe/engine/Discover", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.read(Ljava/lang/String;)[B
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_read__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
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
                            block = 9;
                        }
                        9 => {
                            s[0] = local[1].clone();
                            s[1] = local[2].clone();
                            s[2] = bits(2097152);
                            env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"transfer",
                                c"(Ljava/io/InputStream;Ljava/io/OutputStream;I)V",
                                Void,
                                0,
                                &[s[0].0, s[1].0, s[2].0],
                            )?;
                            s[0] = local[2].clone();
                            s[0] = env.call(Virtual, c"java/io/ByteArrayOutputStream", c"toByteArray", c"()[B", Object, s[0].p(), &[])?;
                            local[3] = s[0].clone();
                            s[0] = local[2].clone();
                            env.call(Virtual, c"java/io/ByteArrayOutputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[1].clone();
                            if s[0].p() == 0 {
                                block = 23;
                                continue;
                            }
                            s[0] = local[1].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 23;
                        }
                        23 => {
                            s[0] = local[3].clone();
                            block = 25;
                        }
                        25 => {
                            return Ok(s[0].clone());
                        }
                        27 => {
                            local[3] = s[0].clone();
                            block = 29;
                        }
                        29 => {
                            s[0] = local[2].clone();
                            env.call(Virtual, c"java/io/ByteArrayOutputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 32;
                        }
                        32 => {
                            block = 39;
                            continue;
                        }
                        34 => {
                            local[4] = s[0].clone();
                            s[0] = local[3].clone();
                            s[1] = local[4].clone();
                            env.call(
                                Virtual,
                                c"java/lang/Throwable",
                                c"addSuppressed",
                                c"(Ljava/lang/Throwable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 39;
                        }
                        39 => {
                            s[0] = local[3].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        42 => {
                            local[2] = s[0].clone();
                            s[0] = local[1].clone();
                            if s[0].p() == 0 {
                                block = 56;
                                continue;
                            }
                            block = 46;
                        }
                        46 => {
                            s[0] = local[1].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 49;
                        }
                        49 => {
                            block = 56;
                            continue;
                        }
                        51 => {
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
                            block = 56;
                        }
                        56 => {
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
            if (9..25).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 27;
                continue;
            }
            if (29..32).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 34;
                continue;
            }
            if (4..25).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 42;
                continue;
            }
            if (27..42).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 42;
                continue;
            }
            if (46..49).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 51;
                continue;
            }
            return Err(ex);
        }
    })());
    result as usize
}
// Discover.excluded(Ljava/lang/String;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_excluded__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16(
                        "(?s).*(【(神代類|天馬司|東雲彰人|青柳冬弥|鏡音レン|KAITO|輝矢宗氏)】|\\b(male_focus|1boy solo|solo 1boy)\\b).*",
                    )?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"matches", c"(Ljava/lang/String;)Z", Bool, s[0].p(), &[s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Discover.search(IIZLjava/lang/String;I)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_search__IIZLjava_lang_String_2I(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: u8,
    a3: usize,
    a4: i32,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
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
                    s[1] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[1] = env.length(s[1].p())?;
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"source", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                    s[1] = local[0].clone();
                    if s[0].i() == s[1].i() {
                        block = 12;
                        continue;
                    }
                    s[0] = env.alloc(c"java/io/IOException")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("Unknown provider")?;
                    env.call(Special, c"java/io/IOException", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                }
                12 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[1] = env.call(Static, c"app/kabewe/engine/Policy", c"periodIndex", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Discover",
                        c"rawSearch",
                        c"(IIZLjava/lang/String;I)Ljava/util/ArrayList;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] =
                        env.field(true, c"app/kabewe/engine/Transport", c"prefs", c"Landroid/content/SharedPreferences;", Object, 0, None)?;
                    if s[0].p() == 0 {
                        block = 33;
                        continue;
                    }
                    s[0] =
                        env.field(true, c"app/kabewe/engine/Transport", c"prefs", c"Landroid/content/SharedPreferences;", Object, 0, None)?;
                    s[1] = env.text16("skipMale")?;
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
                        block = 33;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[1] = env.call(Static, c"app/kabewe/engine/Discover", c"bind0", c"()Ljava/util/function/Predicate;", Object, 0, &[])?;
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
                    block = 33;
                }
                33 => {
                    s[0] = local[5].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Discover.rawSearch(IIZLjava/lang/String;I)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_rawSearch__IIZLjava_lang_String_2I(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: u8,
    a3: usize,
    a4: i32,
) -> usize {
    let result=env.finish((||->R{
let mut local:[V;21]=core::array::from_fn(|_|bits(0));let mut s:[V;10]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
local[4]=bits(a4 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=env.alloc(c"java/util/ArrayList")?;
s[1]=s[0].clone();
env.call(Special,c"java/util/ArrayList",c"<init>",c"()V",Void,s[1].p(),&[])?;
local[7]=s[0].clone();
s[0]=local[0].clone();
s[1]=int(5);
if s[0].i()<s[1].i(){block=13;continue;}
s[0]=local[0].clone();
s[1]=local[3].clone();
s[2]=local[4].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Catalog",c"browse",c"(ILjava/lang/String;I)Ljava/util/ArrayList;",Object,0,&[s[0].0,s[1].0,s[2].0])?;
return Ok(s[0].clone());
},
13=>{
s[0]=local[0].clone();
if s[0].i()==0{block=556;continue;}
s[0]=local[0].clone();
s[1]=int(1);
if s[0].i()==s[1].i(){block=442;continue;}
s[0]=local[0].clone();
s[1]=int(3);
if s[0].i()==s[1].i(){block=294;continue;}
s[0]=local[0].clone();
s[1]=int(4);
if s[0].i()!=s[1].i(){block=195;continue;}


s[2]=env.alloc(c"java/lang/StringBuilder")?;
s[3]=s[2].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[3]=env.text16("https://haowallpaper.com/")?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[3]=local[4].clone();
if s[3].i()!=0{block=36;continue;}
s[3]=env.text16("")?;
block=47;continue;
},
36=>{
s[3]=env.alloc(c"java/lang/StringBuilder")?;
s[4]=s[3].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[4].p(),&[])?;
s[4]=env.text16("?page=")?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=local[4].clone();
s[5]=int(1);
s[4]=bits(s[4].i().wrapping_add(s[5].i()) as u64);
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[3].p(),&[])?;
block=47;
},
47=>{
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[2].p(),&[])?;
s[2]=env.call(Static,c"app/kabewe/engine/Discover",c"read",c"(Ljava/lang/String;)[B",Object,0,&[s[2].0])?;

s[0]=env.decode_utf8(s[2].p())?;
local[8]=s[0].clone();
s[0]=env.text16("<script type=\"application/ld[+]json\">(.*?)</script>")?;
s[1]=int(32);
s[0]=env.call(Static,c"java/util/regex/Pattern",c"compile",c"(Ljava/lang/String;I)Ljava/util/regex/Pattern;",Object,0,&[s[0].0,s[1].0])?;
s[1]=local[8].clone();
s[0]=env.call(Virtual,c"java/util/regex/Pattern",c"matcher",c"(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;",Object,s[0].p(),&[s[1].0])?;
local[9]=s[0].clone();
block=60;
},
60=>{
s[0]=local[9].clone();
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"find",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=193;continue;}
s[0]=env.alloc(c"org/json/JSONObject")?;
s[1]=s[0].clone();
s[2]=local[9].clone();
s[3]=int(1);
s[2]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[2].p(),&[s[3].0])?;
env.call(Special,c"org/json/JSONObject",c"<init>",c"(Ljava/lang/String;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=env.text16("mainEntity")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optJSONObject",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[10]=s[0].clone();
s[0]=local[10].clone();
if s[0].p()==0{block=191;continue;}
s[0]=local[10].clone();
s[1]=env.text16("itemListElement")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optJSONArray",c"(Ljava/lang/String;)Lorg/json/JSONArray;",Object,s[0].p(),&[s[1].0])?;
s[1]=s[0].clone();
local[5]=s[1].clone();
if s[0].p()==0{block=191;continue;}
s[0]=int(0);
local[11]=s[0].clone();
block=83;
},
83=>{
s[0]=local[11].clone();
s[1]=local[5].clone();
s[1]=env.call(Virtual,c"org/json/JSONArray",c"length",c"()I",Int,s[1].p(),&[])?;
if s[0].i()>=s[1].i(){block=191;continue;}
s[0]=local[7].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"size",c"()I",Int,s[0].p(),&[])?;
s[1]=int(12);
if s[0].i()>=s[1].i(){block=191;continue;}
s[0]=local[5].clone();
s[1]=local[11].clone();
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[12]=s[0].clone();
s[0]=local[12].clone();
s[1]=env.text16("image")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[13]=s[0].clone();
s[0]=local[12].clone();
s[1]=env.text16("name")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("「哲风壁纸」")?;
s[2]=env.text16("")?;
s[0]=env.call(Virtual,c"java/lang/String",c"replace",c"(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
local[14]=s[0].clone();
s[0]=local[13].clone();
s[1]=env.text16("https://img.haowallpaper.com/cache_file/")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=188;continue;}
s[0]=local[14].clone();
s[1]=env.field(true,c"java/util/Locale",c"ROOT",c"Ljava/util/Locale;",Object,0,None)?;
s[0]=env.call(Virtual,c"java/lang/String",c"toLowerCase",c"(Ljava/util/Locale;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[3].clone();
s[2]=env.field(true,c"java/util/Locale",c"ROOT",c"Ljava/util/Locale;",Object,0,None)?;
s[1]=env.call(Virtual,c"java/lang/String",c"toLowerCase",c"(Ljava/util/Locale;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"contains",c"(Ljava/lang/CharSequence;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=188;continue;}
s[0]=local[13].clone();
s[1]=int(46);
s[0]=env.call(Virtual,c"java/lang/String",c"lastIndexOf",c"(I)I",Int,s[0].p(),&[s[1].0])?;
s[1]=s[0].clone();
local[6]=s[1].clone();
s[1]=local[13].clone();
s[2]=int(47);
s[1]=env.call(Virtual,c"java/lang/String",c"lastIndexOf",c"(I)I",Int,s[1].p(),&[s[2].0])?;
if s[0].i()<=s[1].i(){block=188;continue;}
s[0]=local[13].clone();
s[1]=int(0);
s[2]=local[6].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"substring",c"(II)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
local[15]=s[0].clone();
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=local[15].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("_s240q80.webp")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[16]=s[0].clone();
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=local[15].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("_s320q80.webp")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[17]=s[0].clone();
s[0]=local[8].clone();
s[1]=local[17].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"contains",c"(Ljava/lang/CharSequence;)Z",Bool,s[0].p(),&[s[1].0])?;
local[18]=s[0].clone();
s[0]=local[8].clone();
s[1]=local[16].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"contains",c"(Ljava/lang/CharSequence;)Z",Bool,s[0].p(),&[s[1].0])?;
local[19]=s[0].clone();
s[0]=local[18].clone();
if s[0].i()!=0{block=163;continue;}
s[0]=local[19].clone();
if s[0].i()==0{block=188;continue;}
block=163;
},
163=>{
s[0]=local[18].clone();
if s[0].i()!=0{block=168;continue;}
s[0]=local[16].clone();
local[17]=s[0].clone();
block=168;
},
168=>{
s[0]=env.alloc(c"app/kabewe/engine/Discover$Item")?;
s[1]=s[0].clone();
s[2]=local[14].clone();
s[3]=local[17].clone();
s[4]=local[13].clone();
env.call(Special,c"app/kabewe/engine/Discover$Item",c"<init>",c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",Void,s[1].p(),&[s[2].0,s[3].0,s[4].0])?;
local[20]=s[0].clone();
s[0]=local[18].clone();
if s[0].i()==0{block=183;continue;}
s[0]=local[19].clone();
if s[0].i()==0{block=183;continue;}
s[0]=local[20].clone();
s[1]=local[16].clone();
env.field(false,c"app/kabewe/engine/Discover$Item",c"alternate",c"Ljava/lang/String;",Object,s[0].p(),Some(s[1].0))?;
block=183;
},
183=>{
s[0]=local[7].clone();
s[1]=local[20].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
block=188;
},
188=>{
local[11]=int(local[11].i().wrapping_add(1));
block=83;continue;
},
191=>{
block=60;continue;
},
193=>{
block=650;continue;
},
195=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("https://wallhaven.cc/api/v1/search?categories=010&purity=100&sorting=toplist&page=")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[4].clone();
s[2]=int(1);
s[1]=bits(s[1].i().wrapping_add(s[2].i()) as u64);
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[3].clone();
s[1]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[1].p(),&[])?;
if s[1].i()==0{block=210;continue;}
s[1]=env.text16("")?;
block=221;continue;
},
210=>{
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("&q=")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[3].clone();
s[3]=env.text16("UTF-8")?;
s[2]=env.call(Static,c"java/net/URLEncoder",c"encode",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,0,&[s[2].0,s[3].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
block=221;
},
221=>{
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
s[0]=env.call(Static,c"app/kabewe/engine/Core",c"json",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,0,&[s[0].0])?;
s[1]=env.text16("data")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONArray",c"(Ljava/lang/String;)Lorg/json/JSONArray;",Object,s[0].p(),&[s[1].0])?;
local[8]=s[0].clone();
s[0]=int(0);
local[9]=s[0].clone();
block=230;
},
230=>{
s[0]=local[9].clone();
s[1]=local[8].clone();
s[1]=env.call(Virtual,c"org/json/JSONArray",c"length",c"()I",Int,s[1].p(),&[])?;
if s[0].i()>=s[1].i(){block=292;continue;}
s[0]=local[7].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"size",c"()I",Int,s[0].p(),&[])?;
s[1]=int(12);
if s[0].i()>=s[1].i(){block=292;continue;}
s[0]=local[8].clone();
s[1]=local[9].clone();
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[10]=s[0].clone();
s[0]=local[10].clone();
s[1]=env.text16("thumbs")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONObject",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("small")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[11]=s[0].clone();
s[0]=local[10].clone();
s[1]=env.text16("path")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[12]=s[0].clone();
s[0]=env.text16("sfw")?;
s[1]=local[10].clone();
s[2]=env.text16("purity")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=289;continue;}
s[0]=local[11].clone();
s[1]=env.text16("https://th.wallhaven.cc/")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=289;continue;}
s[0]=local[12].clone();
s[1]=env.text16("https://w.wallhaven.cc/full/")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=289;continue;}
s[0]=local[7].clone();
s[1]=env.alloc(c"app/kabewe/engine/Discover$Item")?;
s[2]=s[1].clone();
s[3]=env.alloc(c"java/lang/StringBuilder")?;
s[4]=s[3].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[4].p(),&[])?;
s[4]=local[10].clone();
s[5]=env.text16("resolution")?;
s[4]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[4].p(),&[s[5].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=env.text16(" · ")?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=local[10].clone();
s[5]=env.text16("id")?;
s[4]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[4].p(),&[s[5].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[3].p(),&[])?;
s[4]=local[11].clone();
s[5]=local[12].clone();
env.call(Special,c"app/kabewe/engine/Discover$Item",c"<init>",c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",Void,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
block=289;
},
289=>{
local[9]=int(local[9].i().wrapping_add(1));
block=230;continue;
},
292=>{
block=650;continue;
},
294=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("https://www.pixiv.net/ranking.php?mode=")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=int(3);
s[1]=env.array(Object,s[1].i(),Some(c"java/lang/String"))?;
s[2]=s[1].clone();
s[3]=int(0);
s[4]=env.text16("daily")?;
env.at(Object,s[2].p(),s[3].i(),Some(s[4].0))?;
s[2]=s[1].clone();
s[3]=int(1);
s[4]=env.text16("weekly")?;
env.at(Object,s[2].p(),s[3].i(),Some(s[4].0))?;
s[2]=s[1].clone();
s[3]=int(2);
s[4]=env.text16("monthly")?;
env.at(Object,s[2].p(),s[3].i(),Some(s[4].0))?;
s[2]=int(2);
s[3]=local[1].clone();
s[2]=env.call(Static,c"java/lang/Math",c"min",c"(II)I",Int,0,&[s[2].0,s[3].0])?;
s[1]=env.at(Object,s[1].p(),s[2].i(),None)?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("&content=illust&format=json")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[4].clone();
if s[1].i()==0{block=334;continue;}
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("&p=")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[4].clone();
s[3]=int(1);
s[2]=bits(s[2].i().wrapping_add(s[3].i()) as u64);
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
block=336;continue;
},
334=>{
s[1]=env.text16("")?;
block=336;
},
336=>{
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
s[0]=env.call(Static,c"app/kabewe/engine/Core",c"json",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,0,&[s[0].0])?;
s[1]=env.text16("contents")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getJSONArray",c"(Ljava/lang/String;)Lorg/json/JSONArray;",Object,s[0].p(),&[s[1].0])?;
local[8]=s[0].clone();
s[0]=int(0);
local[9]=s[0].clone();
block=345;
},
345=>{
s[0]=local[9].clone();
s[1]=local[8].clone();
s[1]=env.call(Virtual,c"org/json/JSONArray",c"length",c"()I",Int,s[1].p(),&[])?;
if s[0].i()>=s[1].i(){block=440;continue;}
s[0]=local[7].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"size",c"()I",Int,s[0].p(),&[])?;
s[1]=int(12);
if s[0].i()>=s[1].i(){block=440;continue;}
s[0]=local[8].clone();
s[1]=local[9].clone();
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[10]=s[0].clone();
s[0]=local[10].clone();
s[1]=env.text16("illust_content_type")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optJSONObject",c"(Ljava/lang/String;)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[11]=s[0].clone();
s[0]=local[10].clone();
s[1]=env.text16("is_masked")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optBoolean",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=437;continue;}
s[0]=local[11].clone();
if s[0].p()==0{block=437;continue;}
s[0]=local[11].clone();
s[1]=env.text16("sexual")?;
s[2]=int(1);
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optInt",c"(Ljava/lang/String;I)I",Int,s[0].p(),&[s[1].0,s[2].0])?;
if s[0].i()!=0{block=437;continue;}
s[0]=local[11].clone();
s[1]=env.text16("grotesque")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optBoolean",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=437;continue;}
s[0]=local[11].clone();
s[1]=env.text16("violent")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optBoolean",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=437;continue;}
s[0]=local[11].clone();
s[1]=env.text16("lo")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optBoolean",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()!=0{block=437;continue;}
s[0]=local[10].clone();
s[1]=env.text16("url")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[12]=s[0].clone();
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=local[10].clone();
s[2]=env.text16("title")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" · ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[10].clone();
s[2]=env.text16("user_name")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[13]=s[0].clone();
s[0]=local[12].clone();
s[1]=env.text16("https://i.pximg.net/")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=437;continue;}
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=local[13].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[10].clone();
s[2]=env.text16("tags")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
s[1]=env.field(true,c"java/util/Locale",c"ROOT",c"Ljava/util/Locale;",Object,0,None)?;
s[0]=env.call(Virtual,c"java/lang/String",c"toLowerCase",c"(Ljava/util/Locale;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[3].clone();
s[2]=env.field(true,c"java/util/Locale",c"ROOT",c"Ljava/util/Locale;",Object,0,None)?;
s[1]=env.call(Virtual,c"java/lang/String",c"toLowerCase",c"(Ljava/util/Locale;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"contains",c"(Ljava/lang/CharSequence;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=437;continue;}
s[0]=local[7].clone();
s[1]=env.alloc(c"app/kabewe/engine/Discover$Item")?;
s[2]=s[1].clone();
s[3]=local[13].clone();
s[4]=local[12].clone();
s[5]=local[12].clone();
s[6]=env.text16("/c/[0-9]+x[0-9]+/")?;
s[7]=env.text16("/")?;
s[5]=env.call(Virtual,c"java/lang/String",c"replaceFirst",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[5].p(),&[s[6].0,s[7].0])?;
env.call(Special,c"app/kabewe/engine/Discover$Item",c"<init>",c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",Void,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
block=437;
},
437=>{
local[9]=int(local[9].i().wrapping_add(1));
block=345;continue;
},
440=>{
block=650;continue;
},
442=>{
s[0]=env.alloc(c"org/json/JSONArray")?;
s[1]=s[0].clone();


s[4]=env.alloc(c"java/lang/StringBuilder")?;
s[5]=s[4].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[5].p(),&[])?;
s[5]=env.text16("https://konachan.net/post.json?limit=12&page=")?;
s[4]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[4].p(),&[s[5].0])?;
s[5]=local[4].clone();
s[6]=int(1);
s[5]=bits(s[5].i().wrapping_add(s[6].i()) as u64);
s[4]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[4].p(),&[s[5].0])?;
s[5]=env.text16("&tags=")?;
s[4]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[4].p(),&[s[5].0])?;
s[5]=env.alloc(c"java/lang/StringBuilder")?;
s[6]=s[5].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[6].p(),&[])?;
s[6]=env.text16("rating:safe")?;
s[5]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[5].p(),&[s[6].0])?;
s[6]=local[3].clone();
s[6]=env.call(Virtual,c"java/lang/String",c"trim",c"()Ljava/lang/String;",Object,s[6].p(),&[])?;
s[6]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[6].p(),&[])?;
if s[6].i()==0{block=469;continue;}
s[6]=env.text16("")?;
block=482;continue;
},
469=>{
s[6]=env.alloc(c"java/lang/StringBuilder")?;
s[7]=s[6].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[7].p(),&[])?;
s[7]=env.text16(" ")?;
s[6]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[6].p(),&[s[7].0])?;
s[7]=local[3].clone();
s[7]=env.call(Virtual,c"java/lang/String",c"trim",c"()Ljava/lang/String;",Object,s[7].p(),&[])?;
s[8]=int(32);
s[9]=int(95);
s[7]=env.call(Virtual,c"java/lang/String",c"replace",c"(CC)Ljava/lang/String;",Object,s[7].p(),&[s[8].0,s[9].0])?;
s[6]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[6].p(),&[s[7].0])?;
s[6]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[6].p(),&[])?;
block=482;
},
482=>{
s[5]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[5].p(),&[s[6].0])?;
s[5]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[5].p(),&[])?;
s[6]=env.text16("UTF-8")?;
s[5]=env.call(Static,c"java/net/URLEncoder",c"encode",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,0,&[s[5].0,s[6].0])?;
s[4]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[4].p(),&[s[5].0])?;
s[4]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[4].p(),&[])?;
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"read",c"(Ljava/lang/String;)[B",Object,0,&[s[4].0])?;

s[2]=env.decode_utf8(s[4].p())?;
env.call(Special,c"org/json/JSONArray",c"<init>",c"(Ljava/lang/String;)V",Void,s[1].p(),&[s[2].0])?;
local[8]=s[0].clone();
s[0]=int(0);
local[9]=s[0].clone();
block=496;
},
496=>{
s[0]=local[9].clone();
s[1]=local[8].clone();
s[1]=env.call(Virtual,c"org/json/JSONArray",c"length",c"()I",Int,s[1].p(),&[])?;
if s[0].i()>=s[1].i(){block=554;continue;}
s[0]=local[8].clone();
s[1]=local[9].clone();
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[10]=s[0].clone();
s[0]=local[10].clone();
s[1]=env.text16("preview_url")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[11]=s[0].clone();
s[0]=local[10].clone();
s[1]=env.text16("jpeg_url")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[12]=s[0].clone();
s[0]=env.text16("s")?;
s[1]=local[10].clone();
s[2]=env.text16("rating")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=551;continue;}
s[0]=local[11].clone();
s[1]=env.text16("https://konachan.net/data/preview/")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=551;continue;}
s[0]=local[12].clone();
s[1]=env.text16("https://konachan.net/image/")?;
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=551;continue;}
s[0]=local[7].clone();
s[1]=env.alloc(c"app/kabewe/engine/Discover$Item")?;
s[2]=s[1].clone();
s[3]=env.alloc(c"java/lang/StringBuilder")?;
s[4]=s[3].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[4].p(),&[])?;
s[4]=env.text16("Konachan #")?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=local[10].clone();
s[5]=env.text16("id")?;
s[4]=env.call(Virtual,c"org/json/JSONObject",c"getInt",c"(Ljava/lang/String;)I",Int,s[4].p(),&[s[5].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=env.text16(" · ")?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=local[10].clone();
s[5]=env.text16("tags")?;
s[4]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[4].p(),&[s[5].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[3].p(),&[])?;
s[4]=local[11].clone();
s[5]=local[12].clone();
env.call(Special,c"app/kabewe/engine/Discover$Item",c"<init>",c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",Void,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
block=551;
},
551=>{
local[9]=int(local[9].i().wrapping_add(1));
block=496;continue;
},
554=>{
block=650;continue;
},
556=>{
s[0]=env.text16("data-src=\"(https://i[0-9]\\.wp\\.com/(anihonetwallpaper\\.com/image/[a-zA-Z0-9_./%+-]+)-[0-9]+x[0-9]+(\\.jpg))\"[^\\n]{0,600}?title=\"([^\"]+)\"")?;
s[0]=env.call(Static,c"java/util/regex/Pattern",c"compile",c"(Ljava/lang/String;)Ljava/util/regex/Pattern;",Object,0,&[s[0].0])?;


s[3]=env.alloc(c"java/lang/StringBuilder")?;
s[4]=s[3].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[4].p(),&[])?;
s[4]=env.text16("https://anihonetwallpaper.com/ranking-")?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=env.field(true,c"app/kabewe/engine/Discover",c"PERIOD",c"[Ljava/lang/String;",Object,0,None)?;
s[5]=local[1].clone();
s[4]=env.at(Object,s[4].p(),s[5].i(),None)?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=local[2].clone();
if s[4].i()==0{block=574;continue;}
s[4]=env.text16("-sp")?;
block=576;continue;
},
574=>{
s[4]=env.text16("-imgpc")?;
block=576;
},
576=>{
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[3].p(),&[])?;
s[3]=env.call(Static,c"app/kabewe/engine/Discover",c"read",c"(Ljava/lang/String;)[B",Object,0,&[s[3].0])?;

s[1]=env.decode_utf8(s[3].p())?;
s[0]=env.call(Virtual,c"java/util/regex/Pattern",c"matcher",c"(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;",Object,s[0].p(),&[s[1].0])?;
local[8]=s[0].clone();
s[0]=int(0);
local[9]=s[0].clone();
block=586;
},
586=>{
s[0]=local[8].clone();
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"find",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=650;continue;}
s[0]=local[7].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"size",c"()I",Int,s[0].p(),&[])?;
s[1]=int(12);
if s[0].i()>=s[1].i(){block=650;continue;}
s[0]=local[3].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=607;continue;}
s[0]=local[8].clone();
s[1]=int(4);
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.field(true,c"java/util/Locale",c"ROOT",c"Ljava/util/Locale;",Object,0,None)?;
s[0]=env.call(Virtual,c"java/lang/String",c"toLowerCase",c"(Ljava/util/Locale;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[3].clone();
s[2]=env.field(true,c"java/util/Locale",c"ROOT",c"Ljava/util/Locale;",Object,0,None)?;
s[1]=env.call(Virtual,c"java/lang/String",c"toLowerCase",c"(Ljava/util/Locale;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"contains",c"(Ljava/lang/CharSequence;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=586;continue;}
block=607;
},
607=>{
s[0]=local[9].clone();
s[1]=int(1);
s[0]=bits(s[0].i().wrapping_add(s[1].i()) as u64);
local[10]=s[0].clone();
s[0]=local[9].clone();
s[1]=local[4].clone();
s[2]=int(12);
s[1]=bits(s[1].i().wrapping_mul(s[2].i()) as u64);
if s[0].i()<s[1].i(){block=646;continue;}
s[0]=local[7].clone();
s[1]=env.alloc(c"app/kabewe/engine/Discover$Item")?;
s[2]=s[1].clone();
s[3]=local[8].clone();
s[4]=int(4);
s[3]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[3].p(),&[s[4].0])?;
s[4]=local[8].clone();
s[5]=int(1);
s[4]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[4].p(),&[s[5].0])?;
s[5]=env.text16("https://i[0-9][.]wp[.]com/")?;
s[6]=env.text16("https://")?;
s[4]=env.call(Virtual,c"java/lang/String",c"replaceFirst",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[4].p(),&[s[5].0,s[6].0])?;
s[5]=env.alloc(c"java/lang/StringBuilder")?;
s[6]=s[5].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[6].p(),&[])?;
s[6]=env.text16("https://")?;
s[5]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[5].p(),&[s[6].0])?;
s[6]=local[8].clone();
s[7]=int(2);
s[6]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[6].p(),&[s[7].0])?;
s[5]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[5].p(),&[s[6].0])?;
s[6]=local[8].clone();
s[7]=int(3);
s[6]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[6].p(),&[s[7].0])?;
s[5]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[5].p(),&[s[6].0])?;
s[5]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[5].p(),&[])?;
env.call(Special,c"app/kabewe/engine/Discover$Item",c"<init>",c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",Void,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
block=646;
},
646=>{
s[0]=local[10].clone();
local[9]=s[0].clone();
block=586;continue;
},
650=>{
s[0]=local[7].clone();
return Ok(s[0].clone());
},_=>unreachable!()}}
})());
    result as usize
}
// Discover.update()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_update__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    s[1] = int(3);
                    if s[0].i() == s[1].i() {
                        block = 12;
                        continue;
                    }
                    block = 10;
                }
                10 => {
                    return Ok(bits(0));
                }
                12 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.resetResults()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_resetResults__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = s[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"token", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    env.field(false, c"app/kabewe/engine/Discover", c"token", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"java/util/LinkedHashSet", c"clear", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"results", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"java/util/ArrayList", c"clear", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"views", c"Ljava/util/HashMap;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"java/util/HashMap", c"clear", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Discover", c"page", c"I", Int, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.clear()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_clear__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"resetResults", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("选择条件后点「浏览」加载作品。")?;
                    env.field(false, c"app/kabewe/engine/Discover", c"note", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"update", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.request(ILjava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_request__ILjava_lang_String_2(env: Env, this: usize, a0: i32, a1: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    block = 8;
                }
                8 => {
                    return Ok(bits(0));
                }
                10 => {
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"length", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(60);
                    if s[0].i() > s[1].i() {
                        block = 19;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = env.text16(":")?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"contains", c"(Ljava/lang/CharSequence;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 25;
                        continue;
                    }
                    block = 19;
                }
                19 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = env.text16("请输入不超过 60 字的作品名或单个关键词。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                25 => {
                    s[0] = local[1].clone();
                    if s[0].i() != 0 {
                        block = 35;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"query", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 35;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"resetResults", c"()V", Void, s[0].p(), &[])?;
                    block = 35;
                }
                35 => {
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/Discover", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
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
                    s[1] = env.text16("query")?;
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
                    s[1] = env.text16("provider")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[2].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("period")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Discover", c"period", c"I", Int, s[2].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("portrait")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Discover", c"phone", c"Z", Bool, s[2].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putBoolean",
                        c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("正在读取 ")?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[3].p(), None)?;
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16("…")?;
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
                    env.field(false, c"app/kabewe/engine/Discover", c"note", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"update", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[1].clone();
                    local[3] = s[0].clone();
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"NET", c"Ljava/util/concurrent/ExecutorService;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Discover",
                        c"bind1",
                        c"(Lapp/kabewe/engine/Discover;Ljava/lang/String;I)Ljava/lang/Runnable;",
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
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.searchInBackground(Ljava/lang/String;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_searchInBackground__Ljava_lang_String_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[1] = env.field(false, c"app/kabewe/engine/Discover", c"period", c"I", Int, s[1].p(), None)?;
                            s[2] = local[0].clone();
                            s[2] = env.field(false, c"app/kabewe/engine/Discover", c"phone", c"Z", Bool, s[2].p(), None)?;
                            s[3] = local[1].clone();
                            s[4] = local[2].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Discover",
                                c"search",
                                c"(IIZLjava/lang/String;I)Ljava/util/ArrayList;",
                                Object,
                                0,
                                &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                            )?;
                            local[3] = s[0].clone();
                            s[0] = local[2].clone();
                            local[4] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[2] = local[3].clone();
                            s[3] = local[4].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Discover",
                                c"bind2",
                                c"(Lapp/kabewe/engine/Discover;Ljava/util/ArrayList;I)Ljava/lang/Runnable;",
                                Object,
                                0,
                                &[s[1].0, s[2].0, s[3].0],
                            )?;
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/Home",
                                c"runOnUiThread",
                                c"(Ljava/lang/Runnable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 21;
                        }
                        21 => {
                            block = 31;
                            continue;
                        }
                        23 => {
                            local[3] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[2] = local[3].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Discover",
                                c"bind3",
                                c"(Lapp/kabewe/engine/Discover;Ljava/lang/Exception;)Ljava/lang/Runnable;",
                                Object,
                                0,
                                &[s[1].0, s[2].0],
                            )?;
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/Home",
                                c"runOnUiThread",
                                c"(Ljava/lang/Runnable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 31;
                        }
                        31 => {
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
            if (1..21).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 23;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Discover.showResults(Ljava/util/ArrayList;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_showResults__Ljava_util_ArrayList_2I(env: Env, this: usize, a0: usize, a1: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 9;
                        continue;
                    }
                    return Ok(bits(0));
                }
                9 => {
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[1].p(), &[])?;
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"replaceResults", c"(II)Z", Bool, 0, &[s[0].0, s[1].0])?;
                    if s[0].i() == 0 {
                        block = 25;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"resetResults", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/Discover", c"page", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"results", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"addAll", c"(Ljava/util/Collection;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 25;
                }
                25 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"isEmpty", c"()Z", Bool, s[1].p(), &[])?;
                    if s[1].i() == 0 {
                        block = 37;
                        continue;
                    }
                    s[1] = local[2].clone();
                    if s[1].i() != 0 {
                        block = 34;
                        continue;
                    }
                    s[1] = env.text16("本页没有符合条件的作品，试试其他关键词或榜单。")?;
                    block = 55;
                    continue;
                }
                34 => {
                    s[1] = env.text16("没有更多结果，已保留当前页。")?;
                    block = 55;
                    continue;
                }
                37 => {
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("第 ")?;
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
                    s[3] = int(1);
                    s[2] = bits(s[2].i().wrapping_add(s[3].i()) as u64);
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 页  ·  ")?;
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
                    s[2] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[2].p(), &[])?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 项，点按图片多选")?;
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
                    block = 55;
                }
                55 => {
                    env.field(false, c"app/kabewe/engine/Discover", c"note", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"update", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    block = 62;
                }
                62 => {
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 72;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    s[1] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[1].p(), &[])?;
                    env.cast(s[1].p(), c"app/kabewe/engine/Discover$Item")?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Discover",
                        c"preload",
                        c"(Lapp/kabewe/engine/Discover$Item;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    block = 62;
                    continue;
                }
                72 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.showRequestError(Ljava/lang/Exception;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_showRequestError__Ljava_lang_Exception_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[3].p(), None)?;
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16(" · ")?;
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
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Transport",
                        c"error",
                        c"(Ljava/lang/Exception;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[2].0],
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
                    env.field(false, c"app/kabewe/engine/Discover", c"note", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"update", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.preload(Lapp/kabewe/engine/Discover$Item;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_preload__Lapp_kabewe_engine_Discover_00024Item_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"token", c"I", Int, s[0].p(), None)?;
                    local[2] = s[0].clone();
                    s[0] =
                        env.field(true, c"app/kabewe/engine/Discover", c"thumbs", c"Ljava/util/concurrent/ExecutorService;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[3] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Discover",
                        c"bind4",
                        c"(Lapp/kabewe/engine/Discover;ILapp/kabewe/engine/Discover$Item;)Ljava/lang/Runnable;",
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
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.loadPreview(ILapp/kabewe/engine/Discover$Item;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_loadPreview__ILapp_kabewe_engine_Discover_00024Item_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[1].clone();
                            s[1] = local[0].clone();
                            s[1] = env.field(false, c"app/kabewe/engine/Discover", c"token", c"I", Int, s[1].p(), None)?;
                            if s[0].i() == s[1].i() {
                                block = 8;
                                continue;
                            }
                            block = 6;
                        }
                        6 => {
                            return Ok(bits(0));
                        }
                        8 => {
                            s[0] = local[2].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover$Item", c"thumb", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Discover",
                                c"decode",
                                c"(Ljava/lang/String;)Landroid/graphics/Bitmap;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            local[3] = s[0].clone();
                            block = 13;
                        }
                        13 => {
                            block = 27;
                            continue;
                        }
                        15 => {
                            local[4] = s[0].clone();
                            s[0] = local[2].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Discover$Item",
                                c"alternate",
                                c"Ljava/lang/String;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            if s[0].p() != 0 {
                                block = 22;
                                continue;
                            }
                            s[0] = local[4].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        22 => {
                            s[0] = local[2].clone();
                            s[0] = env.field(
                                false,
                                c"app/kabewe/engine/Discover$Item",
                                c"alternate",
                                c"Ljava/lang/String;",
                                Object,
                                s[0].p(),
                                None,
                            )?;
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Discover",
                                c"decode",
                                c"(Ljava/lang/String;)Landroid/graphics/Bitmap;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            local[3] = s[0].clone();
                            block = 27;
                        }
                        27 => {
                            s[0] = local[3].clone();
                            local[4] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[2] = local[2].clone();
                            s[3] = local[4].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Discover",
                                c"bind5",
                                c"(Lapp/kabewe/engine/Discover;Lapp/kabewe/engine/Discover$Item;Landroid/graphics/Bitmap;)Ljava/lang/Runnable;",
                                Object,
                                0,
                                &[s[1].0, s[2].0, s[3].0],
                            )?;
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/Home",
                                c"runOnUiThread",
                                c"(Ljava/lang/Runnable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 37;
                        }
                        37 => {
                            block = 47;
                            continue;
                        }
                        39 => {
                            local[4] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[2] = local[2].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Discover",
                                c"bind6",
                                c"(Lapp/kabewe/engine/Discover;Lapp/kabewe/engine/Discover$Item;)Ljava/lang/Runnable;",
                                Object,
                                0,
                                &[s[1].0, s[2].0],
                            )?;
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/Home",
                                c"runOnUiThread",
                                c"(Ljava/lang/Runnable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 47;
                        }
                        47 => {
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
            if (8..13).contains(&block) && env.instance(ex.p(), c"java/io/IOException")? {
                s[0] = ex;
                block = 15;
                continue;
            }
            if (1..6).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 39;
                continue;
            }
            if (8..37).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 39;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Discover.showPreview(Lapp/kabewe/engine/Discover$Item;Landroid/graphics/Bitmap;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_showPreview__Lapp_kabewe_engine_Discover_00024Item_2Landroid_graphics_Bitmap_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"results", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 12;
                        continue;
                    }
                    block = 10;
                }
                10 => {
                    return Ok(bits(0));
                }
                12 => {
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Discover$Item",
                        c"preview",
                        c"Landroid/graphics/Bitmap;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"views", c"Ljava/util/HashMap;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"java/util/HashMap",
                        c"get",
                        c"(Ljava/lang/Object;)Ljava/lang/Object;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    env.cast(s[0].p(), c"android/widget/ImageView")?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    if s[0].p() == 0 {
                        block = 27;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[2].clone();
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setImageBitmap",
                        c"(Landroid/graphics/Bitmap;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    block = 27;
                }
                27 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.previewFailed(Lapp/kabewe/engine/Discover$Item;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_previewFailed__Lapp_kabewe_engine_Discover_00024Item_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"results", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 12;
                        continue;
                    }
                    block = 10;
                }
                10 => {
                    return Ok(bits(0));
                }
                12 => {
                    s[0] = local[1].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Discover$Item", c"failed", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"views", c"Ljava/util/HashMap;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Virtual,
                        c"java/util/HashMap",
                        c"get",
                        c"(Ljava/lang/Object;)Ljava/lang/Object;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    env.cast(s[0].p(), c"android/widget/ImageView")?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    if s[0].p() == 0 {
                        block = 27;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Discover",
                        c"showError",
                        c"(Landroid/widget/ImageView;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    block = 27;
                }
                27 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.decode(Ljava/lang/String;)Landroid/graphics/Bitmap;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_decode__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Static, c"app/kabewe/engine/Discover", c"read", c"(Ljava/lang/String;)[B", Object, 0, &[s[0].0])?;
                    local[1] = s[0].clone();
                    s[0] = env.alloc(c"android/graphics/BitmapFactory$Options")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"android/graphics/BitmapFactory$Options", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = int(1);
                    env.field(false, c"android/graphics/BitmapFactory$Options", c"inJustDecodeBounds", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    s[1] = int(0);
                    s[2] = local[1].clone();
                    s[2] = env.length(s[2].p())?;
                    s[3] = local[2].clone();
                    s[0] = env.call(
                        Static,
                        c"android/graphics/BitmapFactory",
                        c"decodeByteArray",
                        c"([BIILandroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[2].clone();
                    s[1] = local[2].clone();
                    s[1] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outWidth", c"I", Int, s[1].p(), None)?;
                    s[2] = local[2].clone();
                    s[2] = env.field(false, c"android/graphics/BitmapFactory$Options", c"outHeight", c"I", Int, s[2].p(), None)?;
                    s[3] = local[1].clone();
                    s[3] = env.length(s[3].p())?;
                    s[3] = bits(s[3].i() as u64);
                    s[4] = int(1);
                    s[1] = env.call(Static, c"app/kabewe/engine/Core", c"sample", c"(IIJI)I", Int, 0, &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    env.field(false, c"android/graphics/BitmapFactory$Options", c"inSampleSize", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[2].clone();
                    s[0] = env.field(false, c"android/graphics/BitmapFactory$Options", c"inSampleSize", c"I", Int, s[0].p(), None)?;
                    if s[0].i() > 0 {
                        block = 36;
                        continue;
                    }
                    s[0] = env.alloc(c"java/io/IOException")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/io/IOException", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                }
                36 => {
                    s[0] = local[2].clone();
                    s[1] = int(0);
                    env.field(false, c"android/graphics/BitmapFactory$Options", c"inJustDecodeBounds", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    s[1] = int(0);
                    s[2] = local[1].clone();
                    s[2] = env.length(s[2].p())?;
                    s[3] = local[2].clone();
                    s[0] = env.call(
                        Static,
                        c"android/graphics/BitmapFactory",
                        c"decodeByteArray",
                        c"([BIILandroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    if s[0].p() != 0 {
                        block = 53;
                        continue;
                    }
                    s[0] = env.alloc(c"java/io/IOException")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/io/IOException", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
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
// Discover.showError(Landroid/widget/ImageView;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_showError__Landroid_widget_ImageView_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[1] = env.field(
                        true,
                        c"android/widget/ImageView$ScaleType",
                        c"CENTER",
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
                    s[0] = local[1].clone();
                    s[1] = bits(17301579);
                    env.call(Virtual, c"android/widget/ImageView", c"setImageResource", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    s[1] = env.text16("缩略图加载失败")?;
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setContentDescription",
                        c"(Ljava/lang/CharSequence;)V",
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
// Discover.collect(Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_collect__Z(env: Env, this: usize, a0: u8) -> () {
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
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/util/LinkedHashSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 14;
                        continue;
                    }
                    block = 12;
                }
                12 => {
                    return Ok(bits(0));
                }
                14 => {
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[2].p(), None)?;
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"(Ljava/util/Collection;)V", Void, s[1].p(), &[s[2].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("正在收集 ")?;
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
                    s[2] = env.text16(" 张…")?;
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
                    env.field(false, c"app/kabewe/engine/Discover", c"note", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"update", c"()V", Void, s[0].p(), &[])?;
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"NET", c"Ljava/util/concurrent/ExecutorService;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[3] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Discover",
                        c"bind7",
                        c"(Lapp/kabewe/engine/Discover;Ljava/util/ArrayList;Z)Ljava/lang/Runnable;",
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
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.collectInBackground(Ljava/util/ArrayList;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_collectInBackground__Ljava_util_ArrayList_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = env.alloc(c"java/util/LinkedHashMap")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"java/util/LinkedHashMap", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            local[3] = s[0].clone();
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[0].p(), &[])?;
                            local[4] = s[0].clone();
                            s[0] = local[1].clone();
                            s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                            local[5] = s[0].clone();
                            block = 13;
                        }
                        13 => {
                            s[0] = local[5].clone();
                            s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 87;
                                continue;
                            }
                            s[0] = local[5].clone();
                            s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                            env.cast(s[0].p(), c"app/kabewe/engine/Discover$Item")?;
                            local[6] = s[0].clone();
                            block = 21;
                        }
                        21 => {
                            s[0] = local[6].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover$Item", c"url", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Core",
                                c"get",
                                c"(Ljava/lang/String;)Ljava/io/InputStream;",
                                Object,
                                0,
                                &[s[0].0],
                            )?;
                            local[7] = s[0].clone();
                            block = 26;
                        }
                        26 => {
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[1] = local[7].clone();
                            s[2] = local[6].clone();
                            s[2] =
                                env.field(false, c"app/kabewe/engine/Discover$Item", c"title", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                            s[0] = env.call(
                                Virtual,
                                c"app/kabewe/engine/Core",
                                c"store",
                                c"(Ljava/io/InputStream;Ljava/lang/String;)I",
                                Int,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            local[8] = s[0].clone();
                            s[0] = local[3].clone();
                            s[1] = local[6].clone();
                            s[2] = local[8].clone();
                            s[2] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[2].0])?;
                            s[0] = env.call(
                                Virtual,
                                c"java/util/LinkedHashMap",
                                c"put",
                                c"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                                Object,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            s[0] = bits(0);
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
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
                            s[2] = local[8].clone();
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
                            s[2] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                            s[3] = local[0].clone();
                            s[3] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[3].p(), None)?;
                            s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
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
                            s[0] = local[7].clone();
                            if s[0].p() == 0 {
                                block = 62;
                                continue;
                            }
                            s[0] = local[7].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 62;
                        }
                        62 => {
                            block = 81;
                            continue;
                        }
                        64 => {
                            local[8] = s[0].clone();
                            s[0] = local[7].clone();
                            if s[0].p() == 0 {
                                block = 78;
                                continue;
                            }
                            block = 68;
                        }
                        68 => {
                            s[0] = local[7].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 71;
                        }
                        71 => {
                            block = 78;
                            continue;
                        }
                        73 => {
                            local[9] = s[0].clone();
                            s[0] = local[8].clone();
                            s[1] = local[9].clone();
                            env.call(
                                Virtual,
                                c"java/lang/Throwable",
                                c"addSuppressed",
                                c"(Ljava/lang/Throwable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 78;
                        }
                        78 => {
                            s[0] = local[8].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        81 => {
                            block = 85;
                            continue;
                        }
                        83 => {
                            local[7] = s[0].clone();
                            block = 85;
                        }
                        85 => {
                            block = 13;
                            continue;
                        }
                        87 => {
                            s[0] = local[0].clone();
                            s[0] =
                                env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[2] = local[2].clone();
                            s[3] = local[3].clone();
                            s[4] = local[4].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Discover",
                                c"bind8",
                                c"(Lapp/kabewe/engine/Discover;ZLjava/util/LinkedHashMap;I)Ljava/lang/Runnable;",
                                Object,
                                0,
                                &[s[1].0, s[2].0, s[3].0, s[4].0],
                            )?;
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/Home",
                                c"runOnUiThread",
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
            })();
            let ex = match run {
                Ok(v) => return Ok(v),
                Err(v) => v,
            };
            if (26..62).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 64;
                continue;
            }
            if (68..71).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 73;
                continue;
            }
            if (21..81).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 83;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Discover.finishCollection(ZLjava/util/LinkedHashMap;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_finishCollection__ZLjava_util_LinkedHashMap_2I(
    env: Env,
    this: usize,
    a0: u8,
    a1: usize,
    a2: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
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
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 55;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/util/LinkedHashMap", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 55;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"custom", c"()Ljava/util/ArrayList;", Object, s[0].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/util/LinkedHashMap", c"values", c"()Ljava/util/Collection;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/util/Collection", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[5] = s[0].clone();
                    block = 20;
                }
                20 => {
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 41;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    s[0] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[0].p(), &[])?;
                    local[6] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[6].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 39;
                        continue;
                    }
                    s[0] = local[4].clone();
                    s[1] = local[6].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 39;
                }
                39 => {
                    block = 20;
                    continue;
                }
                41 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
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
                    s[1] = env.text16("list")?;
                    s[2] = env.text16(",")?;
                    s[3] = local[4].clone();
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
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    block = 55;
                }
                55 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[1] = env.call(Virtual, c"java/util/LinkedHashMap", c"keySet", c"()Ljava/util/Set;", Object, s[1].p(), &[])?;
                    s[0] =
                        env.call(Virtual, c"java/util/LinkedHashSet", c"removeAll", c"(Ljava/util/Collection;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[0].p(), &[])?;
                    s[1] = local[3].clone();
                    s[0] = bits(s[0].i().wrapping_sub(s[1].i()) as u64);
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("新增 ")?;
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
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张，复用 ")?;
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
                    s[2] = env.call(Virtual, c"java/util/LinkedHashMap", c"size", c"()I", Int, s[2].p(), &[])?;
                    s[3] = local[4].clone();
                    s[2] = bits(s[2].i().wrapping_sub(s[3].i()) as u64);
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
                    s[2] = local[0].clone();
                    s[2] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"java/util/LinkedHashSet", c"size", c"()I", Int, s[2].p(), &[])?;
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
                    s[2] = local[1].clone();
                    if s[2].i() == 0 {
                        block = 96;
                        continue;
                    }
                    s[2] = env.text16(" · 成功项已追加到自定义列表")?;
                    block = 98;
                    continue;
                }
                96 => {
                    s[2] = env.text16("")?;
                    block = 98;
                }
                98 => {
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
                    env.field(false, c"app/kabewe/engine/Discover", c"note", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 107;
                        continue;
                    }
                    return Ok(bits(0));
                }
                107 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"note", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 127;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    s[1] = int(3);
                    if s[0].i() == s[1].i() {
                        block = 127;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    s[1] = int(1);
                    if s[0].i() != s[1].i() {
                        block = 131;
                        continue;
                    }
                    block = 127;
                }
                127 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    block = 131;
                }
                131 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.render()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_render__(env: Env, this: usize) -> () {
    let result=env.finish((||->R{
let mut local:[V;20]=core::array::from_fn(|_|bits(0));let mut s:[V;7]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"views",c"Ljava/util/HashMap;",Object,s[0].p(),None)?;
env.call(Virtual,c"java/util/HashMap",c"clear",c"()V",Void,s[0].p(),&[])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"page",c"Landroid/widget/LinearLayout;",Object,s[1].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[2]=s[0].clone();
s[0]=int(0);
local[3]=s[0].clone();
s[0]=int(0);
local[4]=s[0].clone();
block=15;
},
15=>{
s[0]=int(1);
local[5]=s[0].clone();
s[0]=local[4].clone();
s[1]=env.field(true,c"app/kabewe/engine/Discover",c"SOURCES",c"[Ljava/lang/String;",Object,0,None)?;
s[1]=env.length(s[1].p())?;
if s[0].i()<s[1].i(){block=23;continue;}
block=73;continue;
},
23=>{
s[0]=local[4].clone();
if s[0].i()<=0{block=45;continue;}
s[0]=local[4].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"wide",c"Z",Bool,s[1].p(),None)?;
if s[1].i()==0{block=33;continue;}
s[1]=int(5);
block=35;continue;
},
33=>{
s[1]=int(3);
block=35;
},
35=>{
if s[1].i()==0{return Err(env.fail(c"java/lang/ArithmeticException"))}
s[0]=bits(s[0].i().wrapping_rem(s[1].i()) as u64);
if s[0].i()!=0{block=45;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"page",c"Landroid/widget/LinearLayout;",Object,s[1].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[2]=s[0].clone();
block=45;
},
45=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
local[6]=s[0].clone();
s[0]=env.field(true,c"app/kabewe/engine/Discover",c"SOURCES",c"[Ljava/lang/String;",Object,0,None)?;
s[1]=local[4].clone();
s[0]=env.at(Object,s[0].p(),s[1].i(),None)?;
local[7]=s[0].clone();
s[0]=local[4].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[1].p(),None)?;
if s[0].i()==s[1].i(){block=59;continue;}
s[0]=int(0);
local[5]=s[0].clone();
block=59;
},
59=>{
s[0]=local[4].clone();
local[8]=s[0].clone();
s[0]=local[6].clone();
s[1]=local[2].clone();
s[2]=local[7].clone();
s[3]=local[5].clone();
s[4]=local[0].clone();
s[5]=local[8].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind9",c"(Lapp/kabewe/engine/Discover;I)Ljava/lang/Runnable;",Object,0,&[s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
local[4]=int(local[4].i().wrapping_add(1));
block=15;continue;
},
73=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[0].p(),None)?;
if s[0].i()==0{block=81;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[0].p(),None)?;
s[1]=int(3);
if s[0].i()!=s[1].i(){block=166;continue;}
block=81;
},
81=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"page",c"Landroid/widget/LinearLayout;",Object,s[1].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[5]=s[0].clone();
s[0]=int(0);
local[6]=s[0].clone();
block=91;
},
91=>{
s[0]=local[6].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[1].p(),None)?;
s[2]=int(3);
if s[1].i()!=s[2].i(){block=99;continue;}
s[1]=int(3);
block=101;continue;
},
99=>{
s[1]=int(4);
block=101;
},
101=>{
if s[0].i()<s[1].i(){block=104;continue;}
block=146;continue;
},
104=>{
s[0]=local[6].clone();
local[7]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[5].clone();
s[2]=int(4);
s[2]=env.array(Object,s[2].i(),Some(c"java/lang/String"))?;
s[3]=s[2].clone();
s[4]=int(0);
s[5]=env.text16("日榜")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(1);
s[5]=env.text16("周榜")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(2);
s[5]=env.text16("月榜")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(3);
s[5]=env.text16("年榜")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=local[6].clone();
s[2]=env.at(Object,s[2].p(),s[3].i(),None)?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Discover",c"period",c"I",Int,s[3].p(),None)?;
s[4]=local[6].clone();
if s[3].i()!=s[4].i(){block=136;continue;}
s[3]=int(1);
block=138;continue;
},
136=>{
s[3]=int(0);
block=138;
},
138=>{
s[4]=local[0].clone();
s[5]=local[7].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind10",c"(Lapp/kabewe/engine/Discover;I)Ljava/lang/Runnable;",Object,0,&[s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
local[6]=int(local[6].i().wrapping_add(1));
block=91;continue;
},
146=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[0].p(),None)?;
if s[0].i()!=0{block=166;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[5].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover",c"phone",c"Z",Bool,s[2].p(),None)?;
if s[2].i()==0{block=158;continue;}
s[2]=env.text16("手机榜 ↔")?;
block=160;continue;
},
158=>{
s[2]=env.text16("电脑榜 ↔")?;
block=160;
},
160=>{
s[3]=int(0);
s[4]=local[0].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind11",c"(Lapp/kabewe/engine/Discover;)Ljava/lang/Runnable;",Object,0,&[s[4].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
block=166;
},
166=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"page",c"Landroid/widget/LinearLayout;",Object,s[1].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[5]=s[0].clone();
s[0]=env.alloc(c"android/widget/EditText")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[2].p(),None)?;
env.call(Special,c"android/widget/EditText",c"<init>",c"(Landroid/content/Context;)V",Void,s[1].p(),&[s[2].0])?;
local[6]=s[0].clone();
s[0]=local[6].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"query",c"Ljava/lang/String;",Object,s[1].p(),None)?;
env.call(Virtual,c"android/widget/EditText",c"setText",c"(Ljava/lang/CharSequence;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[6].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Theme",c"textPrimary",c"I",Int,s[1].p(),None)?;
env.call(Virtual,c"android/widget/EditText",c"setTextColor",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[6].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[1].p(),None)?;
env.call(Virtual,c"android/widget/EditText",c"setHintTextColor",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[0].p(),None)?;
s[1]=int(5);
if s[0].i()<s[1].i(){block=204;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[0].p(),None)?;
s[1]=int(8);
if s[0].i()<=s[1].i(){block=220;continue;}
block=204;
},
204=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[0].p(),None)?;
if s[0].i()==0{block=212;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[0].p(),None)?;
s[1]=int(3);
if s[0].i()<s[1].i(){block=215;continue;}
block=212;
},
212=>{
s[0]=env.text16("榜内作品或角色名（可留空）")?;
block=217;continue;
},
215=>{
s[0]=env.text16("关键词（可留空）")?;
block=217;
},
217=>{
local[1]=s[0].clone();
block=223;continue;
},
220=>{
s[0]=env.text16("英文关键词（可留空）")?;
local[1]=s[0].clone();
block=223;
},
223=>{
s[0]=local[6].clone();
s[1]=local[1].clone();
env.call(Virtual,c"android/widget/EditText",c"setHint",c"(Ljava/lang/CharSequence;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[6].clone();
env.call(Virtual,c"android/widget/EditText",c"setSingleLine",c"()V",Void,s[0].p(),&[])?;
s[0]=local[6].clone();
s[1]=bits(1096810496);
env.call(Virtual,c"android/widget/EditText",c"setTextSize",c"(F)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[6].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[2]=int(0);
s[1]=env.call(Static,c"app/kabewe/engine/Ui",c"surface",c"(Lapp/kabewe/engine/Home;Z)Landroid/graphics/drawable/Drawable;",Object,0,&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/widget/EditText",c"setBackground",c"(Landroid/graphics/drawable/Drawable;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[6].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[2]=int(14);
s[1]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[1].p(),&[s[2].0])?;
s[2]=int(0);
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[3].p(),None)?;
s[4]=int(8);
s[3]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[3].p(),&[s[4].0])?;
s[4]=int(0);
env.call(Virtual,c"android/widget/EditText",c"setPadding",c"(IIII)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=local[5].clone();
s[1]=local[6].clone();
s[2]=env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
s[3]=s[2].clone();
s[4]=int(0);
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[5].p(),None)?;
s[6]=int(46);
s[5]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[5].p(),&[s[6].0])?;
s[6]=float(2.0);
env.call(Special,c"android/widget/LinearLayout$LayoutParams",c"<init>",c"(IIF)V",Void,s[3].p(),&[s[4].0,s[5].0,s[6].0])?;
env.call(Virtual,c"android/widget/LinearLayout",c"addView",c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",Void,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[5].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover",c"working",c"Z",Bool,s[2].p(),None)?;
if s[2].i()==0{block=270;continue;}
s[2]=env.text16("处理中…")?;
block=272;continue;
},
270=>{
s[2]=env.text16("浏览")?;
block=272;
},
272=>{
s[3]=int(1);
s[4]=local[0].clone();
s[5]=local[6].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind12",c"(Lapp/kabewe/engine/Discover;Landroid/widget/EditText;)Ljava/lang/Runnable;",Object,0,&[s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[5].clone();
s[2]=env.text16("定时")?;
s[3]=int(0);
s[4]=local[0].clone();
s[5]=local[6].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind13",c"(Lapp/kabewe/engine/Discover;Landroid/widget/EditText;)Ljava/lang/Runnable;",Object,0,&[s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"results",c"Ljava/util/ArrayList;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=311;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[5].clone();
s[2]=env.text16("上一页")?;
s[3]=int(0);
s[4]=local[0].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind14",c"(Lapp/kabewe/engine/Discover;)Ljava/lang/Runnable;",Object,0,&[s[4].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[5].clone();
s[2]=env.text16("下一页")?;
s[3]=int(0);
s[4]=local[0].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind15",c"(Lapp/kabewe/engine/Discover;)Ljava/lang/Runnable;",Object,0,&[s[4].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
block=311;
},
311=>{
s[0]=int(-2);
local[7]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"page",c"Landroid/widget/LinearLayout;",Object,s[1].p(),None)?;
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[2].p(),None)?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Discover",c"note",c"Ljava/lang/String;",Object,s[3].p(),None)?;
s[4]=int(13);
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[5].p(),None)?;
s[2]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"results",c"Ljava/util/ArrayList;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=555;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"page",c"Landroid/widget/LinearLayout;",Object,s[1].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[8]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[8].clone();
s[2]=local[0].clone();
s[2]=env.call(Virtual,c"app/kabewe/engine/Discover",c"selectionLabel",c"()Ljava/lang/String;",Object,s[2].p(),&[])?;
s[3]=int(0);
s[4]=local[0].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind16",c"(Lapp/kabewe/engine/Discover;)Ljava/lang/Runnable;",Object,0,&[s[4].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
local[9]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[8].clone();
s[2]=env.text16("加入图库")?;
s[3]=int(0);
s[4]=local[0].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind17",c"(Lapp/kabewe/engine/Discover;)Ljava/lang/Runnable;",Object,0,&[s[4].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[8].clone();
s[2]=env.text16("图库 ＋ 播放列表")?;
s[3]=int(1);
s[4]=local[0].clone();
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"bind18",c"(Lapp/kabewe/engine/Discover;)Ljava/lang/Runnable;",Object,0,&[s[4].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[0]=env.field(false,c"app/kabewe/engine/Home",c"wide",c"Z",Bool,s[0].p(),None)?;
if s[0].i()==0{block=376;continue;}
s[0]=int(4);
block=378;continue;
},
376=>{
s[0]=int(2);
block=378;
},
378=>{
local[10]=s[0].clone();
s[0]=bits(0);
local[11]=s[0].clone();
s[0]=int(0);
local[12]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"results",c"Ljava/util/ArrayList;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"iterator",c"()Ljava/util/Iterator;",Object,s[0].p(),&[])?;
local[13]=s[0].clone();
block=388;
},
388=>{
s[0]=local[13].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"hasNext",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=529;continue;}
s[0]=local[13].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"next",c"()Ljava/lang/Object;",Object,s[0].p(),&[])?;
env.cast(s[0].p(),c"app/kabewe/engine/Discover$Item")?;
local[14]=s[0].clone();
s[0]=local[12].clone();
s[1]=int(1);
s[0]=bits(s[0].i().wrapping_add(s[1].i()) as u64);
local[15]=s[0].clone();
s[0]=local[12].clone();
s[1]=local[10].clone();
if s[1].i()==0{return Err(env.fail(c"java/lang/ArithmeticException"))}
s[0]=bits(s[0].i().wrapping_rem(s[1].i()) as u64);
if s[0].i()!=0{block=411;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"page",c"Landroid/widget/LinearLayout;",Object,s[1].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[11]=s[0].clone();
block=411;
},
411=>{
s[0]=local[11].clone();
local[16]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[3].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"box",c"(Z)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[17]=s[0].clone();
s[0]=local[17].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover",c"selected",c"Ljava/util/LinkedHashSet;",Object,s[2].p(),None)?;
s[3]=local[14].clone();
s[2]=env.call(Virtual,c"java/util/LinkedHashSet",c"contains",c"(Ljava/lang/Object;)Z",Bool,s[2].p(),&[s[3].0])?;
s[1]=env.call(Static,c"app/kabewe/engine/Ui",c"surface",c"(Lapp/kabewe/engine/Home;Z)Landroid/graphics/drawable/Drawable;",Object,0,&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/widget/LinearLayout",c"setBackground",c"(Landroid/graphics/drawable/Drawable;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[16].clone();
s[2]=local[17].clone();
s[3]=local[7].clone();
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=env.alloc(c"android/widget/ImageView")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[2].p(),None)?;
env.call(Special,c"android/widget/ImageView",c"<init>",c"(Landroid/content/Context;)V",Void,s[1].p(),&[s[2].0])?;
local[18]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"views",c"Ljava/util/HashMap;",Object,s[0].p(),None)?;
s[1]=local[14].clone();
s[2]=local[18].clone();
s[0]=env.call(Virtual,c"java/util/HashMap",c"put",c"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[18].clone();
env.call(Virtual,c"app/kabewe/engine/Home",c"roundImage",c"(Landroid/widget/ImageView;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[18].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"core",c"Lapp/kabewe/engine/Core;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Core",c"p",c"Landroid/content/SharedPreferences;",Object,s[1].p(),None)?;
s[2]=env.text16("fitThumb")?;
s[3]=int(1);
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getBoolean",c"(Ljava/lang/String;Z)Z",Bool,s[1].p(),&[s[2].0,s[3].0])?;
if s[1].i()==0{block=460;continue;}
s[1]=env.field(true,c"android/widget/ImageView$ScaleType",c"FIT_CENTER",c"Landroid/widget/ImageView$ScaleType;",Object,0,None)?;
block=462;continue;
},
460=>{
s[1]=env.field(true,c"android/widget/ImageView$ScaleType",c"CENTER_CROP",c"Landroid/widget/ImageView$ScaleType;",Object,0,None)?;
block=462;
},
462=>{
env.call(Virtual,c"android/widget/ImageView",c"setScaleType",c"(Landroid/widget/ImageView$ScaleType;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[18].clone();
s[1]=local[14].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover$Item",c"preview",c"Landroid/graphics/Bitmap;",Object,s[1].p(),None)?;
env.call(Virtual,c"android/widget/ImageView",c"setImageBitmap",c"(Landroid/graphics/Bitmap;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[14].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover$Item",c"failed",c"Z",Bool,s[0].p(),None)?;
if s[0].i()==0{block=474;continue;}
s[0]=local[0].clone();
s[1]=local[18].clone();
env.call(Virtual,c"app/kabewe/engine/Discover",c"showError",c"(Landroid/widget/ImageView;)V",Void,s[0].p(),&[s[1].0])?;
block=474;
},
474=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[17].clone();
s[2]=local[18].clone();
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[3].p(),None)?;
s[3]=env.field(false,c"app/kabewe/engine/Home",c"wide",c"Z",Bool,s[3].p(),None)?;
if s[3].i()==0{block=485;continue;}
s[3]=int(132);
block=487;continue;
},
485=>{
s[3]=int(100);
block=487;
},
487=>{
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[14].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover$Item",c"title",c"Ljava/lang/String;",Object,s[1].p(),None)?;
s[2]=int(12);
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[3].p(),None)?;
s[3]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[3].p(),None)?;
s[3]=env.field(false,c"app/kabewe/engine/Theme",c"textPrimary",c"I",Int,s[3].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
local[19]=s[0].clone();
s[0]=local[19].clone();
s[1]=int(2);
env.call(Virtual,c"android/widget/TextView",c"setMaxLines",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[19].clone();
s[1]=env.field(true,c"android/text/TextUtils$TruncateAt",c"END",c"Landroid/text/TextUtils$TruncateAt;",Object,0,None)?;
env.call(Virtual,c"android/widget/TextView",c"setEllipsize",c"(Landroid/text/TextUtils$TruncateAt;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[17].clone();
s[2]=local[19].clone();
s[3]=int(44);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[17].clone();
s[1]=local[0].clone();
s[2]=local[14].clone();
s[3]=local[18].clone();
s[4]=local[17].clone();
s[5]=local[9].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Discover",c"bind19",c"(Lapp/kabewe/engine/Discover;Lapp/kabewe/engine/Discover$Item;Landroid/widget/ImageView;Landroid/widget/LinearLayout;Landroid/widget/TextView;)Landroid/view/View$OnClickListener;",Object,0,&[s[1].0,s[2].0,s[3].0,s[4].0,s[5].0])?;
env.call(Virtual,c"android/widget/LinearLayout",c"setOnClickListener",c"(Landroid/view/View$OnClickListener;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[15].clone();
local[12]=s[0].clone();
s[0]=local[16].clone();
local[11]=s[0].clone();
s[0]=int(0);
local[3]=s[0].clone();
s[0]=int(-2);
local[7]=s[0].clone();
block=388;continue;
},
529=>{
s[0]=local[12].clone();
s[1]=int(1);
s[0]=bits(s[0].i().wrapping_add(s[1].i()) as u64);
local[13]=s[0].clone();
s[0]=local[12].clone();
s[1]=local[10].clone();
if s[1].i()==0{return Err(env.fail(c"java/lang/ArithmeticException"))}
s[0]=bits(s[0].i().wrapping_rem(s[1].i()) as u64);
if s[0].i()==0{block=551;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[11].clone();
s[2]=env.alloc(c"android/view/View")?;
s[3]=s[2].clone();
s[4]=local[0].clone();
s[4]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[4].p(),None)?;
env.call(Special,c"android/view/View",c"<init>",c"(Landroid/content/Context;)V",Void,s[3].p(),&[s[4].0])?;
s[3]=int(1);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[13].clone();
local[12]=s[0].clone();
block=553;continue;
},
551=>{
return Ok(bits(0));
},
553=>{
block=529;continue;
},
555=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[0]=env.call(Static,c"app/kabewe/engine/Ui",c"card",c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",Object,0,&[s[0].0])?;
local[8]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Home",c"page",c"Landroid/widget/LinearLayout;",Object,s[1].p(),None)?;
s[2]=local[8].clone();
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[0].p(),None)?;
s[1]=int(5);
if s[0].i()<s[1].i(){block=600;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[8].clone();
s[2]=env.field(true,c"app/kabewe/engine/Discover",c"SOURCES",c"[Ljava/lang/String;",Object,0,None)?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[3].p(),None)?;
s[2]=env.at(Object,s[2].p(),s[3].i(),None)?;
env.call(Virtual,c"app/kabewe/engine/Home",c"section",c"(Landroid/widget/LinearLayout;Ljava/lang/String;)V",Void,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[8].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[2].p(),None)?;
s[3]=env.field(true,c"app/kabewe/engine/Catalog",c"tips",c"[Ljava/lang/String;",Object,0,None)?;
s[4]=local[0].clone();
s[4]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[4].p(),None)?;
s[5]=int(5);
s[4]=bits(s[4].i().wrapping_sub(s[5].i()) as u64);
s[3]=env.at(Object,s[3].p(),s[4].i(),None)?;
s[4]=int(14);
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[5].p(),None)?;
s[2]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
block=668;continue;
},
600=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[8].clone();
s[2]=int(5);
s[2]=env.array(Object,s[2].i(),Some(c"java/lang/String"))?;
s[3]=s[2].clone();
s[4]=int(0);
s[5]=env.text16("动画作品榜单")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(1);
s[5]=env.text16("全年龄插画")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(2);
s[5]=env.text16("动漫壁纸榜")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(3);
s[5]=env.text16("Pixiv 插画榜")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(4);
s[5]=env.text16("哲风桌面壁纸")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[3].p(),None)?;
s[2]=env.at(Object,s[2].p(),s[3].i(),None)?;
env.call(Virtual,c"app/kabewe/engine/Home",c"section",c"(Landroid/widget/LinearLayout;Ljava/lang/String;)V",Void,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[8].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[2].p(),None)?;
s[3]=int(5);
s[3]=env.array(Object,s[3].i(),Some(c"java/lang/String"))?;
s[4]=s[3].clone();
s[5]=int(0);
s[6]=env.text16("按日、周、月、年浏览。点击电脑榜可切换手机榜，搜索使用榜单中的原文。")?;
env.at(Object,s[4].p(),s[5].i(),Some(s[6].0))?;
s[4]=s[3].clone();
s[5]=int(1);
s[6]=env.text16("可用英文关键词查找作品，例如 arknights、landscape 或 genshin_impact。")?;
env.at(Object,s[4].p(),s[5].i(),Some(s[6].0))?;
s[4]=s[3].clone();
s[5]=int(2);
s[6]=env.text16("按热门度浏览，支持作品名和角色名。仅请求 SFW 分类。")?;
env.at(Object,s[4].p(),s[5].i(),Some(s[6].0))?;
s[4]=s[3].clone();
s[5]=int(3);
s[6]=env.text16("浏览公开插画榜，按当前页标题、作者或关键词过滤。保存首张公开预览图。")?;
env.at(Object,s[4].p(),s[5].i(),Some(s[6].0))?;
s[4]=s[3].clone();
s[5]=int(4);
s[6]=env.text16("浏览公开桌面推荐，按当前页标题过滤。")?;
env.at(Object,s[4].p(),s[5].i(),Some(s[6].0))?;
s[4]=local[0].clone();
s[4]=env.field(false,c"app/kabewe/engine/Discover",c"source",c"I",Int,s[4].p(),None)?;
s[3]=env.at(Object,s[3].p(),s[4].i(),None)?;
s[4]=int(14);
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/Discover",c"a",c"Lapp/kabewe/engine/Home;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[5].p(),None)?;
s[2]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
block=668;
},
668=>{
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Discover.chooseSource(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_chooseSource__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    if s[0].i() != s[1].i() {
                        block = 10;
                        continue;
                    }
                    block = 8;
                }
                8 => {
                    return Ok(bits(0));
                }
                10 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[2] = env.length(s[2].p())?;
                    s[1] = env.call(Static, c"app/kabewe/engine/Policy", c"source", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Discover", c"period", c"I", Int, s[2].p(), None)?;
                    s[1] = env.call(Static, c"app/kabewe/engine/Policy", c"periodIndex", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Discover", c"period", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Discover", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"clear", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.choosePeriod(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_choosePeriod__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 5;
                        continue;
                    }
                    return Ok(bits(0));
                }
                5 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"source", c"I", Int, s[1].p(), None)?;
                    s[2] = local[1].clone();
                    s[1] = env.call(Static, c"app/kabewe/engine/Policy", c"periodIndex", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Discover", c"period", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"clear", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.togglePhone()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_togglePhone__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 5;
                        continue;
                    }
                    return Ok(bits(0));
                }
                5 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"phone", c"Z", Bool, s[1].p(), None)?;
                    if s[1].i() != 0 {
                        block = 12;
                        continue;
                    }
                    s[1] = int(1);
                    block = 14;
                    continue;
                }
                12 => {
                    s[1] = int(0);
                    block = 14;
                }
                14 => {
                    env.field(false, c"app/kabewe/engine/Discover", c"phone", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"clear", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.submitSearch(Landroid/widget/EditText;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_submitSearch__Landroid_widget_EditText_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[1] = int(0);
                    s[2] = local[1].clone();
                    s[2] = env.call(Virtual, c"android/widget/EditText", c"getText", c"()Landroid/text/Editable;", Object, s[2].p(), &[])?;
                    s[2] = env.call(Virtual, c"android/text/Editable", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[2] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"request", c"(ILjava/lang/String;)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.configureSchedule(Landroid/widget/EditText;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_configureSchedule__Landroid_widget_EditText_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"android/widget/EditText", c"getText", c"()Landroid/text/Editable;", Object, s[1].p(), &[])?;
                    s[1] = env.call(Virtual, c"android/text/Editable", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    s[1] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/Collector",
                        c"setup",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)V",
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
// Discover.previousPage()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_previousPage__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"page", c"I", Int, s[0].p(), None)?;
                    if s[0].i() <= 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"page", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Discover", c"query", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"request", c"(ILjava/lang/String;)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    block = 12;
                }
                12 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.nextPage()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_nextPage__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"page", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Discover", c"query", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"request", c"(ILjava/lang/String;)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.selectionLabel()Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_selectionLabel__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("已选 ")?;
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
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"java/util/LinkedHashSet", c"size", c"()I", Int, s[1].p(), &[])?;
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
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"java/util/LinkedHashSet", c"size", c"()I", Int, s[1].p(), &[])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Discover", c"results", c"Ljava/util/ArrayList;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[2].p(), &[])?;
                    s[1] = env.call(Static, c"app/kabewe/engine/Policy", c"allSelected", c"(II)Z", Bool, 0, &[s[1].0, s[2].0])?;
                    if s[1].i() == 0 {
                        block = 22;
                        continue;
                    }
                    s[1] = env.text16("清空")?;
                    block = 24;
                    continue;
                }
                22 => {
                    s[1] = env.text16("全选")?;
                    block = 24;
                }
                24 => {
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
// Discover.toggleAll()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_toggleAll__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 5;
                        continue;
                    }
                    return Ok(bits(0));
                }
                5 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/util/LinkedHashSet", c"size", c"()I", Int, s[0].p(), &[])?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"results", c"Ljava/util/ArrayList;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[1].p(), &[])?;
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"allSelected", c"(II)Z", Bool, 0, &[s[0].0, s[1].0])?;
                    if s[0].i() == 0 {
                        block = 18;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"java/util/LinkedHashSet", c"clear", c"()V", Void, s[0].p(), &[])?;
                    block = 25;
                    continue;
                }
                18 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"results", c"Ljava/util/ArrayList;", Object, s[1].p(), None)?;
                    s[0] = env.call(Virtual, c"java/util/LinkedHashSet", c"addAll", c"(Ljava/util/Collection;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 25;
                }
                25 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"update", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.collectSelected()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_collectSelected__(env: Env, this: usize) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"collect", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.collectAndApply()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_collectAndApply__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"collect", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.toggleItem(Lapp/kabewe/engine/Discover$Item;Landroid/widget/ImageView;Landroid/widget/LinearLayout;Landroid/widget/TextView;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_toggleItem__Lapp_kabewe_engine_Discover_00024Item_2Landroid_widget_ImageView_2Landroid_widget_LinearLayout_2Landroid_widget_TextView_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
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
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 5;
                        continue;
                    }
                    return Ok(bits(0));
                }
                5 => {
                    s[0] = local[1].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover$Item", c"failed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 19;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Discover$Item", c"failed", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[2].clone();
                    s[1] = bits(0);
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setImageDrawable",
                        c"(Landroid/graphics/drawable/Drawable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Discover",
                        c"preload",
                        c"(Lapp/kabewe/engine/Discover$Item;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    block = 44;
                    continue;
                }
                19 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/LinkedHashSet", c"remove", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 30;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/LinkedHashSet", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 30;
                }
                30 => {
                    s[0] = local[3].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] =
                        env.field(false, c"app/kabewe/engine/Discover", c"selected", c"Ljava/util/LinkedHashSet;", Object, s[2].p(), None)?;
                    s[3] = local[1].clone();
                    s[2] = env.call(Virtual, c"java/util/LinkedHashSet", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[2].p(), &[s[3].0])?;
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"surface",
                        c"(Lapp/kabewe/engine/Home;Z)Landroid/graphics/drawable/Drawable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"setBackground",
                        c"(Landroid/graphics/drawable/Drawable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[1] =
                        env.call(Virtual, c"app/kabewe/engine/Discover", c"selectionLabel", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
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
// Discover.lambda$render$13(Lapp/kabewe/engine/Discover$Item;Landroid/widget/ImageView;Landroid/widget/LinearLayout;Landroid/widget/TextView;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024render_0002413__Lapp_kabewe_engine_Discover_00024Item_2Landroid_widget_ImageView_2Landroid_widget_LinearLayout_2Landroid_widget_TextView_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;6]=core::array::from_fn(|_|bits(0));let mut s:[V;6]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
local[1]=bits(a0 as u64);
local[2]=bits(a1 as u64);
local[3]=bits(a2 as u64);
local[4]=bits(a3 as u64);
local[5]=bits(a4 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[1]=local[1].clone();
s[2]=local[2].clone();
s[3]=local[3].clone();
s[4]=local[4].clone();
s[5]=local[5].clone();
env.call(Virtual,c"app/kabewe/engine/Discover",c"toggleItem",c"(Lapp/kabewe/engine/Discover$Item;Landroid/widget/ImageView;Landroid/widget/LinearLayout;Landroid/widget/TextView;Landroid/view/View;)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0,s[5].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Discover.lambda$render$12(Landroid/widget/EditText;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024render_0002412__Landroid_widget_EditText_2(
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
                        c"app/kabewe/engine/Discover",
                        c"configureSchedule",
                        c"(Landroid/widget/EditText;)V",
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
// Discover.lambda$render$11(Landroid/widget/EditText;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024render_0002411__Landroid_widget_EditText_2(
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
                        c"app/kabewe/engine/Discover",
                        c"submitSearch",
                        c"(Landroid/widget/EditText;)V",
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
// Discover.lambda$render$10(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024render_0002410__I(env: Env, this: usize, a0: i32) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"choosePeriod", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.lambda$render$9(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024render_000249__I(env: Env, this: usize, a0: i32) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"chooseSource", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Discover.lambda$collectInBackground$8(ZLjava/util/LinkedHashMap;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024collectInBackground_000248__ZLjava_util_LinkedHashMap_2I(
    env: Env,
    this: usize,
    a0: u8,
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
                        c"app/kabewe/engine/Discover",
                        c"finishCollection",
                        c"(ZLjava/util/LinkedHashMap;I)V",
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
// Discover.lambda$collect$7(Ljava/util/ArrayList;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024collect_000247__Ljava_util_ArrayList_2Z(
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
                        c"app/kabewe/engine/Discover",
                        c"collectInBackground",
                        c"(Ljava/util/ArrayList;Z)V",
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
// Discover.lambda$loadPreview$6(Lapp/kabewe/engine/Discover$Item;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024loadPreview_000246__Lapp_kabewe_engine_Discover_00024Item_2(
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
                        c"app/kabewe/engine/Discover",
                        c"previewFailed",
                        c"(Lapp/kabewe/engine/Discover$Item;)V",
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
// Discover.lambda$loadPreview$5(Lapp/kabewe/engine/Discover$Item;Landroid/graphics/Bitmap;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024loadPreview_000245__Lapp_kabewe_engine_Discover_00024Item_2Landroid_graphics_Bitmap_2(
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
                        c"app/kabewe/engine/Discover",
                        c"showPreview",
                        c"(Lapp/kabewe/engine/Discover$Item;Landroid/graphics/Bitmap;)V",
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
// Discover.lambda$preload$4(ILapp/kabewe/engine/Discover$Item;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024preload_000244__ILapp_kabewe_engine_Discover_00024Item_2(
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
                        c"app/kabewe/engine/Discover",
                        c"loadPreview",
                        c"(ILapp/kabewe/engine/Discover$Item;)V",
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
// Discover.lambda$searchInBackground$3(Ljava/lang/Exception;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024searchInBackground_000243__Ljava_lang_Exception_2(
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
                        c"app/kabewe/engine/Discover",
                        c"showRequestError",
                        c"(Ljava/lang/Exception;)V",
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
// Discover.lambda$searchInBackground$2(Ljava/util/ArrayList;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024searchInBackground_000242__Ljava_util_ArrayList_2I(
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
                        c"app/kabewe/engine/Discover",
                        c"showResults",
                        c"(Ljava/util/ArrayList;I)V",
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
// Discover.lambda$request$1(Ljava/lang/String;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024request_000241__Ljava_lang_String_2I(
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
                        c"app/kabewe/engine/Discover",
                        c"searchInBackground",
                        c"(Ljava/lang/String;I)V",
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
// Discover.lambda$search$0(Lapp/kabewe/engine/Discover$Item;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_lambda_00024search_000240__Lapp_kabewe_engine_Discover_00024Item_2(
    env: Env,
    this: usize,
    a0: usize,
) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Discover$Item", c"title", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Static, c"app/kabewe/engine/Discover", c"excluded", c"(Ljava/lang/String;)Z", Bool, 0, &[s[0].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Discover.rustStatic()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Discover_rustStatic__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(5);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("AniHonET")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("Konachan")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("Wallhaven 动漫")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("Pixiv")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(4);
                    s[3] = env.text16("哲风壁纸")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Discover", c"BASE", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = env.field(true, c"app/kabewe/engine/Discover", c"BASE", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[1] = env.field(true, c"app/kabewe/engine/Discover", c"BASE", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[1] = env.length(s[1].p())?;
                    s[2] = env.field(true, c"app/kabewe/engine/Catalog", c"names", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[2] = env.length(s[2].p())?;
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[0] = env.call(
                        Static,
                        c"java/util/Arrays",
                        c"copyOf",
                        c"([Ljava/lang/Object;I)[Ljava/lang/Object;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    env.cast(s[0].p(), c"[Ljava/lang/String;")?;
                    env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = env.field(true, c"app/kabewe/engine/Catalog", c"names", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[1] = int(0);
                    s[2] = env.field(true, c"app/kabewe/engine/Discover", c"SOURCES", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = env.field(true, c"app/kabewe/engine/Discover", c"BASE", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = env.length(s[3].p())?;
                    s[4] = env.field(true, c"app/kabewe/engine/Catalog", c"names", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[4] = env.length(s[4].p())?;
                    env.call(
                        Static,
                        c"java/lang/System",
                        c"arraycopy",
                        c"(Ljava/lang/Object;ILjava/lang/Object;II)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = int(4);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("daily")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("weekly")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("monthly")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("annual")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Discover", c"PERIOD", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = int(3);
                    s[0] = env.call(
                        Static,
                        c"java/util/concurrent/Executors",
                        c"newFixedThreadPool",
                        c"(I)Ljava/util/concurrent/ExecutorService;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    env.field(
                        true,
                        c"app/kabewe/engine/Discover",
                        c"thumbs",
                        c"Ljava/util/concurrent/ExecutorService;",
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
