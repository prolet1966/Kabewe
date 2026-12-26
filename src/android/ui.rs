use super::jni::{Kind::*, Mode::*, *};
// Ui$DotGridDrawable.rustInit(Lapp/kabewe/engine/Theme;F)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024DotGridDrawable_rustInit__Lapp_kabewe_engine_Theme_2F(
    env: Env,
    this: usize,
    a0: usize,
    a1: f32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = float(a1);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"t",
                        c"Lapp/kabewe/engine/Theme;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"density", c"F", Float, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui$DotGridDrawable.onBoundsChange(Landroid/graphics/Rect;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024DotGridDrawable_onBoundsChange__Landroid_graphics_Rect_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 9] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Rect", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 5;
                        continue;
                    }
                    return Ok(bits(0));
                }
                5 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Rect", c"width", c"()I", Int, s[0].p(), &[])?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"android/graphics/Rect", c"height", c"()I", Int, s[1].p(), &[])?;
                    s[0] = env.call(Static, c"java/lang/Math", c"max", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                    s[0] = float(s[0].i() as f32);
                    s[1] = bits(1058139013);
                    s[0] = float(s[0].f() * s[1].f());
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/graphics/RadialGradient")?;
                    s[2] = s[1].clone();
                    s[3] = local[1].clone();
                    s[3] = env.field(false, c"android/graphics/Rect", c"right", c"I", Int, s[3].p(), None)?;
                    s[3] = float(s[3].i() as f32);
                    s[4] = local[1].clone();
                    s[4] = env.field(false, c"android/graphics/Rect", c"top", c"I", Int, s[4].p(), None)?;
                    s[4] = float(s[4].i() as f32);
                    s[5] = local[2].clone();
                    s[6] = local[0].clone();
                    s[6] =
                        env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"t", c"Lapp/kabewe/engine/Theme;", Object, s[6].p(), None)?;
                    s[6] = env.field(false, c"app/kabewe/engine/Theme", c"ambient1", c"I", Int, s[6].p(), None)?;
                    s[7] = int(0);
                    s[8] =
                        env.field(true, c"android/graphics/Shader$TileMode", c"CLAMP", c"Landroid/graphics/Shader$TileMode;", Object, 0, None)?;
                    env.call(
                        Special,
                        c"android/graphics/RadialGradient",
                        c"<init>",
                        c"(FFFIILandroid/graphics/Shader$TileMode;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0],
                    )?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"upper",
                        c"Landroid/graphics/Shader;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/graphics/RadialGradient")?;
                    s[2] = s[1].clone();
                    s[3] = local[1].clone();
                    s[3] = env.field(false, c"android/graphics/Rect", c"left", c"I", Int, s[3].p(), None)?;
                    s[3] = float(s[3].i() as f32);
                    s[4] = local[1].clone();
                    s[4] = env.field(false, c"android/graphics/Rect", c"bottom", c"I", Int, s[4].p(), None)?;
                    s[4] = float(s[4].i() as f32);
                    s[5] = local[2].clone();
                    s[6] = bits(1062165545);
                    s[5] = float(s[5].f() * s[6].f());
                    s[6] = local[0].clone();
                    s[6] =
                        env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"t", c"Lapp/kabewe/engine/Theme;", Object, s[6].p(), None)?;
                    s[6] = env.field(false, c"app/kabewe/engine/Theme", c"ambient2", c"I", Int, s[6].p(), None)?;
                    s[7] = int(0);
                    s[8] =
                        env.field(true, c"android/graphics/Shader$TileMode", c"CLAMP", c"Landroid/graphics/Shader$TileMode;", Object, 0, None)?;
                    env.call(
                        Special,
                        c"android/graphics/RadialGradient",
                        c"<init>",
                        c"(FFFIILandroid/graphics/Shader$TileMode;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0],
                    )?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"lower",
                        c"Landroid/graphics/Shader;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"density", c"F", Float, s[0].p(), None)?;
                    s[1] = bits(1099956224);
                    s[0] = float(s[0].f() * s[1].f());
                    local[3] = s[0].clone();
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Rect", c"width", c"()I", Int, s[0].p(), &[])?;
                    s[0] = float(s[0].i() as f32);
                    s[1] = local[3].clone();
                    s[0] = float(s[0].f() / s[1].f());
                    s[0] = double(s[0].f() as f64);
                    s[0] = env.call(Static, c"java/lang/Math", c"ceil", c"(D)D", Double, 0, &[s[0].0])?;
                    s[0] = int(s[0].d() as i32);
                    local[4] = s[0].clone();
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Rect", c"height", c"()I", Int, s[0].p(), &[])?;
                    s[0] = float(s[0].i() as f32);
                    s[1] = local[3].clone();
                    s[0] = float(s[0].f() / s[1].f());
                    s[0] = double(s[0].f() as f64);
                    s[0] = env.call(Static, c"java/lang/Math", c"ceil", c"(D)D", Double, 0, &[s[0].0])?;
                    s[0] = int(s[0].d() as i32);
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[4].clone();
                    s[2] = int(2);
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    s[2] = local[5].clone();
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    s[1] = env.array(Float, s[1].i(), None)?;
                    env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"dots", c"[F", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = int(0);
                    local[6] = s[0].clone();
                    s[0] = int(0);
                    local[7] = s[0].clone();
                    block = 86;
                }
                86 => {
                    s[0] = local[7].clone();
                    s[1] = local[5].clone();
                    if s[0].i() >= s[1].i() {
                        block = 137;
                        continue;
                    }
                    s[0] = int(0);
                    local[8] = s[0].clone();
                    block = 92;
                }
                92 => {
                    s[0] = local[8].clone();
                    s[1] = local[4].clone();
                    if s[0].i() >= s[1].i() {
                        block = 134;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[1] = int(1);
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    local[9] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"dots", c"[F", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = local[1].clone();
                    s[2] = env.field(false, c"android/graphics/Rect", c"left", c"I", Int, s[2].p(), None)?;
                    s[2] = float(s[2].i() as f32);
                    s[3] = local[8].clone();
                    s[3] = float(s[3].i() as f32);
                    s[4] = bits(1056964608);
                    s[3] = float(s[3].f() + s[4].f());
                    s[4] = local[3].clone();
                    s[3] = float(s[3].f() * s[4].f());
                    s[2] = float(s[2].f() + s[3].f());
                    env.at(Float, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"dots", c"[F", Object, s[0].p(), None)?;
                    s[1] = local[9].clone();
                    s[2] = local[1].clone();
                    s[2] = env.field(false, c"android/graphics/Rect", c"top", c"I", Int, s[2].p(), None)?;
                    s[2] = float(s[2].i() as f32);
                    s[3] = local[7].clone();
                    s[3] = float(s[3].i() as f32);
                    s[4] = bits(1056964608);
                    s[3] = float(s[3].f() + s[4].f());
                    s[4] = local[3].clone();
                    s[3] = float(s[3].f() * s[4].f());
                    s[2] = float(s[2].f() + s[3].f());
                    env.at(Float, s[0].p(), s[1].i(), Some(s[2].0))?;
                    local[8] = int(local[8].i().wrapping_add(1));
                    s[0] = local[9].clone();
                    s[1] = int(1);
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    local[6] = s[0].clone();
                    block = 92;
                    continue;
                }
                134 => {
                    local[7] = int(local[7].i().wrapping_add(1));
                    block = 86;
                    continue;
                }
                137 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui$DotGridDrawable.draw(Landroid/graphics/Canvas;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024DotGridDrawable_draw__Landroid_graphics_Canvas_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"dots", c"[F", Object, s[0].p(), None)?;
                    if s[0].p() != 0 {
                        block = 5;
                        continue;
                    }
                    return Ok(bits(0));
                }
                5 => {
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"t", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"bgCanvas", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/graphics/Canvas", c"drawColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(-1);
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"upper",
                        c"Landroid/graphics/Shader;",
                        Object,
                        s[1].p(),
                        None,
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
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"getBounds",
                        c"()Landroid/graphics/Rect;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawRect",
                        c"(Landroid/graphics/Rect;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"lower",
                        c"Landroid/graphics/Shader;",
                        Object,
                        s[1].p(),
                        None,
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
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"getBounds",
                        c"()Landroid/graphics/Rect;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawRect",
                        c"(Landroid/graphics/Rect;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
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
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"t", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"dotColor", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"density", c"F", Float, s[1].p(), None)?;
                    s[2] = bits(1069966950);
                    s[1] = float(s[1].f() * s[2].f());
                    env.call(Virtual, c"android/graphics/Paint", c"setStrokeWidth", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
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
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Ui$DotGridDrawable", c"dots", c"[F", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawPoints",
                        c"([FLandroid/graphics/Paint;)V",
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
// Ui$Painted.rustInit()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024Painted_rustInit__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/graphics/Paint")?;
                    s[2] = s[1].clone();
                    s[3] = int(1);
                    env.call(Special, c"android/graphics/Paint", c"<init>", c"(I)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Ui$Painted", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui$Painted.getOpacity()I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024Painted_getOpacity__(env: Env, this: usize) -> i32 {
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
// Ui$Painted.setAlpha(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024Painted_setAlpha__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Ui$Painted", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"android/graphics/Paint", c"setAlpha", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Ui$Painted", c"invalidateSelf", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui$Painted.setColorFilter(Landroid/graphics/ColorFilter;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024Painted_setColorFilter__Landroid_graphics_ColorFilter_2(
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
                    s[0] = env.field(false, c"app/kabewe/engine/Ui$Painted", c"paint", c"Landroid/graphics/Paint;", Object, s[0].p(), None)?;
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
                    env.call(Virtual, c"app/kabewe/engine/Ui$Painted", c"invalidateSelf", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui$SkewGradientDrawable.rustInit(IIIFII)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024SkewGradientDrawable_rustInit__IIIFII(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: f32,
    a4: i32,
    a5: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        local[4] = float(a3);
        local[5] = bits(a4 as u64);
        local[6] = bits(a5 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/graphics/Path")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"android/graphics/Path", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"path",
                        c"Landroid/graphics/Path;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"start", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"end", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"radius", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[5].clone();
                    env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"stroke", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"width", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[4].clone();
                    s[1] = double(s[1].f() as f64);
                    s[1] = env.call(Static, c"java/lang/Math", c"toRadians", c"(D)D", Double, 0, &[s[1].0])?;
                    s[1] = env.call(Static, c"java/lang/Math", c"tan", c"(D)D", Double, 0, &[s[1].0])?;
                    s[1] = float(s[1].d() as f32);
                    env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"slope", c"F", Float, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui$SkewGradientDrawable.onBoundsChange(Landroid/graphics/Rect;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024SkewGradientDrawable_onBoundsChange__Landroid_graphics_Rect_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 10] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Rect", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 5;
                        continue;
                    }
                    return Ok(bits(0));
                }
                5 => {
                    s[0] = env.alloc(c"android/graphics/RectF")?;
                    s[1] = s[0].clone();
                    s[2] = local[1].clone();
                    env.call(Special, c"android/graphics/RectF", c"<init>", c"(Landroid/graphics/Rect;)V", Void, s[1].p(), &[s[2].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Rect", c"width", c"()I", Int, s[0].p(), &[])?;
                    s[0] = float(s[0].i() as f32);
                    s[1] = bits(1041194025);
                    s[0] = float(s[0].f() * s[1].f());
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"slope", c"F", Float, s[1].p(), None)?;
                    s[1] = env.call(Static, c"java/lang/Math", c"abs", c"(F)F", Float, 0, &[s[1].0])?;
                    s[2] = local[1].clone();
                    s[2] = env.call(Virtual, c"android/graphics/Rect", c"height", c"()I", Int, s[2].p(), &[])?;
                    s[2] = float(s[2].i() as f32);
                    s[1] = float(s[1].f() * s[2].f());
                    s[2] = float(2.0);
                    s[1] = float(s[1].f() / s[2].f());
                    s[0] = env.call(Static, c"java/lang/Math", c"min", c"(FF)F", Float, 0, &[s[0].0, s[1].0])?;
                    local[3] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"width", c"I", Int, s[1].p(), None)?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = float(2.0);
                    s[1] = float(s[1].f() / s[2].f());
                    s[2] = local[3].clone();
                    s[1] = float(s[1].f() + s[2].f());
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"width", c"I", Int, s[2].p(), None)?;
                    s[2] = float(s[2].i() as f32);
                    s[3] = float(2.0);
                    s[2] = float(s[2].f() / s[3].f());
                    env.call(Virtual, c"android/graphics/RectF", c"inset", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"path",
                        c"Landroid/graphics/Path;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"android/graphics/Path", c"reset", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"path",
                        c"Landroid/graphics/Path;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[2].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"radius", c"I", Int, s[2].p(), None)?;
                    s[2] = float(s[2].i() as f32);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"radius", c"I", Int, s[3].p(), None)?;
                    s[3] = float(s[3].i() as f32);
                    s[4] = env.field(true, c"android/graphics/Path$Direction", c"CW", c"Landroid/graphics/Path$Direction;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/graphics/Path",
                        c"addRoundRect",
                        c"(Landroid/graphics/RectF;FFLandroid/graphics/Path$Direction;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"slope", c"F", Float, s[0].p(), None)?;
                    s[1] = float(0.0);
                    s[0] = int(if s[0].f() == s[1].f() {
                        0
                    } else if s[0].f() > s[1].f() {
                        1
                    } else {
                        -1
                    });
                    if s[0].i() == 0 {
                        block = 85;
                        continue;
                    }
                    s[0] = env.alloc(c"android/graphics/Matrix")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"android/graphics/Matrix", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[3].clone();
                    s[2] = float(2.0);
                    s[1] = float(s[1].f() * s[2].f());
                    s[2] = local[1].clone();
                    s[2] = env.call(Virtual, c"android/graphics/Rect", c"height", c"()I", Int, s[2].p(), &[])?;
                    s[2] = float(s[2].i() as f32);
                    s[1] = float(s[1].f() / s[2].f());
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"slope", c"F", Float, s[2].p(), None)?;
                    s[1] = env.call(Static, c"java/lang/Math", c"copySign", c"(FF)F", Float, 0, &[s[1].0, s[2].0])?;
                    s[2] = float(0.0);
                    s[3] = local[2].clone();
                    s[3] = env.call(Virtual, c"android/graphics/RectF", c"centerX", c"()F", Float, s[3].p(), &[])?;
                    s[4] = local[2].clone();
                    s[4] = env.call(Virtual, c"android/graphics/RectF", c"centerY", c"()F", Float, s[4].p(), &[])?;
                    env.call(Virtual, c"android/graphics/Matrix", c"setSkew", c"(FFFF)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"path",
                        c"Landroid/graphics/Path;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[4].clone();
                    env.call(Virtual, c"android/graphics/Path", c"transform", c"(Landroid/graphics/Matrix;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 85;
                }
                85 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"start", c"I", Int, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"end", c"I", Int, s[2].p(), None)?;
                    if s[1].i() != s[2].i() {
                        block = 94;
                        continue;
                    }
                    s[1] = bits(0);
                    block = 115;
                    continue;
                }
                94 => {
                    s[1] = env.alloc(c"android/graphics/LinearGradient")?;
                    s[2] = s[1].clone();
                    s[3] = local[1].clone();
                    s[3] = env.field(false, c"android/graphics/Rect", c"left", c"I", Int, s[3].p(), None)?;
                    s[3] = float(s[3].i() as f32);
                    s[4] = local[1].clone();
                    s[4] = env.field(false, c"android/graphics/Rect", c"top", c"I", Int, s[4].p(), None)?;
                    s[4] = float(s[4].i() as f32);
                    s[5] = local[1].clone();
                    s[5] = env.field(false, c"android/graphics/Rect", c"right", c"I", Int, s[5].p(), None)?;
                    s[5] = float(s[5].i() as f32);
                    s[6] = local[1].clone();
                    s[6] = env.field(false, c"android/graphics/Rect", c"bottom", c"I", Int, s[6].p(), None)?;
                    s[6] = float(s[6].i() as f32);
                    s[7] = local[0].clone();
                    s[7] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"start", c"I", Int, s[7].p(), None)?;
                    s[8] = local[0].clone();
                    s[8] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"end", c"I", Int, s[8].p(), None)?;
                    s[9] =
                        env.field(true, c"android/graphics/Shader$TileMode", c"CLAMP", c"Landroid/graphics/Shader$TileMode;", Object, 0, None)?;
                    env.call(
                        Special,
                        c"android/graphics/LinearGradient",
                        c"<init>",
                        c"(FFFFIILandroid/graphics/Shader$TileMode;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0, s[9].0],
                    )?;
                    block = 115;
                }
                115 => {
                    env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"gradient",
                        c"Landroid/graphics/Shader;",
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
// Ui$SkewGradientDrawable.draw(Landroid/graphics/Canvas;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_00024SkewGradientDrawable_draw__Landroid_graphics_Canvas_2(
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = env.field(true, c"android/graphics/Paint$Style", c"FILL", c"Landroid/graphics/Paint$Style;", Object, 0, None)?;
                    env.call(Virtual, c"android/graphics/Paint", c"setStyle", c"(Landroid/graphics/Paint$Style;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"gradient",
                        c"Landroid/graphics/Shader;",
                        Object,
                        s[1].p(),
                        None,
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"gradient",
                        c"Landroid/graphics/Shader;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    if s[1].p() != 0 {
                        block = 19;
                        continue;
                    }
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"start", c"I", Int, s[1].p(), None)?;
                    block = 21;
                    continue;
                }
                19 => {
                    s[1] = int(-1);
                    block = 21;
                }
                21 => {
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"path",
                        c"Landroid/graphics/Path;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawPath",
                        c"(Landroid/graphics/Path;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"width", c"I", Int, s[0].p(), None)?;
                    if s[0].i() <= 0 {
                        block = 58;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = env.field(true, c"android/graphics/Paint$Style", c"STROKE", c"Landroid/graphics/Paint$Style;", Object, 0, None)?;
                    env.call(Virtual, c"android/graphics/Paint", c"setStyle", c"(Landroid/graphics/Paint$Style;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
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
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"width", c"I", Int, s[1].p(), None)?;
                    s[1] = float(s[1].i() as f32);
                    env.call(Virtual, c"android/graphics/Paint", c"setStrokeWidth", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Ui$SkewGradientDrawable", c"stroke", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/graphics/Paint", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"path",
                        c"Landroid/graphics/Path;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"paint",
                        c"Landroid/graphics/Paint;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawPath",
                        c"(Landroid/graphics/Path;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    block = 58;
                }
                58 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui.dp(Landroid/content/Context;I)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_dp__Landroid_content_Context_2I(env: Env, this: usize, a0: usize, a1: i32) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = float(s[0].i() as f32);
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Virtual,
                        c"android/content/Context",
                        c"getResources",
                        c"()Landroid/content/res/Resources;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[1] = env.call(
                        Virtual,
                        c"android/content/res/Resources",
                        c"getDisplayMetrics",
                        c"()Landroid/util/DisplayMetrics;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[1] = env.field(false, c"android/util/DisplayMetrics", c"density", c"F", Float, s[1].p(), None)?;
                    s[0] = float(s[0].f() * s[1].f());
                    s[0] = env.call(Static, c"java/lang/Math", c"round", c"(F)I", Int, 0, &[s[0].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// Ui.dotGrid(Landroid/content/Context;Lapp/kabewe/engine/Theme;)Landroid/graphics/drawable/Drawable;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_dotGrid__Landroid_content_Context_2Lapp_kabewe_engine_Theme_2(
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
                    s[0] = env.alloc(c"app/kabewe/engine/Ui$DotGridDrawable")?;
                    s[1] = s[0].clone();
                    s[2] = local[1].clone();
                    s[3] = local[0].clone();
                    s[3] = env.call(
                        Virtual,
                        c"android/content/Context",
                        c"getResources",
                        c"()Landroid/content/res/Resources;",
                        Object,
                        s[3].p(),
                        &[],
                    )?;
                    s[3] = env.call(
                        Virtual,
                        c"android/content/res/Resources",
                        c"getDisplayMetrics",
                        c"()Landroid/util/DisplayMetrics;",
                        Object,
                        s[3].p(),
                        &[],
                    )?;
                    s[3] = env.field(false, c"android/util/DisplayMetrics", c"density", c"F", Float, s[3].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Ui$DotGridDrawable",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Theme;F)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.round(IIII)Landroid/graphics/drawable/GradientDrawable;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_round__IIII(env: Env, this: usize, a0: i32, a1: i32, a2: i32, a3: i32) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/graphics/drawable/GradientDrawable")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"android/graphics/drawable/GradientDrawable", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    env.call(Virtual, c"android/graphics/drawable/GradientDrawable", c"setColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[1].clone();
                    s[1] = float(s[1].i() as f32);
                    env.call(Virtual, c"android/graphics/drawable/GradientDrawable", c"setCornerRadius", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[3].clone();
                    if s[0].i() <= 0 {
                        block = 18;
                        continue;
                    }
                    s[0] = local[4].clone();
                    s[1] = local[3].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/drawable/GradientDrawable",
                        c"setStroke",
                        c"(II)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    block = 18;
                }
                18 => {
                    s[0] = local[4].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.ripple(Lapp/kabewe/engine/Theme;Landroid/graphics/drawable/Drawable;)Landroid/graphics/drawable/Drawable;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_ripple__Lapp_kabewe_engine_Theme_2Landroid_graphics_drawable_Drawable_2(
    env: Env,
    this: usize,
    a0: usize,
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
                    s[0] = env.alloc(c"android/graphics/drawable/RippleDrawable")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Theme", c"accentSoft", c"I", Int, s[2].p(), None)?;
                    s[2] = env.call(
                        Static,
                        c"android/content/res/ColorStateList",
                        c"valueOf",
                        c"(I)Landroid/content/res/ColorStateList;",
                        Object,
                        0,
                        &[s[2].0],
                    )?;
                    s[3] = local[1].clone();
                    s[4] = bits(0);
                    env.call(
                        Special,
                        c"android/graphics/drawable/RippleDrawable",
                        c"<init>",
                        c"(Landroid/content/res/ColorStateList;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V",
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
// Ui.surface(Lapp/kabewe/engine/Home;Z)Landroid/graphics/drawable/Drawable;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_surface__Lapp_kabewe_engine_Home_2Z(env: Env, this: usize, a0: usize, a1: u8) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"bgSurface", c"I", Int, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Theme", c"cardRadiusDp", c"I", Int, s[2].p(), None)?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[1].clone();
                    if s[2].i() == 0 {
                        block = 15;
                        continue;
                    }
                    s[2] = local[2].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Theme", c"accentStart", c"I", Int, s[2].p(), None)?;
                    block = 18;
                    continue;
                }
                15 => {
                    s[2] = local[2].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Theme", c"border", c"I", Int, s[2].p(), None)?;
                    block = 18;
                }
                18 => {
                    s[3] = local[0].clone();
                    s[4] = local[1].clone();
                    if s[4].i() == 0 {
                        block = 24;
                        continue;
                    }
                    s[4] = int(2);
                    block = 26;
                    continue;
                }
                24 => {
                    s[4] = int(1);
                    block = 26;
                }
                26 => {
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"round",
                        c"(IIII)Landroid/graphics/drawable/GradientDrawable;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.action(Lapp/kabewe/engine/Home;ZI)Landroid/graphics/drawable/Drawable;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_action__Lapp_kabewe_engine_Home_2ZI(
    env: Env,
    this: usize,
    a0: usize,
    a1: u8,
    a2: i32,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 9] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"skewDeg", c"F", Float, s[1].p(), None)?;
                    s[2] = float(0.0);
                    s[1] = int(if s[1].f() == s[2].f() {
                        0
                    } else if s[1].f() > s[2].f() {
                        1
                    } else {
                        -1
                    });
                    if s[1].i() != 0 {
                        block = 12;
                        continue;
                    }
                    s[1] = int(32);
                    block = 14;
                    continue;
                }
                12 => {
                    s[1] = int(11);
                    block = 14;
                }
                14 => {
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[4] = s[0].clone();
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 22;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"accentStart", c"I", Int, s[0].p(), None)?;
                    block = 24;
                    continue;
                }
                22 => {
                    s[0] = local[2].clone();
                    block = 24;
                }
                24 => {
                    local[5] = s[0].clone();
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 31;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"accentEnd", c"I", Int, s[0].p(), None)?;
                    local[2] = s[0].clone();
                    block = 31;
                }
                31 => {
                    s[0] = local[3].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/Ui$SkewGradientDrawable")?;
                    s[2] = s[1].clone();
                    s[3] = local[5].clone();
                    s[4] = local[2].clone();
                    s[5] = local[4].clone();
                    s[6] = local[3].clone();
                    s[6] = env.field(false, c"app/kabewe/engine/Theme", c"skewDeg", c"F", Float, s[6].p(), None)?;
                    s[7] = int(0);
                    s[8] = int(0);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Ui$SkewGradientDrawable",
                        c"<init>",
                        c"(IIIFII)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0],
                    )?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"ripple",
                        c"(Lapp/kabewe/engine/Theme;Landroid/graphics/drawable/Drawable;)Landroid/graphics/drawable/Drawable;",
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
// Ui.text(Landroid/content/Context;Ljava/lang/String;FIZ)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_text__Landroid_content_Context_2Ljava_lang_String_2FIZ(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: f32,
    a3: i32,
    a4: u8,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = float(a2);
        local[3] = bits(a3 as u64);
        local[4] = bits(a4 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/widget/TextView")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"android/widget/TextView", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[5] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = local[1].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[5].clone();
                    s[1] = local[2].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setTextSize", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[5].clone();
                    s[1] = local[3].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    if s[0].i() == 0 {
                        block = 20;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[1] = env.field(true, c"android/graphics/Typeface", c"DEFAULT_BOLD", c"Landroid/graphics/Typeface;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setTypeface",
                        c"(Landroid/graphics/Typeface;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    block = 20;
                }
                20 => {
                    s[0] = local[5].clone();
                    s[1] = int(0);
                    env.call(Virtual, c"android/widget/TextView", c"setIncludeFontPadding", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[5].clone();
                    s[1] = float(0.0);
                    s[2] = bits(1066024305);
                    env.call(Virtual, c"android/widget/TextView", c"setLineSpacing", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[5].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.mono(Lapp/kabewe/engine/Home;Ljava/lang/String;II)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_mono__Lapp_kabewe_engine_Home_2Ljava_lang_String_2II(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
    a3: i32,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[2] = float(s[2].i() as f32);
                    s[3] = local[3].clone();
                    s[4] = int(0);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"text",
                        c"(Landroid/content/Context;Ljava/lang/String;FIZ)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = env.field(true, c"android/graphics/Typeface", c"MONOSPACE", c"Landroid/graphics/Typeface;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setTypeface",
                        c"(Landroid/graphics/Typeface;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[4].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.icon(Landroid/widget/TextView;Lapp/kabewe/engine/Icons$Glyph;IIZ)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_icon__Landroid_widget_TextView_2Lapp_kabewe_engine_Icons_00024Glyph_2IIZ(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
    a3: i32,
    a4: u8,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;9]=core::array::from_fn(|_|bits(0));let mut s:[V;5]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
local[4]=bits(a4 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=env.alloc(c"app/kabewe/engine/Icons")?;
s[1]=s[0].clone();
s[2]=local[1].clone();
s[3]=local[2].clone();
env.call(Special,c"app/kabewe/engine/Icons",c"<init>",c"(Lapp/kabewe/engine/Icons$Glyph;I)V",Void,s[1].p(),&[s[2].0,s[3].0])?;
local[5]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"android/widget/TextView",c"getContext",c"()Landroid/content/Context;",Object,s[0].p(),&[])?;
s[1]=local[3].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Ui",c"dp",c"(Landroid/content/Context;I)I",Int,0,&[s[0].0,s[1].0])?;
local[6]=s[0].clone();
s[0]=int(0);
local[7]=s[0].clone();
s[0]=local[5].clone();
s[1]=int(0);
s[2]=int(0);
s[3]=local[6].clone();
s[4]=local[6].clone();
env.call(Virtual,c"app/kabewe/engine/Icons",c"setBounds",c"(IIII)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=local[4].clone();
if s[0].i()==0{block=24;continue;}
s[0]=bits(0);
block=26;continue;
},
24=>{
s[0]=local[5].clone();
block=26;
},
26=>{
local[8]=s[0].clone();
s[0]=local[4].clone();
if s[0].i()!=0{block=32;continue;}
s[0]=bits(0);
local[5]=s[0].clone();
block=32;
},
32=>{
s[0]=local[0].clone();
s[1]=local[8].clone();
s[2]=local[5].clone();
s[3]=bits(0);
s[4]=bits(0);
env.call(Virtual,c"android/widget/TextView",c"setCompoundDrawablesRelative",c"(Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"android/widget/TextView",c"length",c"()I",Int,s[0].p(),&[])?;
if s[0].i()==0{block=53;continue;}
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"android/widget/TextView",c"getContext",c"()Landroid/content/Context;",Object,s[0].p(),&[])?;
s[1]=local[4].clone();
if s[1].i()==0{block=48;continue;}
s[1]=int(5);
block=50;continue;
},
48=>{
s[1]=int(7);
block=50;
},
50=>{
s[0]=env.call(Static,c"app/kabewe/engine/Ui",c"dp",c"(Landroid/content/Context;I)I",Int,0,&[s[0].0,s[1].0])?;
local[7]=s[0].clone();
block=53;
},
53=>{
s[0]=local[0].clone();
s[1]=local[7].clone();
env.call(Virtual,c"android/widget/TextView",c"setCompoundDrawablePadding",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[4].clone();
if s[0].i()!=0{block=67;continue;}
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"android/widget/TextView",c"length",c"()I",Int,s[0].p(),&[])?;
if s[0].i()!=0{block=67;continue;}
s[0]=local[0].clone();
s[1]=local[6].clone();
s[2]=local[0].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Ui",c"bind0",c"(ILandroid/widget/TextView;)Landroid/view/View$OnLayoutChangeListener;",Object,0,&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/widget/TextView",c"addOnLayoutChangeListener",c"(Landroid/view/View$OnLayoutChangeListener;)V",Void,s[0].p(),&[s[1].0])?;
block=67;
},
67=>{
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Ui.iconAction0(ILandroid/widget/TextView;Landroid/view/View;IIIIIIII)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_iconAction0__ILandroid_widget_TextView_2Landroid_view_View_2IIIIIIII(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: usize,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    a9: i32,
    a10: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 12] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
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
        local[10] = bits(a10 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(0);
                    s[1] = local[5].clone();
                    s[2] = local[3].clone();
                    s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                    s[2] = local[0].clone();
                    s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                    s[2] = int(2);
                    if s[2].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[1] = bits(s[1].i().wrapping_div(s[2].i()) as u64);
                    s[0] = env.call(Static, c"java/lang/Math", c"max", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                    local[11] = s[0].clone();
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/widget/TextView", c"getPaddingLeft", c"()I", Int, s[0].p(), &[])?;
                    s[1] = local[11].clone();
                    if s[0].i() == s[1].i() {
                        block = 21;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = local[11].clone();
                    s[2] = int(0);
                    s[3] = local[11].clone();
                    s[4] = int(0);
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    block = 21;
                }
                21 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui.kicker(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_kicker__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
    let result=env.finish((||->R{
let mut local:[V;4]=core::array::from_fn(|_|bits(0));let mut s:[V;8]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[1]=local[1].clone();
s[2]=int(10);
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[3].p(),None)?;
s[3]=env.field(false,c"app/kabewe/engine/Theme",c"ink",c"I",Int,s[3].p(),None)?;
s[0]=env.call(Static,c"app/kabewe/engine/Ui",c"mono",c"(Lapp/kabewe/engine/Home;Ljava/lang/String;II)Landroid/widget/TextView;",Object,0,&[s[0].0,s[1].0,s[2].0,s[3].0])?;
local[2]=s[0].clone();
s[0]=local[2].clone();
s[1]=bits(1034818683);
env.call(Virtual,c"android/widget/TextView",c"setLetterSpacing",c"(F)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[2].clone();
s[1]=int(16);
env.call(Virtual,c"android/widget/TextView",c"setGravity",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=env.alloc(c"app/kabewe/engine/Ui$SkewGradientDrawable")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[2].p(),None)?;
s[2]=env.field(false,c"app/kabewe/engine/Theme",c"accentStart",c"I",Int,s[2].p(),None)?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[3].p(),None)?;
s[3]=env.field(false,c"app/kabewe/engine/Theme",c"accentEnd",c"I",Int,s[3].p(),None)?;
s[4]=local[0].clone();
s[5]=int(1);
s[4]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[4].p(),&[s[5].0])?;
s[5]=bits(18446744072656781312);
s[6]=int(0);
s[7]=int(0);
env.call(Special,c"app/kabewe/engine/Ui$SkewGradientDrawable",c"<init>",c"(IIIFII)V",Void,s[1].p(),&[s[2].0,s[3].0,s[4].0,s[5].0,s[6].0,s[7].0])?;
local[3]=s[0].clone();
s[0]=local[3].clone();
s[1]=int(0);
s[2]=int(0);
s[3]=local[0].clone();
s[4]=int(5);
s[3]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[3].p(),&[s[4].0])?;
s[4]=local[0].clone();
s[5]=int(12);
s[4]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[4].p(),&[s[5].0])?;
env.call(Virtual,c"app/kabewe/engine/Ui$SkewGradientDrawable",c"setBounds",c"(IIII)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=local[2].clone();
s[1]=local[3].clone();
s[2]=bits(0);
s[3]=bits(0);
s[4]=bits(0);
env.call(Virtual,c"android/widget/TextView",c"setCompoundDrawables",c"(Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=local[2].clone();
s[1]=local[0].clone();
s[2]=int(7);
s[1]=env.call(Virtual,c"app/kabewe/engine/Home",c"dp",c"(I)I",Int,s[1].p(),&[s[2].0])?;
env.call(Virtual,c"android/widget/TextView",c"setCompoundDrawablePadding",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[2].clone();
return Ok(s[0].clone());
},_=>unreachable!()}}
})());
    result as usize
}
// Ui.heading(Lapp/kabewe/engine/Home;Ljava/lang/String;Ljava/lang/String;)Landroid/widget/LinearLayout;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_heading__Lapp_kabewe_engine_Home_2Ljava_lang_String_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"column",
                        c"(Landroid/content/Context;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"kicker",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(Virtual, c"android/widget/LinearLayout", c"addView", c"(Landroid/view/View;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = bits(1102053376);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[3].p(), None)?;
                    s[4] = int(1);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"text",
                        c"(Landroid/content/Context;Ljava/lang/String;FIZ)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = int(0);
                    s[2] = local[0].clone();
                    s[3] = int(3);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = int(0);
                    s[4] = int(0);
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[3].clone();
                    s[1] = local[4].clone();
                    env.call(Virtual, c"android/widget/LinearLayout", c"addView", c"(Landroid/view/View;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[3].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.interactive(Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_interactive__Landroid_view_View_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"android/view/View", c"getContext", c"()Landroid/content/Context;", Object, s[1].p(), &[])?;
                    s[2] = int(48);
                    s[1] = env.call(Static, c"app/kabewe/engine/Ui", c"dp", c"(Landroid/content/Context;I)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.call(Virtual, c"android/view/View", c"setMinimumHeight", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = int(env.instance(s[0].p(), c"android/widget/TextView")? as i32);
                    if s[0].i() == 0 {
                        block = 17;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.cast(s[0].p(), c"android/widget/TextView")?;
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"android/view/View", c"getContext", c"()Landroid/content/Context;", Object, s[1].p(), &[])?;
                    s[2] = int(48);
                    s[1] = env.call(Static, c"app/kabewe/engine/Ui", c"dp", c"(Landroid/content/Context;I)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.call(Virtual, c"android/widget/TextView", c"setMinHeight", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 17;
                }
                17 => {
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"android/view/View", c"setClickable", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"android/view/View", c"setFocusable", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui.control(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_control__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = bits(1096810496);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[3].p(), None)?;
                    s[4] = int(1);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"text",
                        c"(Landroid/content/Context;Ljava/lang/String;FIZ)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = int(14);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[3] = int(7);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[4] = int(14);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[4] = local[0].clone();
                    s[5] = int(7);
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[4].p(), &[s[5].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[2].clone();
                    env.call(Static, c"app/kabewe/engine/Ui", c"interactive", c"(Landroid/view/View;)V", Void, 0, &[s[0].0])?;
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.primaryButton(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_primaryButton__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"control",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"accentOn", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/TextView", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = int(1);
                    s[3] = int(0);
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"isDark", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 32;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = int(2);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = float(0.0);
                    s[3] = local[0].clone();
                    s[4] = int(1);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[3] = float(s[3].i() as f32);
                    s[4] = bits(1426070858);
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setShadowLayer",
                        c"(FFFI)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    block = 32;
                }
                32 => {
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.tonalButton(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_tonalButton__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"control",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = int(0);
                    s[3] = local[0].clone();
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
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/TextView", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.ghostButton(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_ghostButton__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"control",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[4] = int(14);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[4] = int(0);
                    s[5] = int(0);
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"round",
                        c"(IIII)Landroid/graphics/drawable/GradientDrawable;",
                        Object,
                        0,
                        &[s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"ripple",
                        c"(Lapp/kabewe/engine/Theme;Landroid/graphics/drawable/Drawable;)Landroid/graphics/drawable/Drawable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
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
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/TextView", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.button(Lapp/kabewe/engine/Home;Ljava/lang/String;Z)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_button__Lapp_kabewe_engine_Home_2Ljava_lang_String_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
) -> usize {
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
                    s[0] = local[2].clone();
                    if s[0].i() == 0 {
                        block = 7;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"primaryButton",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    block = 11;
                    continue;
                }
                7 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"tonalButton",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    block = 11;
                }
                11 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.chip(Lapp/kabewe/engine/Home;Ljava/lang/String;Z)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_chip__Lapp_kabewe_engine_Home_2Ljava_lang_String_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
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
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"control",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = bits(1095761920);
                    env.call(Virtual, c"android/widget/TextView", c"setTextSize", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"styleChip",
                        c"(Lapp/kabewe/engine/Home;Landroid/widget/TextView;Z)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    s[0] = local[3].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.styleChip(Lapp/kabewe/engine/Home;Landroid/widget/TextView;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_styleChip__Lapp_kabewe_engine_Home_2Landroid_widget_TextView_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 9] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setSelected", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    local[3] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    if s[1].i() == 0 {
                        block = 13;
                        continue;
                    }
                    s[1] = local[3].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"accentOn", c"I", Int, s[1].p(), None)?;
                    block = 16;
                    continue;
                }
                13 => {
                    s[1] = local[3].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[1].p(), None)?;
                    block = 16;
                }
                16 => {
                    env.call(Virtual, c"android/widget/TextView", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    s[1] = env.alloc(c"android/graphics/drawable/InsetDrawable")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    s[4] = local[2].clone();
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[5].p(), None)?;
                    s[5] = env.field(false, c"app/kabewe/engine/Theme", c"bgSurface", c"I", Int, s[5].p(), None)?;
                    s[3] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"action",
                        c"(Lapp/kabewe/engine/Home;ZI)Landroid/graphics/drawable/Drawable;",
                        Object,
                        0,
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    s[4] = int(0);
                    s[5] = local[0].clone();
                    s[6] = int(5);
                    s[5] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[5].p(), &[s[6].0])?;
                    s[6] = int(0);
                    s[7] = local[0].clone();
                    s[8] = int(5);
                    s[7] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[7].p(), &[s[8].0])?;
                    env.call(
                        Special,
                        c"android/graphics/drawable/InsetDrawable",
                        c"<init>",
                        c"(Landroid/graphics/drawable/Drawable;IIII)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0, s[6].0, s[7].0],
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
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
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
                    s[0] = env.field(false, c"android/content/res/Configuration", c"screenWidthDp", c"I", Int, s[0].p(), None)?;
                    s[1] = int(410);
                    if s[0].i() >= s[1].i() {
                        block = 45;
                        continue;
                    }
                    s[0] = int(9);
                    block = 47;
                    continue;
                }
                45 => {
                    s[0] = int(16);
                    block = 47;
                }
                47 => {
                    local[4] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[2] = local[4].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[4] = local[4].clone();
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[4] = int(0);
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[2] = int(50);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    env.call(Virtual, c"android/widget/TextView", c"setMinWidth", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Ui.statusPill(Lapp/kabewe/engine/Home;Ljava/lang/String;II)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_statusPill__Lapp_kabewe_engine_Home_2Ljava_lang_String_2II(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
    a3: i32,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = bits(1094713344);
                    s[3] = local[2].clone();
                    s[4] = int(1);
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"text",
                        c"(Landroid/content/Context;Ljava/lang/String;FIZ)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[2] = int(10);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[3] = int(5);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[4] = int(10);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[4] = local[0].clone();
                    s[5] = int(5);
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[4].p(), &[s[5].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[4].clone();
                    s[1] = local[3].clone();
                    s[2] = local[0].clone();
                    s[3] = int(20);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = int(0);
                    s[4] = int(0);
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"round",
                        c"(IIII)Landroid/graphics/drawable/GradientDrawable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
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
                    s[0] = local[4].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.column(Landroid/content/Context;)Landroid/widget/LinearLayout;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_column__Landroid_content_Context_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/widget/LinearLayout")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"android/widget/LinearLayout", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[1] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"android/widget/LinearLayout", c"setOrientation", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.card(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_card__Lapp_kabewe_engine_Home_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"column",
                        c"(Landroid/content/Context;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[1] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[2] = int(0);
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
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[1].p(), None)?;
                    if s[1].i() == 0 {
                        block = 15;
                        continue;
                    }
                    s[1] = int(18);
                    block = 17;
                    continue;
                }
                15 => {
                    s[1] = int(14);
                    block = 17;
                }
                17 => {
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[2] = local[2].clone();
                    s[3] = local[2].clone();
                    s[4] = local[2].clone();
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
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
// Ui.row(Landroid/content/Context;)Landroid/widget/LinearLayout;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_row__Landroid_content_Context_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/widget/LinearLayout")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"android/widget/LinearLayout", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[1] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = int(16);
                    env.call(Virtual, c"android/widget/LinearLayout", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.weight()Landroid/widget/LinearLayout$LayoutParams;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_weight__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(-2);
                    s[4] = float(1.0);
                    env.call(
                        Special,
                        c"android/widget/LinearLayout$LayoutParams",
                        c"<init>",
                        c"(IIF)V",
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
// Ui.gap(Landroid/content/Context;I)Landroid/widget/LinearLayout$LayoutParams;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_gap__Landroid_content_Context_2I(env: Env, this: usize, a0: usize, a1: i32) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
                    s[1] = s[0].clone();
                    s[2] = int(-1);
                    s[3] = int(-2);
                    env.call(Special, c"android/widget/LinearLayout$LayoutParams", c"<init>", c"(II)V", Void, s[1].p(), &[s[2].0, s[3].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[1] = env.call(Static, c"app/kabewe/engine/Ui", c"dp", c"(Landroid/content/Context;I)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"android/widget/LinearLayout$LayoutParams", c"topMargin", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Ui.addAction(Landroid/widget/LinearLayout;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_addAction__Landroid_widget_LinearLayout_2Landroid_view_View_2(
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
                    s[0] =
                        env.call(Static, c"app/kabewe/engine/Ui", c"weight", c"()Landroid/widget/LinearLayout$LayoutParams;", Object, 0, &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"android/widget/LinearLayout", c"getChildCount", c"()I", Int, s[0].p(), &[])?;
                    if s[0].i() <= 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"getContext",
                        c"()Landroid/content/Context;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[2] = int(8);
                    s[1] = env.call(Static, c"app/kabewe/engine/Ui", c"dp", c"(Landroid/content/Context;I)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.call(Virtual, c"android/widget/LinearLayout$LayoutParams", c"setMarginStart", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 12;
                }
                12 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"addView",
                        c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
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
// Ui.lambda$icon$0(ILandroid/widget/TextView;Landroid/view/View;IIIIIIII)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Ui_lambda_00024icon_000240__ILandroid_widget_TextView_2Landroid_view_View_2IIIIIIII(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: usize,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    a9: i32,
    a10: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 11] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 11] = core::array::from_fn(|_| bits(0));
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
        local[10] = bits(a10 as u64);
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
                    s[7] = local[7].clone();
                    s[8] = local[8].clone();
                    s[9] = local[9].clone();
                    s[10] = local[10].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"iconAction0",
                        c"(ILandroid/widget/TextView;Landroid/view/View;IIIIIIII)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0, s[9].0, s[10].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
