use super::jni::{Kind::*, Mode::*, *};
// Theme.prefs(Landroid/content/Context;)Landroid/content/SharedPreferences;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Theme_prefs__Landroid_content_Context_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("kabewe_ui")?;
                    s[2] = int(0);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/Context",
                        c"getSharedPreferences",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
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
// Theme.resolve(Landroid/content/Context;)Lapp/kabewe/engine/Theme;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Theme_resolve__Landroid_content_Context_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Theme",
                        c"prefs",
                        c"(Landroid/content/Context;)Landroid/content/SharedPreferences;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[1] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = env.text16("night_mode")?;
                    s[2] = env.text16("system")?;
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
                    s[0] = env.alloc(c"app/kabewe/engine/Theme")?;
                    s[1] = s[0].clone();
                    s[2] = local[1].clone();
                    s[3] = env.text16("skin")?;
                    s[4] = env.text16("sky")?;
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    s[3] = local[2].clone();
                    s[4] = env.text16("dark")?;
                    s[5] = local[2].clone();
                    s[4] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[4].p(), &[s[5].0])?;
                    if s[4].i() != 0 {
                        block = 32;
                        continue;
                    }
                    s[4] = env.text16("system")?;
                    s[5] = local[2].clone();
                    s[4] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[4].p(), &[s[5].0])?;
                    if s[4].i() == 0 {
                        block = 35;
                        continue;
                    }
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Virtual,
                        c"android/content/Context",
                        c"getResources",
                        c"()Landroid/content/res/Resources;",
                        Object,
                        s[4].p(),
                        &[],
                    )?;
                    s[4] = env.call(
                        Virtual,
                        c"android/content/res/Resources",
                        c"getConfiguration",
                        c"()Landroid/content/res/Configuration;",
                        Object,
                        s[4].p(),
                        &[],
                    )?;
                    s[4] = env.field(false, c"android/content/res/Configuration", c"uiMode", c"I", Int, s[4].p(), None)?;
                    s[5] = int(48);
                    s[4] = bits((s[4].i() & s[5].i()) as u64);
                    s[5] = int(32);
                    if s[4].i() != s[5].i() {
                        block = 35;
                        continue;
                    }
                    block = 32;
                }
                32 => {
                    s[4] = int(1);
                    block = 37;
                    continue;
                }
                35 => {
                    s[4] = int(0);
                    block = 37;
                }
                37 => {
                    env.call(
                        Special,
                        c"app/kabewe/engine/Theme",
                        c"<init>",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Theme.rustInit(Ljava/lang/String;Ljava/lang/String;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Theme_rustInit__Ljava_lang_String_2Ljava_lang_String_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 16] = core::array::from_fn(|_| bits(0));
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
                    env.field(false, c"app/kabewe/engine/Theme", c"skin", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"mode", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"isDark", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = env.text16("sakura")?;
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 26;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 23;
                        continue;
                    }
                    s[1] = bits(18446744073694220315);
                    block = 33;
                    continue;
                }
                23 => {
                    s[1] = bits(18446744073709418232);
                    block = 33;
                    continue;
                }
                26 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 31;
                        continue;
                    }
                    s[1] = bits(18446744073693499937);
                    block = 33;
                    continue;
                }
                31 => {
                    s[1] = bits(18446744073708697599);
                    block = 33;
                }
                33 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"bgCanvas", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = int(-1);
                    local[7] = s[0].clone();
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 48;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 44;
                        continue;
                    }
                    s[0] = bits(18446744073694811942);
                    local[4] = s[0].clone();
                    block = 57;
                    continue;
                }
                44 => {
                    s[0] = int(-1);
                    local[4] = s[0].clone();
                    block = 57;
                    continue;
                }
                48 => {
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 54;
                        continue;
                    }
                    s[0] = bits(18446744073693961264);
                    local[4] = s[0].clone();
                    block = 57;
                    continue;
                }
                54 => {
                    s[0] = int(-1);
                    local[4] = s[0].clone();
                    block = 57;
                }
                57 => {
                    s[0] = local[0].clone();
                    s[1] = local[4].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"bgSurface", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 71;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 68;
                        continue;
                    }
                    s[1] = bits(18446744073695600693);
                    block = 78;
                    continue;
                }
                68 => {
                    s[1] = bits(18446744073709349872);
                    block = 78;
                    continue;
                }
                71 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 76;
                        continue;
                    }
                    s[1] = bits(18446744073694423108);
                    block = 78;
                    continue;
                }
                76 => {
                    s[1] = bits(18446744073707909375);
                    block = 78;
                }
                78 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"bgSurface2", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 90;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 87;
                        continue;
                    }
                    s[1] = bits(18446744073442759199);
                    block = 97;
                    continue;
                }
                87 => {
                    s[1] = bits(18446744073491447037);
                    block = 97;
                    continue;
                }
                90 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 95;
                        continue;
                    }
                    s[1] = bits(18446744073358087461);
                    block = 97;
                    continue;
                }
                95 => {
                    s[1] = bits(18446744073491447807);
                    block = 97;
                }
                97 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"bgRail", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 109;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 106;
                        continue;
                    }
                    s[1] = bits(18446744073709513629);
                    block = 116;
                    continue;
                }
                106 => {
                    s[1] = bits(18446744073708527248);
                    block = 116;
                    continue;
                }
                109 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 114;
                        continue;
                    }
                    s[1] = bits(18446744073695237887);
                    block = 116;
                    continue;
                }
                114 => {
                    s[1] = bits(18446744073694251007);
                    block = 116;
                }
                116 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"accentStart", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 128;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 125;
                        continue;
                    }
                    s[1] = int(-26952);
                    block = 135;
                    continue;
                }
                125 => {
                    s[1] = int(-30552);
                    block = 135;
                    continue;
                }
                128 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 133;
                        continue;
                    }
                    s[1] = bits(18446744073696500223);
                    block = 135;
                    continue;
                }
                133 => {
                    s[1] = bits(18446744073696491263);
                    block = 135;
                }
                135 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"accentEnd", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = bits(691584504);
                    local[8] = s[0].clone();
                    s[0] = bits(704608936);
                    local[9] = s[0].clone();
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 152;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 147;
                        continue;
                    }
                    s[0] = bits(704608936);
                    block = 149;
                    continue;
                }
                147 => {
                    s[0] = bits(535319172);
                    block = 149;
                }
                149 => {
                    local[5] = s[0].clone();
                    block = 161;
                    continue;
                }
                152 => {
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 157;
                        continue;
                    }
                    s[0] = bits(691584504);
                    block = 159;
                    continue;
                }
                157 => {
                    s[0] = bits(521570303);
                    block = 159;
                }
                159 => {
                    local[5] = s[0].clone();
                    block = 161;
                }
                161 => {
                    s[0] = local[0].clone();
                    s[1] = local[5].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"accentSoft", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 175;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 172;
                        continue;
                    }
                    s[1] = bits(18446744073699385311);
                    block = 182;
                    continue;
                }
                172 => {
                    s[1] = bits(18446744073696486309);
                    block = 182;
                    continue;
                }
                175 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 180;
                        continue;
                    }
                    s[1] = bits(18446744073709516204);
                    block = 182;
                    continue;
                }
                180 => {
                    s[1] = bits(18446744073709511579);
                    block = 182;
                }
                182 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"accent2", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 191;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 196;
                        continue;
                    }
                    s[0] = bits(18446744073695267606);
                    local[7] = s[0].clone();
                    block = 196;
                    continue;
                }
                191 => {
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 196;
                        continue;
                    }
                    s[0] = bits(18446744073693173803);
                    local[7] = s[0].clone();
                    block = 196;
                }
                196 => {
                    s[0] = local[0].clone();
                    s[1] = local[7].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"accentOn", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 210;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 207;
                        continue;
                    }
                    s[1] = bits(18446744073709416693);
                    block = 217;
                    continue;
                }
                207 => {
                    s[1] = bits(18446744073695730468);
                    block = 217;
                    continue;
                }
                210 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 215;
                        continue;
                    }
                    s[1] = bits(18446744073708369407);
                    block = 217;
                    continue;
                }
                215 => {
                    s[1] = bits(18446744073694093880);
                    block = 217;
                }
                217 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 229;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 226;
                        continue;
                    }
                    s[1] = bits(18446744073705004718);
                    block = 236;
                    continue;
                }
                226 => {
                    s[1] = bits(18446744073700463972);
                    block = 236;
                    continue;
                }
                229 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 234;
                        continue;
                    }
                    s[1] = bits(18446744073702781396);
                    block = 236;
                    continue;
                }
                234 => {
                    s[1] = bits(18446744073697911941);
                    block = 236;
                }
                236 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 248;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 245;
                        continue;
                    }
                    s[1] = bits(18446744073701452152);
                    block = 255;
                    continue;
                }
                245 => {
                    s[1] = bits(18446744073703556500);
                    block = 255;
                    continue;
                }
                248 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 253;
                        continue;
                    }
                    s[1] = bits(18446744073699426211);
                    block = 255;
                    continue;
                }
                253 => {
                    s[1] = bits(18446744073700938418);
                    block = 255;
                }
                255 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"textMuted", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 268;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 263;
                        continue;
                    }
                    s[0] = bits(704608936);
                    block = 265;
                    continue;
                }
                263 => {
                    s[0] = bits(619205252);
                    block = 265;
                }
                265 => {
                    local[8] = s[0].clone();
                    block = 273;
                    continue;
                }
                268 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 273;
                        continue;
                    }
                    s[0] = bits(605456383);
                    local[8] = s[0].clone();
                    block = 273;
                }
                273 => {
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"border", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = bits(18446744073696236441);
                    local[10] = s[0].clone();
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 286;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 291;
                        continue;
                    }
                    s[0] = bits(18446744073694778476);
                    local[10] = s[0].clone();
                    block = 291;
                    continue;
                }
                286 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 291;
                        continue;
                    }
                    s[0] = bits(18446744073693732718);
                    local[10] = s[0].clone();
                    block = 291;
                }
                291 => {
                    s[0] = local[0].clone();
                    s[1] = local[10].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"ok", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = bits(640996249);
                    local[11] = s[0].clone();
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 304;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 309;
                        continue;
                    }
                    s[0] = bits(18446744073707648750);
                    local[11] = s[0].clone();
                    block = 309;
                    continue;
                }
                304 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 309;
                        continue;
                    }
                    s[0] = bits(18446744073707386860);
                    local[11] = s[0].clone();
                    block = 309;
                }
                309 => {
                    s[0] = local[0].clone();
                    s[1] = local[11].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"okSoft", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = bits(18446744073709272868);
                    local[12] = s[0].clone();
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 322;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 327;
                        continue;
                    }
                    s[0] = bits(18446744073705978384);
                    local[12] = s[0].clone();
                    block = 327;
                    continue;
                }
                322 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 327;
                        continue;
                    }
                    s[0] = bits(18446744073707026182);
                    local[12] = s[0].clone();
                    block = 327;
                }
                327 => {
                    s[0] = local[0].clone();
                    s[1] = local[12].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"warn", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = bits(704364324);
                    local[13] = s[0].clone();
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 340;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 345;
                        continue;
                    }
                    s[0] = bits(18446744073709482975);
                    local[13] = s[0].clone();
                    block = 345;
                    continue;
                }
                340 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 345;
                        continue;
                    }
                    s[0] = bits(18446744073709482951);
                    local[13] = s[0].clone();
                    block = 345;
                }
                345 => {
                    s[0] = local[0].clone();
                    s[1] = local[13].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"warnSoft", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = bits(18446744073709252997);
                    local[14] = s[0].clone();
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 358;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 363;
                        continue;
                    }
                    s[0] = bits(18446744073707010120);
                    local[14] = s[0].clone();
                    block = 363;
                    continue;
                }
                358 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 363;
                        continue;
                    }
                    s[0] = bits(18446744073707798106);
                    local[14] = s[0].clone();
                    block = 363;
                }
                363 => {
                    s[0] = local[0].clone();
                    s[1] = local[14].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"danger", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = bits(704344453);
                    local[15] = s[0].clone();
                    s[0] = local[6].clone();
                    if s[0].i() == 0 {
                        block = 376;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 381;
                        continue;
                    }
                    s[0] = bits(18446744073709414634);
                    local[15] = s[0].clone();
                    block = 381;
                    continue;
                }
                376 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 381;
                        continue;
                    }
                    s[0] = int(-6421);
                    local[15] = s[0].clone();
                    block = 381;
                }
                381 => {
                    s[0] = local[0].clone();
                    s[1] = local[15].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"dangerSoft", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 395;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 392;
                        continue;
                    }
                    s[1] = bits(402619048);
                    block = 402;
                    continue;
                }
                392 => {
                    s[1] = bits(401101444);
                    block = 402;
                    continue;
                }
                395 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 400;
                        continue;
                    }
                    s[1] = bits(439926264);
                    block = 402;
                    continue;
                }
                400 => {
                    s[1] = bits(437817599);
                    block = 402;
                }
                402 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"dotColor", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[6].clone();
                    if s[0].i() != 0 {
                        block = 415;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 410;
                        continue;
                    }
                    s[0] = bits(775470584);
                    block = 412;
                    continue;
                }
                410 => {
                    s[0] = bits(690133247);
                    block = 412;
                }
                412 => {
                    local[9] = s[0].clone();
                    block = 420;
                    continue;
                }
                415 => {
                    s[0] = local[3].clone();
                    if s[0].i() != 0 {
                        block = 420;
                        continue;
                    }
                    s[0] = bits(703620756);
                    local[9] = s[0].clone();
                    block = 420;
                }
                420 => {
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    env.field(false, c"app/kabewe/engine/Theme", c"ambient1", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 434;
                        continue;
                    }
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 431;
                        continue;
                    }
                    s[1] = bits(614101759);
                    block = 441;
                    continue;
                }
                431 => {
                    s[1] = bits(704627842);
                    block = 441;
                    continue;
                }
                434 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 439;
                        continue;
                    }
                    s[1] = bits(620719784);
                    block = 441;
                    continue;
                }
                439 => {
                    s[1] = bits(620719005);
                    block = 441;
                }
                441 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"ambient2", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 448;
                        continue;
                    }
                    s[1] = int(22);
                    block = 450;
                    continue;
                }
                448 => {
                    s[1] = int(16);
                    block = 450;
                }
                450 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"cardRadiusDp", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 457;
                        continue;
                    }
                    s[1] = int(18);
                    block = 459;
                    continue;
                }
                457 => {
                    s[1] = int(14);
                    block = 459;
                }
                459 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"tileRadiusDp", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 466;
                        continue;
                    }
                    s[1] = float(0.0);
                    block = 468;
                    continue;
                }
                466 => {
                    s[1] = bits(18446744072652587008);
                    block = 468;
                }
                468 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"skewDeg", c"F", Float, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 476;
                        continue;
                    }
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"accentEnd", c"I", Int, s[1].p(), None)?;
                    block = 483;
                    continue;
                }
                476 => {
                    s[1] = local[6].clone();
                    if s[1].i() == 0 {
                        block = 481;
                        continue;
                    }
                    s[1] = bits(18446744073704056664);
                    block = 483;
                    continue;
                }
                481 => {
                    s[1] = bits(18446744073693847222);
                    block = 483;
                }
                483 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 491;
                        continue;
                    }
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"ok", c"I", Int, s[1].p(), None)?;
                    block = 493;
                    continue;
                }
                491 => {
                    s[1] = bits(18446744073693389896);
                    block = 493;
                }
                493 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"successInk", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 501;
                        continue;
                    }
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"warn", c"I", Int, s[1].p(), None)?;
                    block = 503;
                    continue;
                }
                501 => {
                    s[1] = bits(18446744073701704461);
                    block = 503;
                }
                503 => {
                    env.field(false, c"app/kabewe/engine/Theme", c"warningInk", c"I", Int, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Theme.applySystemBars(Landroid/app/Activity;Lapp/kabewe/engine/Theme;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Theme_applySystemBars__Landroid_app_Activity_2Lapp_kabewe_engine_Theme_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"android/app/Activity", c"getWindow", c"()Landroid/view/Window;", Object, s[0].p(), &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"bgCanvas", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/view/Window", c"setStatusBarColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"bgCanvas", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/view/Window", c"setNavigationBarColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = env.field(true, c"android/os/Build$VERSION", c"SDK_INT", c"I", Int, 0, None)?;
                    s[1] = int(30);
                    if s[0].i() < s[1].i() {
                        block = 34;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/view/Window",
                        c"getInsetsController",
                        c"()Landroid/view/WindowInsetsController;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    if s[0].p() == 0 {
                        block = 32;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[1].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"isDark", c"Z", Bool, s[1].p(), None)?;
                    if s[1].i() == 0 {
                        block = 26;
                        continue;
                    }
                    s[1] = int(0);
                    block = 28;
                    continue;
                }
                26 => {
                    s[1] = int(24);
                    block = 28;
                }
                28 => {
                    s[2] = int(24);
                    env.call(
                        Virtual,
                        c"android/view/WindowInsetsController",
                        c"setSystemBarsAppearance",
                        c"(II)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    return Ok(bits(0));
                }
                32 => {
                    return Ok(bits(0));
                }
                34 => {
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"android/view/Window", c"getDecorView", c"()Landroid/view/View;", Object, s[0].p(), &[])?;
                    s[1] = local[1].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"isDark", c"Z", Bool, s[1].p(), None)?;
                    if s[1].i() == 0 {
                        block = 42;
                        continue;
                    }
                    s[1] = int(0);
                    block = 44;
                    continue;
                }
                42 => {
                    s[1] = int(8208);
                    block = 44;
                }
                44 => {
                    env.call(Virtual, c"android/view/View", c"setSystemUiVisibility", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
