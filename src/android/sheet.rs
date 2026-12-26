use super::jni::{Kind::*, Mode::*, *};
// Sheet$Builder.rustInit(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_rustInit__Lapp_kabewe_engine_Home_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("确认操作")?;
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"title", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("KABEWE  /  CONFIRM")?;
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"tag", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"message", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("确定")?;
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"positive", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Sheet$Builder.tag(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_tag__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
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
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"tag", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Sheet$Builder.setTitle(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_setTitle__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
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
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"title", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Sheet$Builder.setView(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_setView__Landroid_view_View_2(env: Env, this: usize, a0: usize) -> usize {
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
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"body", c"Landroid/view/View;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Sheet$Builder.setMessage(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_setMessage__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> usize {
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
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"message", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Sheet$Builder.setNegativeButton(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_setNegativeButton__Ljava_lang_String_2Landroid_content_DialogInterface_00024OnClickListener_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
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
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"negative", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"no",
                        c"Landroid/content/DialogInterface$OnClickListener;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Sheet$Builder.setPositiveButton(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_setPositiveButton__Ljava_lang_String_2Landroid_content_DialogInterface_00024OnClickListener_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> usize {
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
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Sheet$Builder", c"positive", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"yes",
                        c"Landroid/content/DialogInterface$OnClickListener;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Sheet$Builder.create()Lapp/kabewe/engine/Sheet;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_create__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[3] = bits(0);
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Sheet$Builder;Lapp/kabewe/engine/Sheet$SheetLayout;)V",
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
// Sheet$Builder.show()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024Builder_show__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"create",
                        c"()Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"show", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Sheet$SheetLayout.rustInit(Lapp/kabewe/engine/Sheet;Landroid/content/Context;Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024SheetLayout_rustInit__Lapp_kabewe_engine_Sheet_2Landroid_content_Context_2Lapp_kabewe_engine_Home_2(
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
        let mut block = 6usize;
        loop {
            match block {
                6 => {
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Sheet$SheetLayout",
                        c"a",
                        c"Lapp/kabewe/engine/Home;",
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
// Sheet$SheetLayout.onMeasure(II)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_00024SheetLayout_onMeasure__II(env: Env, this: usize, a0: i32, a1: i32) -> () {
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
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Sheet$SheetLayout", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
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
                        c"getDisplayMetrics",
                        c"()Landroid/util/DisplayMetrics;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[0] = env.field(false, c"android/util/DisplayMetrics", c"heightPixels", c"I", Int, s[0].p(), None)?;
                    s[0] = float(s[0].i() as f32);
                    s[1] = bits(1062501089);
                    s[0] = float(s[0].f() * s[1].f());
                    s[0] = int(s[0].f() as i32);
                    local[3] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.call(Static, c"android/view/View$MeasureSpec", c"getMode", c"(I)I", Int, 0, &[s[0].0])?;
                    if s[0].i() == 0 {
                        block = 19;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[2].clone();
                    s[1] = env.call(Static, c"android/view/View$MeasureSpec", c"getSize", c"(I)I", Int, 0, &[s[1].0])?;
                    s[0] = env.call(Static, c"java/lang/Math", c"min", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                    local[3] = s[0].clone();
                    block = 19;
                }
                19 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[3].clone();
                    s[3] = bits(18446744071562067968);
                    s[2] = env.call(Static, c"android/view/View$MeasureSpec", c"makeMeasureSpec", c"(II)I", Int, 0, &[s[2].0, s[3].0])?;
                    env.call(Special, c"android/widget/LinearLayout", c"onMeasure", c"(II)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Sheet.rustInit(Lapp/kabewe/engine/Sheet$Builder;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_rustInit__Lapp_kabewe_engine_Sheet_00024Builder_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 15] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 14usize;
        loop {
            match block {
                14 => {
                    s[0] = local[1].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[2].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Sheet", c"requestWindowFeature", c"(I)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Sheet", c"getWindow", c"()Landroid/view/Window;", Object, s[0].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = env.alloc(c"android/graphics/drawable/ColorDrawable")?;
                    s[2] = s[1].clone();
                    s[3] = int(0);
                    env.call(Special, c"android/graphics/drawable/ColorDrawable", c"<init>", c"(I)V", Void, s[2].p(), &[s[3].0])?;
                    env.call(
                        Virtual,
                        c"android/view/Window",
                        c"setBackgroundDrawable",
                        c"(Landroid/graphics/drawable/Drawable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[4].clone();
                    s[1] = local[3].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"isDark", c"Z", Bool, s[1].p(), None)?;
                    if s[1].i() == 0 {
                        block = 43;
                        continue;
                    }
                    s[1] = bits(1059313418);
                    block = 45;
                    continue;
                }
                43 => {
                    s[1] = bits(1052938076);
                    block = 45;
                }
                45 => {
                    env.call(Virtual, c"android/view/Window", c"setDimAmount", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = int(16);
                    env.call(Virtual, c"android/view/Window", c"setSoftInputMode", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"setCanceledOnTouchOutside", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$SheetLayout")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[3] = local[2].clone();
                    s[4] = local[2].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Sheet$SheetLayout",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Sheet;Landroid/content/Context;Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Sheet$SheetLayout", c"setOrientation", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[5].clone();
                    s[1] = local[2].clone();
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
                        c"app/kabewe/engine/Sheet$SheetLayout",
                        c"setBackground",
                        c"(Landroid/graphics/drawable/Drawable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[5].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Sheet$SheetLayout", c"setClipToOutline", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    s[1] = local[2].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[1].p(), None)?;
                    if s[1].i() == 0 {
                        block = 77;
                        continue;
                    }
                    s[1] = int(22);
                    block = 79;
                    continue;
                }
                77 => {
                    s[1] = int(16);
                    block = 79;
                }
                79 => {
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[6] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = int(0);
                    s[2] = local[6].clone();
                    s[3] = int(0);
                    s[4] = local[6].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$SheetLayout",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[2].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"column",
                        c"(Landroid/content/Context;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[7] = s[0].clone();
                    s[0] = local[7].clone();
                    s[1] = local[6].clone();
                    s[2] = int(0);
                    s[3] = local[6].clone();
                    s[4] = local[2].clone();
                    s[5] = int(14);
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[4].p(), &[s[5].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"tag", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    s[2] = int(11);
                    s[3] = local[3].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[3].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"mono",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    local[8] = s[0].clone();
                    s[0] = local[8].clone();
                    s[1] = int(16);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[8].clone();
                    s[1] = bits(1034147594);
                    env.call(Virtual, c"android/widget/TextView", c"setLetterSpacing", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[8].clone();
                    s[1] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"brandStar", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    s[2] = local[3].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Theme", c"accentStart", c"I", Int, s[2].p(), None)?;
                    s[3] = int(19);
                    s[4] = int(0);
                    env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"icon",
                        c"(Landroid/widget/TextView;Lapp/kabewe/engine/Icons$Glyph;IIZ)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[7].clone();
                    s[1] = local[8].clone();
                    env.call(Virtual, c"android/widget/LinearLayout", c"addView", c"(Landroid/view/View;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[7].clone();
                    s[1] = local[2].clone();
                    s[2] = local[1].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"title", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    s[3] = bits(1101004800);
                    s[4] = local[3].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[4].p(), None)?;
                    s[5] = int(1);
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"text",
                        c"(Landroid/content/Context;Ljava/lang/String;FIZ)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[2] = local[2].clone();
                    s[3] = int(7);
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"gap",
                        c"(Landroid/content/Context;I)Landroid/widget/LinearLayout$LayoutParams;",
                        Object,
                        0,
                        &[s[2].0, s[3].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"addView",
                        c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[5].clone();
                    s[1] = local[7].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$SheetLayout",
                        c"addView",
                        c"(Landroid/view/View;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[4].clone();
                    s[1] = local[1].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"title", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"android/view/Window", c"setTitle", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"body", c"Landroid/view/View;", Object, s[0].p(), None)?;
                    local[9] = s[0].clone();
                    s[0] = local[9].clone();
                    local[10] = s[0].clone();
                    s[0] = local[9].clone();
                    if s[0].p() != 0 {
                        block = 176;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"message", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    s[2] = bits(1097859072);
                    s[3] = local[3].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[3].p(), None)?;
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
                    local[11] = s[0].clone();
                    s[0] = local[11].clone();
                    s[1] = local[2].clone();
                    s[2] = int(3);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = bits(1066192077);
                    env.call(Virtual, c"android/widget/TextView", c"setLineSpacing", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[11].clone();
                    s[1] = local[6].clone();
                    s[2] = int(0);
                    s[3] = local[6].clone();
                    s[4] = local[2].clone();
                    s[5] = int(4);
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
                    s[0] = local[11].clone();
                    local[10] = s[0].clone();
                    block = 176;
                }
                176 => {
                    s[0] = local[10].clone();
                    s[0] = int(env.instance(s[0].p(), c"android/widget/AbsListView")? as i32);
                    local[11] = s[0].clone();
                    s[0] = local[10].clone();
                    local[12] = s[0].clone();
                    s[0] = local[11].clone();
                    if s[0].i() != 0 {
                        block = 206;
                        continue;
                    }
                    s[0] = local[10].clone();
                    s[0] = int(env.instance(s[0].p(), c"android/widget/ScrollView")? as i32);
                    local[13] = s[0].clone();
                    s[0] = local[10].clone();
                    local[12] = s[0].clone();
                    s[0] = local[13].clone();
                    if s[0].i() != 0 {
                        block = 206;
                        continue;
                    }
                    s[0] = env.alloc(c"android/widget/ScrollView")?;
                    s[1] = s[0].clone();
                    s[2] = local[2].clone();
                    env.call(Special, c"android/widget/ScrollView", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[14] = s[0].clone();
                    s[0] = local[14].clone();
                    s[1] = local[10].clone();
                    s[2] = env.alloc(c"android/widget/FrameLayout$LayoutParams")?;
                    s[3] = s[2].clone();
                    s[4] = int(-1);
                    s[5] = int(-2);
                    env.call(Special, c"android/widget/FrameLayout$LayoutParams", c"<init>", c"(II)V", Void, s[3].p(), &[s[4].0, s[5].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/ScrollView",
                        c"addView",
                        c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[14].clone();
                    local[12] = s[0].clone();
                    block = 206;
                }
                206 => {
                    s[0] = local[5].clone();
                    s[1] = local[12].clone();
                    s[2] = env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
                    s[3] = s[2].clone();
                    s[4] = int(-1);
                    s[5] = int(-2);
                    s[6] = float(1.0);
                    env.call(
                        Special,
                        c"android/widget/LinearLayout$LayoutParams",
                        c"<init>",
                        c"(IIF)V",
                        Void,
                        s[3].p(),
                        &[s[4].0, s[5].0, s[6].0],
                    )?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$SheetLayout",
                        c"addView",
                        c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[2].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"row",
                        c"(Landroid/content/Context;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[13] = s[0].clone();
                    s[0] = local[13].clone();
                    s[1] = local[6].clone();
                    s[2] = local[2].clone();
                    s[3] = int(16);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[6].clone();
                    s[4] = int(0);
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
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"negative", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    if s[0].p() == 0 {
                        block = 257;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = local[1].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"negative", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"tonalButton",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Sheet", c"cancel", c"Landroid/widget/TextView;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"cancel", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Sheet",
                        c"bind0",
                        c"(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Sheet$Builder;)Landroid/view/View$OnClickListener;",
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
                    s[0] = local[13].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Sheet", c"cancel", c"Landroid/widget/TextView;", Object, s[1].p(), None)?;
                    s[2] = env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
                    s[3] = s[2].clone();
                    s[4] = int(-2);
                    s[5] = int(-2);
                    env.call(Special, c"android/widget/LinearLayout$LayoutParams", c"<init>", c"(II)V", Void, s[3].p(), &[s[4].0, s[5].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"addView",
                        c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"cancel", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = int(84);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    env.call(Virtual, c"android/widget/TextView", c"setMinWidth", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 257;
                }
                257 => {
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = local[1].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Sheet$Builder", c"positive", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"primaryButton",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Sheet", c"primary", c"Landroid/widget/TextView;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"primary", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Sheet",
                        c"bind1",
                        c"(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Sheet$Builder;)Landroid/view/View$OnClickListener;",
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
                    s[0] = local[13].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Sheet", c"primary", c"Landroid/widget/TextView;", Object, s[1].p(), None)?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"addAction",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    s[0] = local[5].clone();
                    s[1] = local[13].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$SheetLayout",
                        c"addView",
                        c"(Landroid/view/View;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[5].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"setContentView", c"(Landroid/view/View;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Sheet.newAction0(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_newAction0__Lapp_kabewe_engine_Sheet_00024Builder_2Landroid_view_View_2(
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
                    s[1] = int(-2);
                    s[2] = local[1].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"no",
                        c"Landroid/content/DialogInterface$OnClickListener;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet",
                        c"finishAction",
                        c"(ILandroid/content/DialogInterface$OnClickListener;)V",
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
// Sheet.newAction1(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_newAction1__Lapp_kabewe_engine_Sheet_00024Builder_2Landroid_view_View_2(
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
                    s[1] = int(-1);
                    s[2] = local[1].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"yes",
                        c"Landroid/content/DialogInterface$OnClickListener;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet",
                        c"finishAction",
                        c"(ILandroid/content/DialogInterface$OnClickListener;)V",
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
// Sheet.finishAction(ILandroid/content/DialogInterface$OnClickListener;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_finishAction__ILandroid_content_DialogInterface_00024OnClickListener_2(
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
                    s[0] = local[2].clone();
                    if s[0].p() == 0 {
                        block = 11;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 11;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    env.call(
                        Virtual,
                        c"android/content/DialogInterface$OnClickListener",
                        c"onClick",
                        c"(Landroid/content/DialogInterface;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    block = 11;
                }
                11 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Sheet.primary()Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_primary__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"primary", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Sheet.committing()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_committing__(env: Env, this: usize) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"setCancelable", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"setCanceledOnTouchOutside", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"cancel", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    if s[0].p() == 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"cancel", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = int(8);
                    env.call(Virtual, c"android/widget/TextView", c"setVisibility", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 14;
                }
                14 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"primary", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.call(Virtual, c"android/widget/TextView", c"setEnabled", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"primary", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = env.text16("正在重新核对副本…")?;
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"primary", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = bits(1059984507);
                    env.call(Virtual, c"android/widget/TextView", c"setAlpha", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Sheet.show()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_show__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 9;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"isFinishing", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 11;
                        continue;
                    }
                    block = 9;
                }
                9 => {
                    return Ok(bits(0));
                }
                11 => {
                    s[0] = local[0].clone();
                    env.call(Special, c"android/app/Dialog", c"show", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"sheets", c"Ljava/util/HashSet;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[0] = env.call(Virtual, c"java/util/HashSet", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Sheet", c"getWindow", c"()Landroid/view/Window;", Object, s[0].p(), &[])?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[2] = int(520);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"getResources",
                        c"()Landroid/content/res/Resources;",
                        Object,
                        s[2].p(),
                        &[],
                    )?;
                    s[2] = env.call(
                        Virtual,
                        c"android/content/res/Resources",
                        c"getDisplayMetrics",
                        c"()Landroid/util/DisplayMetrics;",
                        Object,
                        s[2].p(),
                        &[],
                    )?;
                    s[2] = env.field(false, c"android/util/DisplayMetrics", c"widthPixels", c"I", Int, s[2].p(), None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[3].p(), None)?;
                    s[4] = int(32);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[2] = bits(s[2].i().wrapping_sub(s[3].i()) as u64);
                    s[1] = env.call(Static, c"java/lang/Math", c"min", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    s[2] = int(-2);
                    env.call(Virtual, c"android/view/Window", c"setLayout", c"(II)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Sheet.onStop()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_onStop__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Sheet", c"activity", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"sheets", c"Ljava/util/HashSet;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[0] = env.call(Virtual, c"java/util/HashSet", c"remove", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    env.call(Special, c"android/app/Dialog", c"onStop", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Sheet.lambda$new$1(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_lambda_00024new_000241__Lapp_kabewe_engine_Sheet_00024Builder_2Landroid_view_View_2(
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
                        c"app/kabewe/engine/Sheet",
                        c"newAction1",
                        c"(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V",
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
// Sheet.lambda$new$0(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Sheet_lambda_00024new_000240__Lapp_kabewe_engine_Sheet_00024Builder_2Landroid_view_View_2(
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
                        c"app/kabewe/engine/Sheet",
                        c"newAction0",
                        c"(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V",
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
