use super::jni::{Kind::*, Mode::*, *};
// DisplayFit$1$1.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000241_000241_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$1;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$1", c"val$tab", c"[I", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$1$1", c"val$k", c"I", Int, s[1].p(), None)?;
                    if s[0].i() != s[1].i() {
                        block = 10;
                        continue;
                    }
                    return Ok(bits(0));
                }
                10 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$1;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$1", c"val$tab", c"[I", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/DisplayFit$1$1", c"val$k", c"I", Int, s[2].p(), None)?;
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$1;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$1$1", c"val$k", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    if s[1].i() != s[2].i() {
                        block = 27;
                        continue;
                    }
                    s[1] = int(1);
                    block = 29;
                    continue;
                }
                27 => {
                    s[1] = int(0);
                    block = 29;
                }
                29 => {
                    env.field(false, c"app/kabewe/engine/DisplayFit$Preview", c"landscape", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$1;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$1;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1",
                        c"val$fits",
                        c"[Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/DisplayFit$1$1", c"val$k", c"I", Int, s[2].p(), None)?;
                    s[1] = env.at(Object, s[1].p(), s[2].i(), None)?;
                    env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$Preview",
                        c"fit",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$1;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$1;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$1", c"val$render", c"[Ljava/lang/Runnable;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    env.call(Virtual, c"java/lang/Runnable", c"run", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$1;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$1", c"val$render", c"[Ljava/lang/Runnable;", Object, s[0].p(), None)?;
                    s[1] = int(1);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    env.call(Virtual, c"java/lang/Runnable", c"run", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$1.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000241_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1",
                        c"val$tabRow",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"android/widget/LinearLayout", c"removeAllViews", c"()V", Void, s[0].p(), &[])?;
                    s[0] = int(0);
                    local[1] = s[0].clone();
                    block = 6;
                }
                6 => {
                    s[0] = local[1].clone();
                    s[1] = int(2);
                    if s[0].i() >= s[1].i() {
                        block = 43;
                        continue;
                    }
                    s[0] = local[1].clone();
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$1", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$1",
                        c"val$tabRow",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = local[2].clone();
                    if s[2].i() != 0 {
                        block = 20;
                        continue;
                    }
                    s[2] = env.text16("竖屏")?;
                    block = 22;
                    continue;
                }
                20 => {
                    s[2] = env.text16("横屏")?;
                    block = 22;
                }
                22 => {
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/DisplayFit$1", c"val$tab", c"[I", Object, s[3].p(), None)?;
                    s[4] = int(0);
                    s[3] = env.at(Int, s[3].p(), s[4].i(), None)?;
                    s[4] = local[2].clone();
                    if s[3].i() != s[4].i() {
                        block = 31;
                        continue;
                    }
                    s[3] = int(1);
                    block = 33;
                    continue;
                }
                31 => {
                    s[3] = int(0);
                    block = 33;
                }
                33 => {
                    s[4] = env.alloc(c"app/kabewe/engine/DisplayFit$1$1")?;
                    s[5] = s[4].clone();
                    s[6] = local[0].clone();
                    s[7] = local[2].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$1$1",
                        c"<init>",
                        c"(Lapp/kabewe/engine/DisplayFit$1;I)V",
                        Void,
                        s[5].p(),
                        &[s[6].0, s[7].0],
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
                    local[1] = int(local[1].i().wrapping_add(1));
                    block = 6;
                    continue;
                }
                43 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$10.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_0002410_run__(env: Env, this: usize) -> () {
    let result=env.finish((||->R{
let mut local:[V;1]=core::array::from_fn(|_|bits(0));let mut s:[V;7]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$p",c"Landroid/content/SharedPreferences;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$entry",c"Lapp/kabewe/engine/FitPresets$Entry;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/FitPresets$Entry",c"name",c"Ljava/lang/String;",Object,s[1].p(),None)?;
s[0]=env.call(Static,c"app/kabewe/engine/FitPresets",c"remove",c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Z",Bool,0,&[s[0].0,s[1].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$manager",c"[Lapp/kabewe/engine/Sheet;",Object,s[0].p(),None)?;
s[1]=int(0);
s[0]=env.at(Object,s[0].p(),s[1].i(),None)?;
if s[0].p()==0{block=18;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$manager",c"[Lapp/kabewe/engine/Sheet;",Object,s[0].p(),None)?;
s[1]=int(0);
s[0]=env.at(Object,s[0].p(),s[1].i(),None)?;
env.call(Virtual,c"app/kabewe/engine/Sheet",c"dismiss",c"()V",Void,s[0].p(),&[])?;
block=18;
},
18=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$picker",c"[Lapp/kabewe/engine/Sheet;",Object,s[0].p(),None)?;
s[1]=int(0);
s[0]=env.at(Object,s[0].p(),s[1].i(),None)?;
if s[0].p()==0{block=29;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$picker",c"[Lapp/kabewe/engine/Sheet;",Object,s[0].p(),None)?;
s[1]=int(0);
s[0]=env.at(Object,s[0].p(),s[1].i(),None)?;
env.call(Virtual,c"app/kabewe/engine/Sheet",c"dismiss",c"()V",Void,s[0].p(),&[])?;
block=29;
},
29=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$home",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$p",c"Landroid/content/SharedPreferences;",Object,s[1].p(),None)?;
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$fits",c"[Lapp/kabewe/engine/DisplayFit;",Object,s[2].p(),None)?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$tab",c"[I",Object,s[3].p(),None)?;
s[4]=local[0].clone();
s[4]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$dirty",c"[Z",Object,s[4].p(),None)?;
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$preview",c"Lapp/kabewe/engine/DisplayFit$Preview;",Object,s[5].p(),None)?;
s[6]=local[0].clone();
s[6]=env.field(false,c"app/kabewe/engine/DisplayFit$10",c"val$refreshEditor",c"Ljava/lang/Runnable;",Object,s[6].p(),None)?;
env.call(Static,c"app/kabewe/engine/DisplayFit",c"showPresetPicker",c"(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0,s[6].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit$11.onClick(Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_0002411_onClick__Landroid_view_View_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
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
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$editText",
                        c"Landroid/widget/EditText;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.call(Virtual, c"android/widget/EditText", c"getText", c"()Landroid/text/Editable;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"android/text/Editable", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[2].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/FitPresets",
                        c"validationError",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    if s[0].p() == 0 {
                        block = 26;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$editText",
                        c"Landroid/widget/EditText;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = bits(0);
                    env.call(Virtual, c"android/widget/EditText", c"setError", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$errorView",
                        c"Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[3].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$errorView",
                        c"Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(0);
                    env.call(Virtual, c"android/widget/TextView", c"setVisibility", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                26 => {
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[4].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$fit",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    s[2] = env.call(Virtual, c"app/kabewe/engine/DisplayFit", c"encode", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/FitPresets",
                        c"save",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;Ljava/lang/String;)Z",
                        Bool,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    if s[0].i() != 0 {
                        block = 51;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$editText",
                        c"Landroid/widget/EditText;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = bits(0);
                    env.call(Virtual, c"android/widget/EditText", c"setError", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$errorView",
                        c"Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = env.text16("保存失败")?;
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$errorView",
                        c"Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(0);
                    env.call(Virtual, c"android/widget/TextView", c"setVisibility", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                51 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$11",
                        c"val$sheet",
                        c"Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$11", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("已保存预设 · ")?;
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
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$2$1.set(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000242_000241_set__I(env: Env, this: usize, a0: i32) -> () {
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
                        c"app/kabewe/engine/DisplayFit$2$1",
                        c"val$f",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"mode", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$dirty", c"[Z", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$2$1", c"val$idx", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    env.at(Bool, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$2$2.set(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000242_000242_set__I(env: Env, this: usize, a0: i32) -> () {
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
                        c"app/kabewe/engine/DisplayFit$2$2",
                        c"val$f",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"background", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$2",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$dirty", c"[Z", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$2$2", c"val$idx", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    env.at(Bool, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$2",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$2$3.set(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000242_000243_set__I(env: Env, this: usize, a0: i32) -> () {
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
                        c"app/kabewe/engine/DisplayFit$2$3",
                        c"val$f",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"zoom", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$3",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$dirty", c"[Z", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$2$3", c"val$idx", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    env.at(Bool, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$3",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$2$4.set(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000242_000244_set__I(env: Env, this: usize, a0: i32) -> () {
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
                        c"app/kabewe/engine/DisplayFit$2$4",
                        c"val$f",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"x", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$4",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$dirty", c"[Z", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$2$4", c"val$idx", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    env.at(Bool, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$4",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$2$5.set(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000242_000245_set__I(env: Env, this: usize, a0: i32) -> () {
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
                        c"app/kabewe/engine/DisplayFit$2$5",
                        c"val$f",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"y", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$5",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$dirty", c"[Z", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$2$5", c"val$idx", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    env.at(Bool, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2$5",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$2;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$2.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000242_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 11] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$editor",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"android/widget/LinearLayout", c"removeAllViews", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$tab", c"[I", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$fits",
                        c"[Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$editor",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.text16("适配方式")?;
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
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$editor",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.field(true, c"app/kabewe/engine/DisplayFit", c"modes", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[2].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/DisplayFit", c"mode", c"I", Int, s[3].p(), None)?;
                    s[4] = env.alloc(c"app/kabewe/engine/DisplayFit$2$1")?;
                    s[5] = s[4].clone();
                    s[6] = local[0].clone();
                    s[7] = local[2].clone();
                    s[8] = local[1].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$2$1",
                        c"<init>",
                        c"(Lapp/kabewe/engine/DisplayFit$2;Lapp/kabewe/engine/DisplayFit;I)V",
                        Void,
                        s[5].p(),
                        &[s[6].0, s[7].0, s[8].0],
                    )?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"options",
                        c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;[Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$editor",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.text16("背景样式")?;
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
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$editor",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.field(true, c"app/kabewe/engine/DisplayFit", c"colors", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[2].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/DisplayFit", c"background", c"I", Int, s[3].p(), None)?;
                    s[4] = env.alloc(c"app/kabewe/engine/DisplayFit$2$2")?;
                    s[5] = s[4].clone();
                    s[6] = local[0].clone();
                    s[7] = local[2].clone();
                    s[8] = local[1].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$2$2",
                        c"<init>",
                        c"(Lapp/kabewe/engine/DisplayFit$2;Lapp/kabewe/engine/DisplayFit;I)V",
                        Void,
                        s[5].p(),
                        &[s[6].0, s[7].0, s[8].0],
                    )?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"options",
                        c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;[Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$editor",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.text16("缩放")?;
                    s[3] = int(50);
                    s[4] = int(250);
                    s[5] = local[2].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/DisplayFit", c"zoom", c"I", Int, s[5].p(), None)?;
                    s[6] = env.alloc(c"app/kabewe/engine/DisplayFit$2$3")?;
                    s[7] = s[6].clone();
                    s[8] = local[0].clone();
                    s[9] = local[2].clone();
                    s[10] = local[1].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$2$3",
                        c"<init>",
                        c"(Lapp/kabewe/engine/DisplayFit$2;Lapp/kabewe/engine/DisplayFit;I)V",
                        Void,
                        s[7].p(),
                        &[s[8].0, s[9].0, s[10].0],
                    )?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"slider",
                        c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Ljava/lang/String;IIILapp/kabewe/engine/DisplayFit$Change;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$editor",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.text16("左右")?;
                    s[3] = int(-100);
                    s[4] = int(100);
                    s[5] = local[2].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/DisplayFit", c"x", c"I", Int, s[5].p(), None)?;
                    s[6] = env.alloc(c"app/kabewe/engine/DisplayFit$2$4")?;
                    s[7] = s[6].clone();
                    s[8] = local[0].clone();
                    s[9] = local[2].clone();
                    s[10] = local[1].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$2$4",
                        c"<init>",
                        c"(Lapp/kabewe/engine/DisplayFit$2;Lapp/kabewe/engine/DisplayFit;I)V",
                        Void,
                        s[7].p(),
                        &[s[8].0, s[9].0, s[10].0],
                    )?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"slider",
                        c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Ljava/lang/String;IIILapp/kabewe/engine/DisplayFit$Change;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$2", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$2",
                        c"val$editor",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.text16("上下")?;
                    s[3] = int(-100);
                    s[4] = int(100);
                    s[5] = local[2].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/DisplayFit", c"y", c"I", Int, s[5].p(), None)?;
                    s[6] = env.alloc(c"app/kabewe/engine/DisplayFit$2$5")?;
                    s[7] = s[6].clone();
                    s[8] = local[0].clone();
                    s[9] = local[2].clone();
                    s[10] = local[1].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$2$5",
                        c"<init>",
                        c"(Lapp/kabewe/engine/DisplayFit$2;Lapp/kabewe/engine/DisplayFit;I)V",
                        Void,
                        s[7].p(),
                        &[s[8].0, s[9].0, s[10].0],
                    )?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"slider",
                        c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Ljava/lang/String;IIILapp/kabewe/engine/DisplayFit$Change;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$3.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000243_run__(env: Env, this: usize) -> () {
    let result=env.finish((||->R{
let mut local:[V;1]=core::array::from_fn(|_|bits(0));let mut s:[V;8]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/DisplayFit$3",c"val$home",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/DisplayFit$3",c"val$p",c"Landroid/content/SharedPreferences;",Object,s[1].p(),None)?;
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/DisplayFit$3",c"val$fits",c"[Lapp/kabewe/engine/DisplayFit;",Object,s[2].p(),None)?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/DisplayFit$3",c"val$tab",c"[I",Object,s[3].p(),None)?;
s[4]=local[0].clone();
s[4]=env.field(false,c"app/kabewe/engine/DisplayFit$3",c"val$dirty",c"[Z",Object,s[4].p(),None)?;
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/DisplayFit$3",c"val$preview",c"Lapp/kabewe/engine/DisplayFit$Preview;",Object,s[5].p(),None)?;
s[6]=local[0].clone();
s[6]=env.field(false,c"app/kabewe/engine/DisplayFit$3",c"val$render",c"[Ljava/lang/Runnable;",Object,s[6].p(),None)?;
s[7]=int(1);
s[6]=env.at(Object,s[6].p(),s[7].i(),None)?;
env.call(Static,c"app/kabewe/engine/DisplayFit",c"showPresetPicker",c"(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0,s[6].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit$4.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000244_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$4", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$4",
                        c"val$p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$4",
                        c"val$fits",
                        c"[Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/DisplayFit$4", c"val$tab", c"[I", Object, s[3].p(), None)?;
                    s[4] = int(0);
                    s[3] = env.at(Int, s[3].p(), s[4].i(), None)?;
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"savePreset",
                        c"(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;Lapp/kabewe/engine/DisplayFit;)V",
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
// DisplayFit$5.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000245_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$5", c"val$tab", c"[I", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$5",
                        c"val$p",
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
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$5", c"val$slot", c"I", Int, s[1].p(), None)?;
                    s[2] = local[1].clone();
                    s[3] = int(1);
                    if s[2].i() != s[3].i() {
                        block = 18;
                        continue;
                    }
                    s[2] = int(1);
                    block = 20;
                    continue;
                }
                18 => {
                    s[2] = int(0);
                    block = 20;
                }
                20 => {
                    s[1] =
                        env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(IZ)Ljava/lang/String;", Object, 0, &[s[1].0, s[2].0])?;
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
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$5",
                        c"val$p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$5", c"val$slot", c"I", Int, s[1].p(), None)?;
                    s[1] = env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[1].0])?;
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
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    if s[0].p() == 0 {
                        block = 75;
                        continue;
                    }
                    s[0] = int(1);
                    s[1] = local[1].clone();
                    s[0] = bits(s[0].i().wrapping_sub(s[1].i()) as u64);
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$5",
                        c"val$p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$5", c"val$slot", c"I", Int, s[1].p(), None)?;
                    s[2] = local[4].clone();
                    s[3] = int(1);
                    if s[2].i() != s[3].i() {
                        block = 47;
                        continue;
                    }
                    s[2] = int(1);
                    block = 49;
                    continue;
                }
                47 => {
                    s[2] = int(0);
                    block = 49;
                }
                49 => {
                    s[1] =
                        env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(IZ)Ljava/lang/String;", Object, 0, &[s[1].0, s[2].0])?;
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
                        block = 68;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$5", c"val$slot", c"I", Int, s[1].p(), None)?;
                    s[2] = local[4].clone();
                    s[3] = int(1);
                    if s[2].i() != s[3].i() {
                        block = 61;
                        continue;
                    }
                    s[2] = int(1);
                    block = 63;
                    continue;
                }
                61 => {
                    s[2] = int(0);
                    block = 63;
                }
                63 => {
                    s[1] =
                        env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(IZ)Ljava/lang/String;", Object, 0, &[s[1].0, s[2].0])?;
                    s[2] = local[3].clone();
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
                    block = 68;
                }
                68 => {
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$5", c"val$slot", c"I", Int, s[1].p(), None)?;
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
                    s[0] = bits(0);
                    block = 75;
                }
                75 => {
                    s[0] = local[2].clone();
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$5", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$5",
                        c"val$sheetRef",
                        c"[Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(0);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    if s[0].p() == 0 {
                        block = 92;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$5",
                        c"val$sheetRef",
                        c"[Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(0);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    block = 92;
                }
                92 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$5", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$6$1.onClick(Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000246_000241_onClick__Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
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
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6",
                        c"val$p",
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
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$6", c"val$tab", c"[I", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    s[1] = int(1);
                    if s[0].i() != s[1].i() {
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
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6",
                        c"val$fits",
                        c"[Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$6", c"val$tab", c"[I", Object, s[1].p(), None)?;
                    s[2] = int(0);
                    s[1] = env.at(Int, s[1].p(), s[2].i(), None)?;
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/DisplayFit", c"encode", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6",
                        c"val$target",
                        c"Lapp/kabewe/engine/DisplayFit$Target;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$Target", c"bits", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[6] = s[0].clone();
                    block = 37;
                }
                37 => {
                    s[0] = local[6].clone();
                    if s[0].i() < 0 {
                        block = 57;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[6].clone();
                    s[2] = local[4].clone();
                    s[1] =
                        env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(IZ)Ljava/lang/String;", Object, 0, &[s[1].0, s[2].0])?;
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
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6",
                        c"val$target",
                        c"Lapp/kabewe/engine/DisplayFit$Target;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$Target", c"bits", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[6] = s[0].clone();
                    block = 37;
                    continue;
                }
                57 => {
                    s[0] = local[3].clone();
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$6", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6",
                        c"val$sheetRef",
                        c"[Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(0);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    if s[0].p() == 0 {
                        block = 77;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6",
                        c"val$sheetRef",
                        c"[Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(0);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    block = 77;
                }
                77 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"this$0",
                        c"Lapp/kabewe/engine/DisplayFit$6;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$6", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$6.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000246_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$6", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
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
                    s[2] = env.text16("应用到")?;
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
                        c"app/kabewe/engine/DisplayFit$6",
                        c"val$target",
                        c"Lapp/kabewe/engine/DisplayFit$Target;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    s[2] = env.field(false, c"app/kabewe/engine/DisplayFit$Target", c"label", c"Ljava/lang/String;", Object, s[2].p(), None)?;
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
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.text16("将把当前「")?;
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
                    s[2] = env.field(false, c"app/kabewe/engine/DisplayFit$6", c"val$tab", c"[I", Object, s[2].p(), None)?;
                    s[3] = int(0);
                    s[2] = env.at(Int, s[2].p(), s[3].i(), None)?;
                    s[3] = int(1);
                    if s[2].i() != s[3].i() {
                        block = 30;
                        continue;
                    }
                    s[2] = env.text16("横屏")?;
                    block = 32;
                    continue;
                }
                30 => {
                    s[2] = env.text16("竖屏")?;
                    block = 32;
                }
                32 => {
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16("」的适配参数覆盖到 ")?;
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
                        c"app/kabewe/engine/DisplayFit$6",
                        c"val$target",
                        c"Lapp/kabewe/engine/DisplayFit$Target;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    s[2] = env.field(false, c"app/kabewe/engine/DisplayFit$Target", c"bits", c"Ljava/util/BitSet;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[2].p(), &[])?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张壁纸。已有设置会被覆盖。")?;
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
                    s[1] = env.text16("应用")?;
                    s[2] = env.alloc(c"app/kabewe/engine/DisplayFit$6$1")?;
                    s[3] = s[2].clone();
                    s[4] = local[0].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$6$1",
                        c"<init>",
                        c"(Lapp/kabewe/engine/DisplayFit$6;)V",
                        Void,
                        s[3].p(),
                        &[s[4].0],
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
// DisplayFit$7.onClick(Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000247_onClick__Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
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
                        c"app/kabewe/engine/DisplayFit$7",
                        c"val$p",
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
                    local[3] = s[0].clone();
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    s[0] = int(0);
                    local[5] = s[0].clone();
                    block = 9;
                }
                9 => {
                    s[0] = local[5].clone();
                    s[1] = int(2);
                    if s[0].i() >= s[1].i() {
                        block = 42;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$7", c"val$dirty", c"[Z", Object, s[0].p(), None)?;
                    s[1] = local[5].clone();
                    s[0] = env.at(Bool, s[0].p(), s[1].i(), None)?;
                    if s[0].i() == 0 {
                        block = 39;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$7", c"val$slot", c"I", Int, s[1].p(), None)?;
                    s[2] = local[5].clone();
                    s[3] = int(1);
                    if s[2].i() != s[3].i() {
                        block = 26;
                        continue;
                    }
                    s[2] = int(1);
                    block = 28;
                    continue;
                }
                26 => {
                    s[2] = int(0);
                    block = 28;
                }
                28 => {
                    s[1] =
                        env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(IZ)Ljava/lang/String;", Object, 0, &[s[1].0, s[2].0])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$7",
                        c"val$fits",
                        c"[Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    s[3] = local[5].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[2] = env.call(Virtual, c"app/kabewe/engine/DisplayFit", c"encode", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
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
                    local[4] = s[0].clone();
                    block = 39;
                }
                39 => {
                    local[5] = int(local[5].i().wrapping_add(1));
                    block = 9;
                    continue;
                }
                42 => {
                    s[0] = local[4].clone();
                    if s[0].i() == 0 {
                        block = 47;
                        continue;
                    }
                    s[0] = local[3].clone();
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    block = 47;
                }
                47 => {
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$7", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/DisplayFit$7", c"val$home", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$8.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000248_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$8",
                        c"val$fits",
                        c"[Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$8", c"val$tab", c"[I", Object, s[1].p(), None)?;
                    s[2] = int(0);
                    s[1] = env.at(Int, s[1].p(), s[2].i(), None)?;
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$8",
                        c"val$entry",
                        c"Lapp/kabewe/engine/FitPresets$Entry;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[1] = env.field(false, c"app/kabewe/engine/FitPresets$Entry", c"value", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit", c"applyEncoded", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$8", c"val$dirty", c"[Z", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$8", c"val$tab", c"[I", Object, s[1].p(), None)?;
                    s[2] = int(0);
                    s[1] = env.at(Int, s[1].p(), s[2].i(), None)?;
                    s[2] = int(1);
                    env.at(Bool, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$8",
                        c"val$preview",
                        c"Lapp/kabewe/engine/DisplayFit$Preview;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$8",
                        c"val$refreshEditor",
                        c"Ljava/lang/Runnable;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"java/lang/Runnable", c"run", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$8",
                        c"val$picker",
                        c"[Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(0);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    if s[0].p() == 0 {
                        block = 36;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$8",
                        c"val$picker",
                        c"[Lapp/kabewe/engine/Sheet;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = int(0);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    block = 36;
                }
                36 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$9.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_000249_run__(env: Env, this: usize) -> () {
    let result=env.finish((||->R{
let mut local:[V;1]=core::array::from_fn(|_|bits(0));let mut s:[V;8]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/DisplayFit$9",c"val$home",c"Lapp/kabewe/engine/Home;",Object,s[0].p(),None)?;
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/DisplayFit$9",c"val$p",c"Landroid/content/SharedPreferences;",Object,s[1].p(),None)?;
s[2]=local[0].clone();
s[2]=env.field(false,c"app/kabewe/engine/DisplayFit$9",c"val$fits",c"[Lapp/kabewe/engine/DisplayFit;",Object,s[2].p(),None)?;
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/DisplayFit$9",c"val$tab",c"[I",Object,s[3].p(),None)?;
s[4]=local[0].clone();
s[4]=env.field(false,c"app/kabewe/engine/DisplayFit$9",c"val$dirty",c"[Z",Object,s[4].p(),None)?;
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/DisplayFit$9",c"val$preview",c"Lapp/kabewe/engine/DisplayFit$Preview;",Object,s[5].p(),None)?;
s[6]=local[0].clone();
s[6]=env.field(false,c"app/kabewe/engine/DisplayFit$9",c"val$refreshEditor",c"Ljava/lang/Runnable;",Object,s[6].p(),None)?;
s[7]=local[0].clone();
s[7]=env.field(false,c"app/kabewe/engine/DisplayFit$9",c"val$picker",c"[Lapp/kabewe/engine/Sheet;",Object,s[7].p(),None)?;
env.call(Static,c"app/kabewe/engine/DisplayFit",c"showManagePresets",c"(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;[Lapp/kabewe/engine/Sheet;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0,s[6].0,s[7].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit$Preview.onDraw(Landroid/graphics/Canvas;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_00024Preview_onDraw__Landroid_graphics_Canvas_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/DisplayFit$Preview",
                        c"getDrawable",
                        c"()Landroid/graphics/drawable/Drawable;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = int(env.instance(s[0].p(), c"android/graphics/drawable/BitmapDrawable")? as i32);
                    if s[0].i() == 0 {
                        block = 11;
                        continue;
                    }
                    s[0] = local[2].clone();
                    env.cast(s[0].p(), c"android/graphics/drawable/BitmapDrawable")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/graphics/drawable/BitmapDrawable",
                        c"getBitmap",
                        c"()Landroid/graphics/Bitmap;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    block = 13;
                    continue;
                }
                11 => {
                    s[0] = bits(0);
                    block = 13;
                }
                13 => {
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$Preview",
                        c"fit",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    if s[0].p() == 0 {
                        block = 20;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].p() != 0 {
                        block = 25;
                        continue;
                    }
                    block = 20;
                }
                20 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(Special, c"android/widget/ImageView", c"onDraw", c"(Landroid/graphics/Canvas;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                25 => {
                    s[0] = env.alloc(c"android/util/DisplayMetrics")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"android/util/DisplayMetrics", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/DisplayFit$Preview",
                        c"getContext",
                        c"()Landroid/content/Context;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    env.cast(s[0].p(), c"android/app/Activity")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/app/Activity",
                        c"getWindowManager",
                        c"()Landroid/view/WindowManager;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"android/view/WindowManager",
                        c"getDefaultDisplay",
                        c"()Landroid/view/Display;",
                        Object,
                        s[0].p(),
                        &[],
                    )?;
                    s[1] = local[4].clone();
                    env.call(
                        Virtual,
                        c"android/view/Display",
                        c"getRealMetrics",
                        c"(Landroid/util/DisplayMetrics;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[4].clone();
                    s[0] = env.field(false, c"android/util/DisplayMetrics", c"widthPixels", c"I", Int, s[0].p(), None)?;
                    local[5] = s[0].clone();
                    s[0] = local[4].clone();
                    s[0] = env.field(false, c"android/util/DisplayMetrics", c"heightPixels", c"I", Int, s[0].p(), None)?;
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$Preview", c"landscape", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 49;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[1] = local[6].clone();
                    if s[0].i() < s[1].i() {
                        block = 56;
                        continue;
                    }
                    block = 49;
                }
                49 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit$Preview", c"landscape", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 63;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[1] = local[6].clone();
                    if s[0].i() <= s[1].i() {
                        block = 63;
                        continue;
                    }
                    block = 56;
                }
                56 => {
                    s[0] = local[5].clone();
                    local[7] = s[0].clone();
                    s[0] = local[6].clone();
                    local[5] = s[0].clone();
                    s[0] = local[7].clone();
                    local[6] = s[0].clone();
                    block = 63;
                }
                63 => {
                    s[0] = local[5].clone();
                    if s[0].i() <= 0 {
                        block = 68;
                        continue;
                    }
                    s[0] = local[6].clone();
                    if s[0].i() > 0 {
                        block = 73;
                        continue;
                    }
                    block = 68;
                }
                68 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(Special, c"android/widget/ImageView", c"onDraw", c"(Landroid/graphics/Canvas;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                73 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"getWidth", c"()I", Int, s[0].p(), &[])?;
                    s[0] = float(s[0].i() as f32);
                    s[1] = local[5].clone();
                    s[1] = float(s[1].i() as f32);
                    s[0] = float(s[0].f() / s[1].f());
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"getHeight", c"()I", Int, s[1].p(), &[])?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = local[6].clone();
                    s[2] = float(s[2].i() as f32);
                    s[1] = float(s[1].f() / s[2].f());
                    s[0] = env.call(Static, c"java/lang/Math", c"min", c"(FF)F", Float, 0, &[s[0].0, s[1].0])?;
                    local[7] = s[0].clone();
                    s[0] = local[5].clone();
                    s[0] = float(s[0].i() as f32);
                    s[1] = local[7].clone();
                    s[0] = float(s[0].f() * s[1].f());
                    local[8] = s[0].clone();
                    s[0] = local[6].clone();
                    s[0] = float(s[0].i() as f32);
                    s[1] = local[7].clone();
                    s[0] = float(s[0].f() * s[1].f());
                    local[9] = s[0].clone();
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Canvas", c"save", c"()I", Int, s[0].p(), &[])?;
                    s[0] = bits(0);
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"getWidth", c"()I", Int, s[1].p(), &[])?;
                    s[1] = float(s[1].i() as f32);
                    s[2] = local[8].clone();
                    s[1] = float(s[1].f() - s[2].f());
                    s[2] = float(2.0);
                    s[1] = float(s[1].f() / s[2].f());
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"getHeight", c"()I", Int, s[2].p(), &[])?;
                    s[2] = float(s[2].i() as f32);
                    s[3] = local[9].clone();
                    s[2] = float(s[2].f() - s[3].f());
                    s[3] = float(2.0);
                    s[2] = float(s[2].f() / s[3].f());
                    env.call(Virtual, c"android/graphics/Canvas", c"translate", c"(FF)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[1].clone();
                    s[1] = float(0.0);
                    s[2] = float(0.0);
                    s[3] = local[8].clone();
                    s[4] = local[9].clone();
                    s[0] = env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"clipRect",
                        c"(FFFF)Z",
                        Bool,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$Preview",
                        c"fit",
                        c"Lapp/kabewe/engine/DisplayFit;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[1].clone();
                    s[2] = local[3].clone();
                    s[3] = local[8].clone();
                    s[4] = local[9].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/DisplayFit",
                        c"paint",
                        c"(Landroid/graphics/Canvas;Landroid/graphics/Bitmap;FF)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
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
// DisplayFit$SliderListener.rustInit(Landroid/widget/TextView;Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_00024SliderListener_rustInit__Landroid_widget_TextView_2Ljava_lang_String_2ILapp_kabewe_engine_DisplayFit_00024Change_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
    a3: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        local[4] = bits(a3 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$SliderListener",
                        c"label",
                        c"Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$SliderListener",
                        c"name",
                        c"Ljava/lang/String;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit$SliderListener", c"min", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[4].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$SliderListener",
                        c"change",
                        c"Lapp/kabewe/engine/DisplayFit$Change;",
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
// DisplayFit$SliderListener.onProgressChanged(Landroid/widget/SeekBar;IZ)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_00024SliderListener_onProgressChanged__Landroid_widget_SeekBar_2IZ(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: u8,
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$SliderListener",
                        c"label",
                        c"Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$SliderListener",
                        c"name",
                        c"Ljava/lang/String;",
                        Object,
                        s[2].p(),
                        None,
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
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/DisplayFit$SliderListener", c"min", c"I", Int, s[2].p(), None)?;
                    s[3] = local[2].clone();
                    s[2] = bits(s[2].i().wrapping_add(s[3].i()) as u64);
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16("%")?;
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
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/DisplayFit$SliderListener",
                        c"change",
                        c"Lapp/kabewe/engine/DisplayFit$Change;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit$SliderListener", c"min", c"I", Int, s[1].p(), None)?;
                    s[2] = local[2].clone();
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Change", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit$SliderListener.onStartTrackingTouch(Landroid/widget/SeekBar;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_00024SliderListener_onStartTrackingTouch__Landroid_widget_SeekBar_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 0] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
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
// DisplayFit$SliderListener.onStopTrackingTouch(Landroid/widget/SeekBar;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_00024SliderListener_onStopTrackingTouch__Landroid_widget_SeekBar_2(
    env: Env,
    this: usize,
    a0: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 0] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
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
// DisplayFit$Target.rustInit(Ljava/util/BitSet;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_00024Target_rustInit__Ljava_util_BitSet_2Ljava_lang_String_2(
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
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit$Target", c"bits", c"Ljava/util/BitSet;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit$Target", c"label", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.key(I)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_key__I(env: Env, this: usize, a0: i32) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    if s[0].i() >= 0 {
                        block = 5;
                        continue;
                    }
                    s[0] = env.text16("fitDefault")?;
                    block = 14;
                    continue;
                }
                5 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("fit:")?;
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
                    block = 14;
                }
                14 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// DisplayFit.key(IZ)Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_key__IZ(env: Env, this: usize, a0: i32, a1: u8) -> usize {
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
                    if s[0].i() >= 0 {
                        block = 11;
                        continue;
                    }
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 7;
                        continue;
                    }
                    s[0] = env.text16("fitLDefault")?;
                    block = 9;
                    continue;
                }
                7 => {
                    s[0] = env.text16("fitPDefault")?;
                    block = 9;
                }
                9 => {
                    return Ok(s[0].clone());
                }
                11 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[1].clone();
                    if s[1].i() == 0 {
                        block = 19;
                        continue;
                    }
                    s[1] = env.text16("fitL:")?;
                    block = 21;
                    continue;
                }
                19 => {
                    s[1] = env.text16("fitP:")?;
                    block = 21;
                }
                21 => {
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
// DisplayFit.rustInit(Landroid/content/SharedPreferences;IZ)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_rustInit__Landroid_content_SharedPreferences_2IZ(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = int(100);
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"zoom", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.text16("portraitPan")?;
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
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"scroll", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[2] = local[3].clone();
                    s[1] =
                        env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(IZ)Ljava/lang/String;", Object, 0, &[s[1].0, s[2].0])?;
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
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    if s[0].p() != 0 {
                        block = 27;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[1] = env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[1].0])?;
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
                    local[4] = s[0].clone();
                    block = 27;
                }
                27 => {
                    s[0] = local[4].clone();
                    if s[0].p() != 0 {
                        block = 47;
                        continue;
                    }
                    s[0] = local[2].clone();
                    if s[0].i() < 0 {
                        block = 47;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = int(-1);
                    s[2] = local[3].clone();
                    s[1] =
                        env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(IZ)Ljava/lang/String;", Object, 0, &[s[1].0, s[2].0])?;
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
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    if s[0].p() != 0 {
                        block = 47;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = int(-1);
                    s[1] = env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[1].0])?;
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
                    local[4] = s[0].clone();
                    block = 47;
                }
                47 => {
                    s[0] = local[0].clone();
                    s[1] = local[4].clone();
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit", c"applyEncoded", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.applyEncoded(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_applyEncoded__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 9] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        0 => {
                            s[0] = int(0);
                            local[2] = s[0].clone();
                            s[0] = int(3);
                            local[3] = s[0].clone();
                            s[0] = int(100);
                            local[4] = s[0].clone();
                            s[0] = int(0);
                            local[5] = s[0].clone();
                            s[0] = int(0);
                            local[6] = s[0].clone();
                            s[0] = local[1].clone();
                            if s[0].p() == 0 {
                                block = 69;
                                continue;
                            }
                            s[0] = local[1].clone();
                            s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() != 0 {
                                block = 69;
                                continue;
                            }
                            block = 16;
                        }
                        16 => {
                            s[0] = local[1].clone();
                            s[1] = env.text16(",")?;
                            s[0] = env.call(
                                Virtual,
                                c"java/lang/String",
                                c"split",
                                c"(Ljava/lang/String;)[Ljava/lang/String;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            local[7] = s[0].clone();
                            s[0] = local[7].clone();
                            s[0] = env.length(s[0].p())?;
                            s[1] = int(5);
                            if s[0].i() < s[1].i() {
                                block = 55;
                                continue;
                            }
                            s[0] = local[7].clone();
                            s[1] = int(0);
                            s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Static, c"java/lang/Integer", c"parseInt", c"(Ljava/lang/String;)I", Int, 0, &[s[0].0])?;
                            local[2] = s[0].clone();
                            s[0] = local[7].clone();
                            s[1] = int(1);
                            s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Static, c"java/lang/Integer", c"parseInt", c"(Ljava/lang/String;)I", Int, 0, &[s[0].0])?;
                            local[3] = s[0].clone();
                            s[0] = local[7].clone();
                            s[1] = int(2);
                            s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Static, c"java/lang/Integer", c"parseInt", c"(Ljava/lang/String;)I", Int, 0, &[s[0].0])?;
                            local[4] = s[0].clone();
                            s[0] = local[7].clone();
                            s[1] = int(3);
                            s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Static, c"java/lang/Integer", c"parseInt", c"(Ljava/lang/String;)I", Int, 0, &[s[0].0])?;
                            local[5] = s[0].clone();
                            s[0] = local[7].clone();
                            s[1] = int(4);
                            s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"trim", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Static, c"java/lang/Integer", c"parseInt", c"(Ljava/lang/String;)I", Int, 0, &[s[0].0])?;
                            local[6] = s[0].clone();
                            block = 55;
                        }
                        55 => {
                            block = 69;
                            continue;
                        }
                        57 => {
                            local[7] = s[0].clone();
                            s[0] = int(0);
                            local[2] = s[0].clone();
                            s[0] = int(3);
                            local[3] = s[0].clone();
                            s[0] = int(100);
                            local[4] = s[0].clone();
                            s[0] = int(0);
                            local[5] = s[0].clone();
                            s[0] = int(0);
                            local[6] = s[0].clone();
                            block = 69;
                        }
                        69 => {
                            s[0] = local[2].clone();
                            s[1] = local[3].clone();
                            s[2] = local[4].clone();
                            s[3] = local[5].clone();
                            s[4] = local[6].clone();
                            s[0] = env.call(
                                Static,
                                c"app/kabewe/engine/Policy",
                                c"fit",
                                c"(IIIII)J",
                                Long,
                                0,
                                &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                            )?;
                            local[7] = s[0].clone();
                            s[0] = local[0].clone();
                            s[1] = local[7].clone();
                            s[2] = int(32);
                            s[1] = bits((s[1].0 as u64).wrapping_shr(s[2].i() as u32) as u64);
                            s[1] = int(s[1].l() as i32);
                            env.field(false, c"app/kabewe/engine/DisplayFit", c"mode", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[1] = local[7].clone();
                            s[2] = int(24);
                            s[1] = bits((s[1].0 as u64).wrapping_shr(s[2].i() as u32) as u64);
                            s[1] = int(s[1].l() as i32);
                            s[2] = int(255);
                            s[1] = bits((s[1].i() & s[2].i()) as u64);
                            env.field(false, c"app/kabewe/engine/DisplayFit", c"background", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[1] = local[7].clone();
                            s[2] = int(16);
                            s[1] = bits((s[1].0 as u64).wrapping_shr(s[2].i() as u32) as u64);
                            s[1] = int(s[1].l() as i32);
                            s[2] = int(255);
                            s[1] = bits((s[1].i() & s[2].i()) as u64);
                            env.field(false, c"app/kabewe/engine/DisplayFit", c"zoom", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[1] = local[7].clone();
                            s[2] = int(8);
                            s[1] = bits((s[1].0 as u64).wrapping_shr(s[2].i() as u32) as u64);
                            s[1] = int(s[1].l() as i32);
                            s[2] = int(255);
                            s[1] = bits((s[1].i() & s[2].i()) as u64);
                            s[2] = int(100);
                            s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                            env.field(false, c"app/kabewe/engine/DisplayFit", c"x", c"I", Int, s[0].p(), Some(s[1].0))?;
                            s[0] = local[0].clone();
                            s[1] = local[7].clone();
                            s[1] = int(s[1].l() as i32);
                            s[2] = int(255);
                            s[1] = bits((s[1].i() & s[2].i()) as u64);
                            s[2] = int(100);
                            s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                            env.field(false, c"app/kabewe/engine/DisplayFit", c"y", c"I", Int, s[0].p(), Some(s[1].0))?;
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
            if (16..55).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 57;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// DisplayFit.clamp(III)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_clamp__III(env: Env, this: usize, a0: i32, a1: i32, a2: i32) -> i32 {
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
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[2] = local[0].clone();
                    s[1] = env.call(Static, c"java/lang/Math", c"min", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    s[0] = env.call(Static, c"java/lang/Math", c"max", c"(II)I", Int, 0, &[s[0].0, s[1].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// DisplayFit.encode()Ljava/lang/String;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_encode__(env: Env, this: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit", c"mode", c"I", Int, s[1].p(), None)?;
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(",")?;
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
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit", c"background", c"I", Int, s[1].p(), None)?;
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(",")?;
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
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit", c"zoom", c"I", Int, s[1].p(), None)?;
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(",")?;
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
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit", c"x", c"I", Int, s[1].p(), None)?;
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(",")?;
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
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit", c"y", c"I", Int, s[1].p(), None)?;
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
// DisplayFit.tone(Landroid/graphics/Bitmap;Z)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_tone__Landroid_graphics_Bitmap_2Z(env: Env, this: usize, a0: usize, a1: u8) -> i32 {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getWidth", c"()I", Int, s[0].p(), &[])?;
                    s[0] = float(s[0].i() as f32);
                    s[1] = local[1].clone();
                    if s[1].i() == 0 {
                        block = 8;
                        continue;
                    }
                    s[1] = bits(1062668861);
                    block = 10;
                    continue;
                }
                8 => {
                    s[1] = bits(1042536202);
                    block = 10;
                }
                10 => {
                    s[0] = float(s[0].f() * s[1].f());
                    s[0] = int(s[0].f() as i32);
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getHeight", c"()I", Int, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = local[3].clone();
                    s[3] = int(5);
                    if s[3].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[2] = bits(s[2].i().wrapping_div(s[3].i()) as u64);
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getPixel", c"(II)I", Int, s[0].p(), &[s[1].0, s[2].0])?;
                    s[1] = local[0].clone();
                    s[2] = local[2].clone();
                    s[3] = int(2);
                    s[4] = local[3].clone();
                    s[3] = bits(s[3].i().wrapping_mul(s[4].i()) as u64);
                    s[4] = int(5);
                    if s[4].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[3] = bits(s[3].i().wrapping_div(s[4].i()) as u64);
                    s[1] = env.call(Virtual, c"android/graphics/Bitmap", c"getPixel", c"(II)I", Int, s[1].p(), &[s[2].0, s[3].0])?;
                    s[2] = local[0].clone();
                    s[3] = local[2].clone();
                    s[4] = int(3);
                    s[5] = local[3].clone();
                    s[4] = bits(s[4].i().wrapping_mul(s[5].i()) as u64);
                    s[5] = int(5);
                    if s[5].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[4] = bits(s[4].i().wrapping_div(s[5].i()) as u64);
                    s[2] = env.call(Virtual, c"android/graphics/Bitmap", c"getPixel", c"(II)I", Int, s[2].p(), &[s[3].0, s[4].0])?;
                    s[3] = local[0].clone();
                    s[4] = local[2].clone();
                    s[5] = int(4);
                    s[6] = local[3].clone();
                    s[5] = bits(s[5].i().wrapping_mul(s[6].i()) as u64);
                    s[6] = int(5);
                    if s[6].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[5] = bits(s[5].i().wrapping_div(s[6].i()) as u64);
                    s[3] = env.call(Virtual, c"android/graphics/Bitmap", c"getPixel", c"(II)I", Int, s[3].p(), &[s[4].0, s[5].0])?;
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"tone", c"(IIII)I", Int, 0, &[s[0].0, s[1].0, s[2].0, s[3].0])?;
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as i32
}
// DisplayFit.frosted(Landroid/graphics/Bitmap;)Landroid/graphics/Bitmap;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_frosted__Landroid_graphics_Bitmap_2(env: Env, this: usize, a0: usize) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 9] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getGenerationId", c"()I", Int, s[0].p(), &[])?;
                    local[1] = s[0].clone();
                    s[0] = env.field(true, c"app/kabewe/engine/DisplayFit", c"soft", c"Landroid/util/LruCache;", Object, 0, None)?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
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
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    if s[0].p() == 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                14 => {
                    s[0] = int(32);
                    s[1] = int(32);
                    s[2] =
                        env.field(true, c"android/graphics/Bitmap$Config", c"ARGB_8888", c"Landroid/graphics/Bitmap$Config;", Object, 0, None)?;
                    s[0] = env.call(
                        Static,
                        c"android/graphics/Bitmap",
                        c"createBitmap",
                        c"(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = env.alloc(c"android/graphics/Canvas")?;
                    s[1] = s[0].clone();
                    s[2] = local[3].clone();
                    env.call(Special, c"android/graphics/Canvas", c"<init>", c"(Landroid/graphics/Bitmap;)V", Void, s[1].p(), &[s[2].0])?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = bits(18446744073695474762);
                    env.call(Virtual, c"android/graphics/Canvas", c"drawColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[2] = bits(0);
                    env.cast(s[2].p(), c"android/graphics/Rect")?;
                    s[3] = env.alloc(c"android/graphics/Rect")?;
                    s[4] = s[3].clone();
                    s[5] = int(0);
                    s[6] = int(0);
                    s[7] = int(32);
                    s[8] = int(32);
                    env.call(Special, c"android/graphics/Rect", c"<init>", c"(IIII)V", Void, s[4].p(), &[s[5].0, s[6].0, s[7].0, s[8].0])?;
                    s[4] = env.alloc(c"android/graphics/Paint")?;
                    s[5] = s[4].clone();
                    s[6] = int(2);
                    env.call(Special, c"android/graphics/Paint", c"<init>", c"(I)V", Void, s[5].p(), &[s[6].0])?;
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawBitmap",
                        c"(Landroid/graphics/Bitmap;Landroid/graphics/Rect;Landroid/graphics/Rect;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = int(2048);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    local[5] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = local[5].clone();
                    s[2] = int(0);
                    s[3] = int(32);
                    s[4] = int(0);
                    s[5] = int(0);
                    s[6] = int(32);
                    s[7] = int(32);
                    env.call(
                        Virtual,
                        c"android/graphics/Bitmap",
                        c"getPixels",
                        c"([IIIIIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0],
                    )?;
                    s[0] = local[5].clone();
                    env.call(Static, c"app/kabewe/engine/Policy", c"blur", c"([I)V", Void, 0, &[s[0].0])?;
                    s[0] = local[3].clone();
                    s[1] = local[5].clone();
                    s[2] = int(0);
                    s[3] = int(32);
                    s[4] = int(0);
                    s[5] = int(0);
                    s[6] = int(32);
                    s[7] = int(32);
                    env.call(
                        Virtual,
                        c"android/graphics/Bitmap",
                        c"setPixels",
                        c"([IIIIIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0],
                    )?;
                    s[0] = env.field(true, c"app/kabewe/engine/DisplayFit", c"soft", c"Landroid/util/LruCache;", Object, 0, None)?;
                    s[1] = local[1].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[2] = local[3].clone();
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
                    s[0] = local[3].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// DisplayFit.paint(Landroid/graphics/Canvas;Landroid/graphics/Bitmap;FF)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_paint__Landroid_graphics_Canvas_2Landroid_graphics_Bitmap_2FF(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: f32,
    a3: f32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = float(a2);
        local[4] = float(a3);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[5] = bits(1056964608);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/DisplayFit",
                        c"paint",
                        c"(Landroid/graphics/Canvas;Landroid/graphics/Bitmap;FFF)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.paint(Landroid/graphics/Canvas;Landroid/graphics/Bitmap;FFF)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_paint__Landroid_graphics_Canvas_2Landroid_graphics_Bitmap_2FFF(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: f32,
    a3: f32,
    a4: f32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 26] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 12] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = float(a2);
        local[4] = float(a3);
        local[5] = float(a4);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getWidth", c"()I", Int, s[0].p(), &[])?;
                    local[12] = s[0].clone();
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"getHeight", c"()I", Int, s[0].p(), &[])?;
                    local[13] = s[0].clone();
                    s[0] = env.alloc(c"app/kabewe/engine/Framing")?;
                    s[1] = s[0].clone();
                    s[2] = local[12].clone();
                    s[3] = local[13].clone();
                    s[4] = local[3].clone();
                    s[5] = local[4].clone();
                    s[6] = local[0].clone();
                    s[6] = env.field(false, c"app/kabewe/engine/DisplayFit", c"mode", c"I", Int, s[6].p(), None)?;
                    s[7] = local[0].clone();
                    s[7] = env.field(false, c"app/kabewe/engine/DisplayFit", c"zoom", c"I", Int, s[7].p(), None)?;
                    s[8] = local[0].clone();
                    s[8] = env.field(false, c"app/kabewe/engine/DisplayFit", c"x", c"I", Int, s[8].p(), None)?;
                    s[9] = local[0].clone();
                    s[9] = env.field(false, c"app/kabewe/engine/DisplayFit", c"y", c"I", Int, s[9].p(), None)?;
                    s[10] = local[0].clone();
                    s[10] = env.field(false, c"app/kabewe/engine/DisplayFit", c"scroll", c"Z", Bool, s[10].p(), None)?;
                    s[11] = local[5].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Framing",
                        c"<init>",
                        c"(IIFFIIIIZF)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0, s[5].0, s[6].0, s[7].0, s[8].0, s[9].0, s[10].0, s[11].0],
                    )?;
                    local[14] = s[0].clone();
                    s[0] = local[14].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Framing", c"width", c"F", Float, s[0].p(), None)?;
                    local[15] = s[0].clone();
                    s[0] = local[14].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Framing", c"height", c"F", Float, s[0].p(), None)?;
                    local[16] = s[0].clone();
                    s[0] = local[14].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Framing", c"left", c"F", Float, s[0].p(), None)?;
                    local[17] = s[0].clone();
                    s[0] = local[14].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Framing", c"top", c"F", Float, s[0].p(), None)?;
                    local[18] = s[0].clone();
                    s[0] = env.alloc(c"android/graphics/Paint")?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    env.call(Special, c"android/graphics/Paint", c"<init>", c"(I)V", Void, s[1].p(), &[s[2].0])?;
                    local[19] = s[0].clone();
                    s[0] = local[15].clone();
                    s[1] = bits(1036831949);
                    s[0] = float(s[0].f() + s[1].f());
                    s[1] = local[3].clone();
                    s[0] = int(if s[0].f() == s[1].f() {
                        0
                    } else if s[0].f() < s[1].f() {
                        -1
                    } else {
                        1
                    });
                    if s[0].i() < 0 {
                        block = 58;
                        continue;
                    }
                    s[0] = bits(1036831949);
                    s[1] = local[16].clone();
                    s[0] = float(s[0].f() + s[1].f());
                    s[1] = local[4].clone();
                    s[0] = int(if s[0].f() == s[1].f() {
                        0
                    } else if s[0].f() < s[1].f() {
                        -1
                    } else {
                        1
                    });
                    if s[0].i() < 0 {
                        block = 58;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"android/graphics/Bitmap", c"hasAlpha", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 61;
                        continue;
                    }
                    block = 58;
                }
                58 => {
                    s[0] = int(1);
                    block = 63;
                    continue;
                }
                61 => {
                    s[0] = int(0);
                    block = 63;
                }
                63 => {
                    local[20] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit", c"background", c"I", Int, s[0].p(), None)?;
                    if !matches!(s[0].i(), 3 | 4) {
                        block = 156;
                        continue;
                    }
                    s[0] = local[20].clone();
                    if s[0].i() == 0 {
                        block = 156;
                        continue;
                    }
                    s[0] = local[12].clone();
                    s[0] = float(s[0].i() as f32);
                    local[21] = s[0].clone();
                    s[0] = local[13].clone();
                    s[0] = float(s[0].i() as f32);
                    local[22] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = local[21].clone();
                    s[0] = float(s[0].f() / s[1].f());
                    s[1] = local[4].clone();
                    s[2] = local[22].clone();
                    s[1] = float(s[1].f() / s[2].f());
                    s[0] = env.call(Static, c"java/lang/Math", c"max", c"(FF)F", Float, 0, &[s[0].0, s[1].0])?;
                    local[23] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = local[21].clone();
                    s[2] = local[23].clone();
                    s[1] = float(s[1].f() * s[2].f());
                    s[0] = float(s[0].f() - s[1].f());
                    s[1] = float(2.0);
                    s[0] = float(s[0].f() / s[1].f());
                    local[24] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[23].clone();
                    s[2] = local[22].clone();
                    s[1] = float(s[1].f() * s[2].f());
                    s[0] = float(s[0].f() - s[1].f());
                    s[1] = float(2.0);
                    s[0] = float(s[0].f() / s[1].f());
                    local[25] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"frosted",
                        c"(Landroid/graphics/Bitmap;)Landroid/graphics/Bitmap;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    s[2] = bits(0);
                    env.cast(s[2].p(), c"android/graphics/Rect")?;
                    s[3] = env.alloc(c"android/graphics/RectF")?;
                    s[4] = s[3].clone();
                    s[5] = local[24].clone();
                    s[6] = local[25].clone();
                    s[7] = local[3].clone();
                    s[8] = local[24].clone();
                    s[7] = float(s[7].f() - s[8].f());
                    s[8] = local[4].clone();
                    s[9] = local[25].clone();
                    s[8] = float(s[8].f() - s[9].f());
                    env.call(Special, c"android/graphics/RectF", c"<init>", c"(FFFF)V", Void, s[4].p(), &[s[5].0, s[6].0, s[7].0, s[8].0])?;
                    s[4] = local[19].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawBitmap",
                        c"(Landroid/graphics/Bitmap;Landroid/graphics/Rect;Landroid/graphics/RectF;Landroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[19].clone();
                    s[1] = env.alloc(c"android/graphics/LinearGradient")?;
                    s[2] = s[1].clone();
                    s[3] = float(0.0);
                    s[4] = float(0.0);
                    s[5] = float(0.0);
                    s[6] = local[4].clone();
                    s[7] = bits(1195726192);
                    s[8] = bits(18446744071697868348);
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
                    s[0] = local[16].clone();
                    local[7] = s[0].clone();
                    s[0] = local[15].clone();
                    local[6] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = float(0.0);
                    s[2] = float(0.0);
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[5] = local[19].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawRect",
                        c"(FFFFLandroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[0] = local[19].clone();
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
                    s[0] = local[17].clone();
                    local[8] = s[0].clone();
                    s[0] = bits(0);
                    local[9] = s[0].clone();
                    s[0] = local[19].clone();
                    local[10] = s[0].clone();
                    s[0] = local[18].clone();
                    local[11] = s[0].clone();
                    block = 224;
                    continue;
                }
                156 => {
                    s[0] = local[15].clone();
                    local[6] = s[0].clone();
                    s[0] = local[16].clone();
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/DisplayFit", c"background", c"I", Int, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 166;
                        continue;
                    }
                    s[0] = local[20].clone();
                    if s[0].i() != 0 {
                        block = 187;
                        continue;
                    }
                    block = 166;
                }
                166 => {
                    s[0] = local[17].clone();
                    local[8] = s[0].clone();
                    s[0] = bits(0);
                    local[9] = s[0].clone();
                    s[0] = local[19].clone();
                    local[10] = s[0].clone();
                    s[0] = local[18].clone();
                    local[11] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/DisplayFit", c"background", c"I", Int, s[1].p(), None)?;
                    s[2] = int(2);
                    if s[1].i() != s[2].i() {
                        block = 182;
                        continue;
                    }
                    s[1] = bits(18446744073692774400);
                    block = 184;
                    continue;
                }
                182 => {
                    s[1] = bits(18446744073693828901);
                    block = 184;
                }
                184 => {
                    env.call(Virtual, c"android/graphics/Canvas", c"drawColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 224;
                    continue;
                }
                187 => {
                    s[0] = local[19].clone();
                    s[1] = env.alloc(c"android/graphics/LinearGradient")?;
                    s[2] = s[1].clone();
                    s[3] = float(0.0);
                    s[4] = float(0.0);
                    s[5] = local[3].clone();
                    s[6] = local[4].clone();
                    s[7] = local[2].clone();
                    s[8] = int(0);
                    s[7] = env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"tone",
                        c"(Landroid/graphics/Bitmap;Z)I",
                        Int,
                        0,
                        &[s[7].0, s[8].0],
                    )?;
                    s[8] = local[2].clone();
                    s[9] = int(1);
                    s[8] = env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"tone",
                        c"(Landroid/graphics/Bitmap;Z)I",
                        Int,
                        0,
                        &[s[8].0, s[9].0],
                    )?;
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
                    s[0] = local[18].clone();
                    local[11] = s[0].clone();
                    s[0] = local[19].clone();
                    local[10] = s[0].clone();
                    s[0] = bits(0);
                    local[9] = s[0].clone();
                    s[0] = local[17].clone();
                    local[8] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = float(0.0);
                    s[2] = float(0.0);
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[5] = local[10].clone();
                    env.call(
                        Virtual,
                        c"android/graphics/Canvas",
                        c"drawRect",
                        c"(FFFFLandroid/graphics/Paint;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[0] = local[10].clone();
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
                    block = 224;
                }
                224 => {
                    // Paint reflected margins before drawing the unmodified source.
                    if local[20].i() != 0 && env.field(false,c"app/kabewe/engine/DisplayFit",c"background",c"I",Int,this,None)?.i()==3 {
                        super::mirror::paint(env, a0, a1, [a2,a3], [local[12].i() as f32,local[13].i() as f32],
                            [local[8].f(),local[11].f(),local[6].f(),local[7].f()])?;
                    }
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[2] = local[9].clone();
                    s[3] = env.alloc(c"android/graphics/RectF")?;
                    s[4] = s[3].clone();
                    s[5] = local[8].clone();
                    s[6] = local[11].clone();
                    s[7] = local[8].clone();
                    s[8] = local[6].clone();
                    s[7] = float(s[7].f() + s[8].f());
                    s[8] = local[11].clone();
                    s[9] = local[7].clone();
                    s[8] = float(s[8].f() + s[9].f());
                    env.call(Special, c"android/graphics/RectF", c"<init>", c"(FFFF)V", Void, s[4].p(), &[s[5].0, s[6].0, s[7].0, s[8].0])?;
                    s[4] = local[10].clone();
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
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.edit(Lapp/kabewe/engine/Home;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_edit__Lapp_kabewe_engine_Home_2I(env: Env, this: usize, a0: usize, a1: i32) -> () {
    let result=env.finish((||->R{
let mut local:[V;16]=core::array::from_fn(|_|bits(0));let mut s:[V;13]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Home",c"core",c"Lapp/kabewe/engine/Core;",Object,s[0].p(),None)?;
s[0]=env.field(false,c"app/kabewe/engine/Core",c"p",c"Landroid/content/SharedPreferences;",Object,s[0].p(),None)?;
local[2]=s[0].clone();
s[0]=int(2);
s[0]=env.array(Object,s[0].i(),Some(c"app/kabewe/engine/DisplayFit"))?;
s[1]=s[0].clone();
s[2]=int(0);
s[3]=env.alloc(c"app/kabewe/engine/DisplayFit")?;
s[4]=s[3].clone();
s[5]=local[2].clone();
s[6]=local[1].clone();
s[7]=int(0);
env.call(Special,c"app/kabewe/engine/DisplayFit",c"<init>",c"(Landroid/content/SharedPreferences;IZ)V",Void,s[4].p(),&[s[5].0,s[6].0,s[7].0])?;
env.at(Object,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(1);
s[3]=env.alloc(c"app/kabewe/engine/DisplayFit")?;
s[4]=s[3].clone();
s[5]=local[2].clone();
s[6]=local[1].clone();
s[7]=int(1);
env.call(Special,c"app/kabewe/engine/DisplayFit",c"<init>",c"(Landroid/content/SharedPreferences;IZ)V",Void,s[4].p(),&[s[5].0,s[6].0,s[7].0])?;
env.at(Object,s[1].p(),s[2].i(),Some(s[3].0))?;
local[3]=s[0].clone();
s[0]=int(1);
s[0]=env.array(Int,s[0].i(),None)?;
s[1]=s[0].clone();
s[2]=int(0);
s[3]=local[0].clone();
s[3]=env.call(Virtual,c"app/kabewe/engine/Home",c"isLandscape",c"()Z",Bool,s[3].p(),&[])?;
if s[3].i()==0{block=35;continue;}
s[3]=int(1);
block=37;continue;
},
35=>{
s[3]=int(0);
block=37;
},
37=>{
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
local[4]=s[0].clone();
s[0]=int(2);
s[0]=env.array(Bool,s[0].i(),None)?;
s[1]=s[0].clone();
s[2]=int(0);
s[3]=int(0);
env.at(Bool,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(1);
s[3]=int(0);
env.at(Bool,s[1].p(),s[2].i(),Some(s[3].0))?;
local[5]=s[0].clone();
s[0]=local[1].clone();
local[6]=s[0].clone();
s[0]=local[1].clone();
if s[0].i()>=0{block=78;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Home",c"core",c"Lapp/kabewe/engine/Core;",Object,s[0].p(),None)?;
s[1]=local[4].clone();
s[2]=int(0);
s[1]=env.at(Int,s[1].p(),s[2].i(),None)?;
s[2]=int(1);
if s[1].i()!=s[2].i(){block=64;continue;}
s[1]=int(1);
block=66;continue;
},
64=>{
s[1]=int(0);
block=66;
},
66=>{
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"current",c"(Z)I",Int,s[0].p(),&[s[1].0])?;
local[6]=s[0].clone();
s[0]=local[6].clone();
s[1]=int(3);
if s[0].i()>=s[1].i(){block=78;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Home",c"core",c"Lapp/kabewe/engine/Core;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"all",c"()Ljava/util/BitSet;",Object,s[0].p(),&[])?;
s[1]=int(3);
s[0]=env.call(Virtual,c"java/util/BitSet",c"nextSetBit",c"(I)I",Int,s[0].p(),&[s[1].0])?;
local[6]=s[0].clone();
block=78;
},
78=>{
s[0]=local[0].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Ui",c"card",c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",Object,0,&[s[0].0])?;
local[7]=s[0].clone();
s[0]=env.alloc(c"app/kabewe/engine/DisplayFit$Preview")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$Preview",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
local[8]=s[0].clone();
s[0]=local[8].clone();
s[1]=local[4].clone();
s[2]=int(0);
s[1]=env.at(Int,s[1].p(),s[2].i(),None)?;
s[2]=int(1);
if s[1].i()!=s[2].i(){block=95;continue;}
s[1]=int(1);
block=97;continue;
},
95=>{
s[1]=int(0);
block=97;
},
97=>{
env.field(false,c"app/kabewe/engine/DisplayFit$Preview",c"landscape",c"Z",Bool,s[0].p(),Some(s[1].0))?;
s[0]=local[8].clone();
s[1]=local[3].clone();
s[2]=local[4].clone();
s[3]=int(0);
s[2]=env.at(Int,s[2].p(),s[3].i(),None)?;
s[1]=env.at(Object,s[1].p(),s[2].i(),None)?;
env.field(false,c"app/kabewe/engine/DisplayFit$Preview",c"fit",c"Lapp/kabewe/engine/DisplayFit;",Object,s[0].p(),Some(s[1].0))?;
s[0]=local[6].clone();
s[1]=int(3);
if s[0].i()<s[1].i(){block=119;continue;}
s[0]=local[0].clone();
s[1]=local[7].clone();
s[2]=local[8].clone();
s[3]=int(180);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[1]=local[8].clone();
s[2]=local[6].clone();
s[3]=int(0);
env.call(Virtual,c"app/kabewe/engine/Home",c"bind",c"(Landroid/widget/ImageView;IZ)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
block=119;
},
119=>{
s[0]=local[0].clone();
s[1]=local[7].clone();
s[2]=local[0].clone();
s[3]=env.text16("竖屏和横屏分别保存适配参数。预设和批量应用只作用于当前选中的方向。镜像柔化只在横屏留白处延展画面；竖屏使用柔化背景。缩放超过 100% 可能裁边。")?;
s[4]=int(13);
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[5].p(),None)?;
s[2]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[9]=s[0].clone();
s[0]=local[0].clone();
s[1]=int(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"box",c"(Z)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[10]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[7].clone();
s[2]=local[10].clone();
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=int(2);
s[0]=env.array(Object,s[0].i(),Some(c"java/lang/Runnable"))?;
local[11]=s[0].clone();
s[0]=local[11].clone();
s[1]=int(0);
s[2]=env.alloc(c"app/kabewe/engine/DisplayFit$1")?;
s[3]=s[2].clone();
s[4]=local[9].clone();
s[5]=local[0].clone();
s[6]=local[4].clone();
s[7]=local[8].clone();
s[8]=local[3].clone();
s[9]=local[11].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$1",c"<init>",c"(Landroid/widget/LinearLayout;Lapp/kabewe/engine/Home;[ILapp/kabewe/engine/DisplayFit$Preview;[Lapp/kabewe/engine/DisplayFit;[Ljava/lang/Runnable;)V",Void,s[3].p(),&[s[4].0,s[5].0,s[6].0,s[7].0,s[8].0,s[9].0])?;
env.at(Object,s[0].p(),s[1].i(),Some(s[2].0))?;
s[0]=local[11].clone();
s[1]=int(1);
s[2]=env.alloc(c"app/kabewe/engine/DisplayFit$2")?;
s[3]=s[2].clone();
s[4]=local[10].clone();
s[5]=local[4].clone();
s[6]=local[3].clone();
s[7]=local[0].clone();
s[8]=local[5].clone();
s[9]=local[8].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$2",c"<init>",c"(Landroid/widget/LinearLayout;[I[Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/Home;[ZLapp/kabewe/engine/DisplayFit$Preview;)V",Void,s[3].p(),&[s[4].0,s[5].0,s[6].0,s[7].0,s[8].0,s[9].0])?;
env.at(Object,s[0].p(),s[1].i(),Some(s[2].0))?;
s[0]=local[11].clone();
s[1]=int(0);
s[0]=env.at(Object,s[0].p(),s[1].i(),None)?;
env.call(Virtual,c"java/lang/Runnable",c"run",c"()V",Void,s[0].p(),&[])?;
s[0]=local[11].clone();
s[1]=int(1);
s[0]=env.at(Object,s[0].p(),s[1].i(),None)?;
env.call(Virtual,c"java/lang/Runnable",c"run",c"()V",Void,s[0].p(),&[])?;
s[0]=local[0].clone();
s[1]=local[7].clone();
s[2]=env.text16("预设样式")?;
env.call(Virtual,c"app/kabewe/engine/Home",c"section",c"(Landroid/widget/LinearLayout;Ljava/lang/String;)V",Void,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=local[0].clone();
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[12]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[12].clone();
s[2]=env.text16("选择预设…")?;
s[3]=int(0);
s[4]=env.alloc(c"app/kabewe/engine/DisplayFit$3")?;
s[5]=s[4].clone();
s[6]=local[0].clone();
s[7]=local[2].clone();
s[8]=local[3].clone();
s[9]=local[4].clone();
s[10]=local[5].clone();
s[11]=local[8].clone();
s[12]=local[11].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$3",c"<init>",c"(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;[Ljava/lang/Runnable;)V",Void,s[5].p(),&[s[6].0,s[7].0,s[8].0,s[9].0,s[10].0,s[11].0,s[12].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[1]=local[12].clone();
s[2]=env.text16("保存为预设")?;
s[3]=int(0);
s[4]=env.alloc(c"app/kabewe/engine/DisplayFit$4")?;
s[5]=s[4].clone();
s[6]=local[0].clone();
s[7]=local[2].clone();
s[8]=local[3].clone();
s[9]=local[4].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$4",c"<init>",c"(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I)V",Void,s[5].p(),&[s[6].0,s[7].0,s[8].0,s[9].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=int(1);
s[0]=env.array(Object,s[0].i(),Some(c"app/kabewe/engine/Sheet"))?;
local[13]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[7].clone();
s[2]=local[1].clone();
if s[2].i()>=0{block=225;continue;}
s[2]=env.text16("恢复当前方向默认")?;
block=227;continue;
},
225=>{
s[2]=env.text16("恢复当前方向跟随全局")?;
block=227;
},
227=>{
s[3]=int(0);
s[4]=env.alloc(c"app/kabewe/engine/DisplayFit$5")?;
s[5]=s[4].clone();
s[6]=local[4].clone();
s[7]=local[2].clone();
s[8]=local[1].clone();
s[9]=local[0].clone();
s[10]=local[13].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$5",c"<init>",c"([ILandroid/content/SharedPreferences;ILapp/kabewe/engine/Home;[Lapp/kabewe/engine/Sheet;)V",Void,s[5].p(),&[s[6].0,s[7].0,s[8].0,s[9].0,s[10].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=local[0].clone();
s[1]=local[1].clone();
s[0]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"targetFor",c"(Lapp/kabewe/engine/Home;I)Lapp/kabewe/engine/DisplayFit$Target;",Object,0,&[s[0].0,s[1].0])?;
local[14]=s[0].clone();
s[0]=local[14].clone();
if s[0].p()==0{block=276;continue;}
s[0]=local[0].clone();
s[1]=local[7].clone();
s[2]=env.alloc(c"java/lang/StringBuilder")?;
s[3]=s[2].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[3]=env.text16("应用到")?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[3]=local[14].clone();
s[3]=env.field(false,c"app/kabewe/engine/DisplayFit$Target",c"label",c"Ljava/lang/String;",Object,s[3].p(),None)?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[3]=env.text16("（")?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[3]=local[14].clone();
s[3]=env.field(false,c"app/kabewe/engine/DisplayFit$Target",c"bits",c"Ljava/util/BitSet;",Object,s[3].p(),None)?;
s[3]=env.call(Virtual,c"java/util/BitSet",c"cardinality",c"()I",Int,s[3].p(),&[])?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[3]=env.text16(" 张）")?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[2].p(),&[])?;
s[3]=int(0);
s[4]=env.alloc(c"app/kabewe/engine/DisplayFit$6")?;
s[5]=s[4].clone();
s[6]=local[0].clone();
s[7]=local[14].clone();
s[8]=local[4].clone();
s[9]=local[2].clone();
s[10]=local[3].clone();
s[11]=local[13].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$6",c"<init>",c"(Lapp/kabewe/engine/Home;Lapp/kabewe/engine/DisplayFit$Target;[ILandroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[Lapp/kabewe/engine/Sheet;)V",Void,s[5].p(),&[s[6].0,s[7].0,s[8].0,s[9].0,s[10].0,s[11].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
block=276;
},
276=>{
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=local[1].clone();
if s[1].i()>=0{block=285;continue;}
s[1]=env.text16("默认壁纸显示")?;
block=287;continue;
},
285=>{
s[1]=env.text16("调整这张壁纸")?;
block=287;
},
287=>{
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setView",c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("取消")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setNegativeButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=env.text16("保存")?;
s[2]=env.alloc(c"app/kabewe/engine/DisplayFit$7")?;
s[3]=s[2].clone();
s[4]=local[2].clone();
s[5]=local[5].clone();
s[6]=local[1].clone();
s[7]=local[3].clone();
s[8]=local[0].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$7",c"<init>",c"(Landroid/content/SharedPreferences;[ZI[Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/Home;)V",Void,s[3].p(),&[s[4].0,s[5].0,s[6].0,s[7].0,s[8].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"create",c"()Lapp/kabewe/engine/Sheet;",Object,s[0].p(),&[])?;
local[15]=s[0].clone();
s[0]=local[13].clone();
s[1]=int(0);
s[2]=local[15].clone();
env.at(Object,s[0].p(),s[1].i(),Some(s[2].0))?;
s[0]=local[15].clone();
env.call(Virtual,c"app/kabewe/engine/Sheet",c"show",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit.targetFor(Lapp/kabewe/engine/Home;I)Lapp/kabewe/engine/DisplayFit$Target;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_targetFor__Lapp_kabewe_engine_Home_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[1] = int(3);
                    if s[0].i() >= s[1].i() {
                        block = 6;
                        continue;
                    }
                    s[0] = bits(0);
                    return Ok(s[0].clone());
                }
                6 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    local[2] = s[0].clone();
                    s[0] = bits(0);
                    local[3] = s[0].clone();
                    s[0] = bits(0);
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    local[5] = s[0].clone();
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 52;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[5].clone();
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
                        block = 52;
                        continue;
                    }
                    s[0] = local[2].clone();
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
                    s[1] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"get", c"(I)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 52;
                        continue;
                    }
                    s[0] = local[2].clone();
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
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"clone", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/util/BitSet")?;
                    local[3] = s[0].clone();
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("画册「")?;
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
                    s[2] = local[5].clone();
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
                    s[1] = env.text16("」")?;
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
                    local[4] = s[0].clone();
                    block = 52;
                }
                52 => {
                    s[0] = local[3].clone();
                    if s[0].p() != 0 {
                        block = 93;
                        continue;
                    }
                    s[0] = local[2].clone();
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
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 93;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[6].clone();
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
                        block = 93;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[6].clone();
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
                        block = 93;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[6].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Library",
                        c"members",
                        c"(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/util/BitSet;",
                        Object,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"clone", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/util/BitSet")?;
                    local[3] = s[0].clone();
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("画册「")?;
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
                    s[2] = local[6].clone();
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
                    s[1] = env.text16("」")?;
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
                    local[4] = s[0].clone();
                    block = 93;
                }
                93 => {
                    s[0] = local[3].clone();
                    if s[0].p() != 0 {
                        block = 102;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    s[0] = env.text16("全部壁纸")?;
                    local[4] = s[0].clone();
                    block = 102;
                }
                102 => {
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"clone", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/util/BitSet")?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = int(0);
                    s[2] = int(3);
                    env.call(Virtual, c"java/util/BitSet", c"clear", c"(II)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 116;
                        continue;
                    }
                    s[0] = bits(0);
                    return Ok(s[0].clone());
                }
                116 => {
                    s[0] = env.alloc(c"app/kabewe/engine/DisplayFit$Target")?;
                    s[1] = s[0].clone();
                    s[2] = local[3].clone();
                    s[3] = local[4].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$Target",
                        c"<init>",
                        c"(Ljava/util/BitSet;Ljava/lang/String;)V",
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
// DisplayFit.showPresetPicker(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_showPresetPicker__Lapp_kabewe_engine_Home_2Landroid_content_SharedPreferences_2_3Lapp_kabewe_engine_DisplayFit_2_3I_3ZLapp_kabewe_engine_DisplayFit_00024Preview_2Ljava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;11]=core::array::from_fn(|_|bits(0));let mut s:[V;14]=core::array::from_fn(|_|bits(0));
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
s[0]=env.call(Static,c"app/kabewe/engine/Ui",c"card",c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",Object,0,&[s[0].0])?;
local[7]=s[0].clone();
s[0]=int(1);
s[0]=env.array(Object,s[0].i(),Some(c"app/kabewe/engine/Sheet"))?;
local[8]=s[0].clone();
s[0]=local[1].clone();
s[0]=env.call(Static,c"app/kabewe/engine/FitPresets",c"all",c"(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;",Object,0,&[s[0].0])?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"iterator",c"()Ljava/util/Iterator;",Object,s[0].p(),&[])?;
local[9]=s[0].clone();
block=11;
},
11=>{
s[0]=local[9].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"hasNext",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=37;continue;}
s[0]=local[9].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"next",c"()Ljava/lang/Object;",Object,s[0].p(),&[])?;
env.cast(s[0].p(),c"app/kabewe/engine/FitPresets$Entry")?;
local[10]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[7].clone();
s[2]=local[10].clone();
s[2]=env.field(false,c"app/kabewe/engine/FitPresets$Entry",c"name",c"Ljava/lang/String;",Object,s[2].p(),None)?;
s[3]=int(0);
s[4]=env.alloc(c"app/kabewe/engine/DisplayFit$8")?;
s[5]=s[4].clone();
s[6]=local[2].clone();
s[7]=local[3].clone();
s[8]=local[10].clone();
s[9]=local[4].clone();
s[10]=local[5].clone();
s[11]=local[6].clone();
s[12]=local[8].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$8",c"<init>",c"([Lapp/kabewe/engine/DisplayFit;[ILapp/kabewe/engine/FitPresets$Entry;[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;[Lapp/kabewe/engine/Sheet;)V",Void,s[5].p(),&[s[6].0,s[7].0,s[8].0,s[9].0,s[10].0,s[11].0,s[12].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
block=11;continue;
},
37=>{
s[0]=local[1].clone();
s[0]=env.call(Static,c"app/kabewe/engine/FitPresets",c"custom",c"(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;",Object,0,&[s[0].0])?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()!=0{block=59;continue;}
s[0]=local[0].clone();
s[1]=local[7].clone();
s[2]=env.text16("管理自定义预设…")?;
s[3]=int(0);
s[4]=env.alloc(c"app/kabewe/engine/DisplayFit$9")?;
s[5]=s[4].clone();
s[6]=local[0].clone();
s[7]=local[1].clone();
s[8]=local[2].clone();
s[9]=local[3].clone();
s[10]=local[4].clone();
s[11]=local[5].clone();
s[12]=local[6].clone();
s[13]=local[8].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$9",c"<init>",c"(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;[Lapp/kabewe/engine/Sheet;)V",Void,s[5].p(),&[s[6].0,s[7].0,s[8].0,s[9].0,s[10].0,s[11].0,s[12].0,s[13].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
block=59;
},
59=>{
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("预设样式 · ")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[3].clone();
s[3]=int(0);
s[2]=env.at(Int,s[2].p(),s[3].i(),None)?;
s[3]=int(1);
if s[2].i()!=s[3].i(){block=76;continue;}
s[2]=env.text16("横屏")?;
block=78;continue;
},
76=>{
s[2]=env.text16("竖屏")?;
block=78;
},
78=>{
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setView",c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("关闭")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"create",c"()Lapp/kabewe/engine/Sheet;",Object,s[0].p(),&[])?;
local[9]=s[0].clone();
s[0]=local[8].clone();
s[1]=int(0);
s[2]=local[9].clone();
env.at(Object,s[0].p(),s[1].i(),Some(s[2].0))?;
s[0]=local[9].clone();
env.call(Virtual,c"app/kabewe/engine/Sheet",c"show",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit.showManagePresets(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;[Lapp/kabewe/engine/Sheet;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_showManagePresets__Lapp_kabewe_engine_Home_2Landroid_content_SharedPreferences_2_3Lapp_kabewe_engine_DisplayFit_2_3I_3ZLapp_kabewe_engine_DisplayFit_00024Preview_2Ljava_lang_Runnable_2_3Lapp_kabewe_engine_Sheet_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;12]=core::array::from_fn(|_|bits(0));let mut s:[V;16]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
local[4]=bits(a4 as u64);
local[5]=bits(a5 as u64);
local[6]=bits(a6 as u64);
local[7]=bits(a7 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Ui",c"card",c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",Object,0,&[s[0].0])?;
local[8]=s[0].clone();
s[0]=int(1);
s[0]=env.array(Object,s[0].i(),Some(c"app/kabewe/engine/Sheet"))?;
local[9]=s[0].clone();
s[0]=local[1].clone();
s[0]=env.call(Static,c"app/kabewe/engine/FitPresets",c"custom",c"(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;",Object,0,&[s[0].0])?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"iterator",c"()Ljava/util/Iterator;",Object,s[0].p(),&[])?;
local[10]=s[0].clone();
block=11;
},
11=>{
s[0]=local[10].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"hasNext",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=47;continue;}
s[0]=local[10].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"next",c"()Ljava/lang/Object;",Object,s[0].p(),&[])?;
env.cast(s[0].p(),c"app/kabewe/engine/FitPresets$Entry")?;
local[11]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[8].clone();
s[2]=env.alloc(c"java/lang/StringBuilder")?;
s[3]=s[2].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[3]=env.text16("删除 · ")?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[3]=local[11].clone();
s[3]=env.field(false,c"app/kabewe/engine/FitPresets$Entry",c"name",c"Ljava/lang/String;",Object,s[3].p(),None)?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[2].p(),&[])?;
s[3]=int(0);
s[4]=env.alloc(c"app/kabewe/engine/DisplayFit$10")?;
s[5]=s[4].clone();
s[6]=local[1].clone();
s[7]=local[11].clone();
s[8]=local[9].clone();
s[9]=local[7].clone();
s[10]=local[0].clone();
s[11]=local[2].clone();
s[12]=local[3].clone();
s[13]=local[4].clone();
s[14]=local[5].clone();
s[15]=local[6].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$10",c"<init>",c"(Landroid/content/SharedPreferences;Lapp/kabewe/engine/FitPresets$Entry;[Lapp/kabewe/engine/Sheet;[Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;)V",Void,s[5].p(),&[s[6].0,s[7].0,s[8].0,s[9].0,s[10].0,s[11].0,s[12].0,s[13].0,s[14].0,s[15].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
block=11;continue;
},
47=>{
s[0]=local[0].clone();
s[1]=local[8].clone();
s[2]=local[0].clone();
s[3]=env.text16("内置预设不能删除；自定义预设删除后不可恢复。")?;
s[4]=int(13);
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[5].p(),None)?;
s[2]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=env.text16("管理自定义预设")?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[8].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setView",c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("关闭")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"create",c"()Lapp/kabewe/engine/Sheet;",Object,s[0].p(),&[])?;
local[10]=s[0].clone();
s[0]=local[9].clone();
s[1]=int(0);
s[2]=local[10].clone();
env.at(Object,s[0].p(),s[1].i(),Some(s[2].0))?;
s[0]=local[10].clone();
env.call(Virtual,c"app/kabewe/engine/Sheet",c"show",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit.savePreset(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;Lapp/kabewe/engine/DisplayFit;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_savePreset__Lapp_kabewe_engine_Home_2Landroid_content_SharedPreferences_2Lapp_kabewe_engine_DisplayFit_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;7]=core::array::from_fn(|_|bits(0));let mut s:[V;9]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[1]=int(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"box",c"(Z)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[3]=s[0].clone();
s[0]=env.alloc(c"android/widget/EditText")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"android/widget/EditText",c"<init>",c"(Landroid/content/Context;)V",Void,s[1].p(),&[s[2].0])?;
local[4]=s[0].clone();
s[0]=local[4].clone();
s[1]=int(1);
env.call(Virtual,c"android/widget/EditText",c"setSingleLine",c"(Z)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[4].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Theme",c"textPrimary",c"I",Int,s[1].p(),None)?;
env.call(Virtual,c"android/widget/EditText",c"setTextColor",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[4].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[1].p(),None)?;
env.call(Virtual,c"android/widget/EditText",c"setHintTextColor",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[4].clone();
s[1]=env.text16("预设名称（1-24 字）")?;
env.call(Virtual,c"android/widget/EditText",c"setHint",c"(Ljava/lang/CharSequence;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[0].clone();
s[1]=local[3].clone();
s[2]=local[4].clone();
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[1]=env.text16("")?;
s[2]=int(13);
s[3]=local[0].clone();
s[3]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[3].p(),None)?;
s[3]=env.field(false,c"app/kabewe/engine/Theme",c"danger",c"I",Int,s[3].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
local[5]=s[0].clone();
s[0]=local[5].clone();
s[1]=int(8);
env.call(Virtual,c"android/widget/TextView",c"setVisibility",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[0].clone();
s[1]=local[3].clone();
s[2]=local[5].clone();
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=env.text16("保存为预设")?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[3].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setView",c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("取消")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setNegativeButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=env.text16("保存")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"create",c"()Lapp/kabewe/engine/Sheet;",Object,s[0].p(),&[])?;
local[6]=s[0].clone();
s[0]=local[6].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet",c"primary",c"()Landroid/widget/TextView;",Object,s[0].p(),&[])?;
s[1]=env.alloc(c"app/kabewe/engine/DisplayFit$11")?;
s[2]=s[1].clone();
s[3]=local[4].clone();
s[4]=local[1].clone();
s[5]=local[5].clone();
s[6]=local[2].clone();
s[7]=local[6].clone();
s[8]=local[0].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$11",c"<init>",c"(Landroid/widget/EditText;Landroid/content/SharedPreferences;Landroid/widget/TextView;Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)V",Void,s[2].p(),&[s[3].0,s[4].0,s[5].0,s[6].0,s[7].0,s[8].0])?;
env.call(Virtual,c"android/widget/TextView",c"setOnClickListener",c"(Landroid/view/View$OnClickListener;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[6].clone();
env.call(Virtual,c"app/kabewe/engine/Sheet",c"show",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit.legacyEdit(Lapp/kabewe/engine/Home;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_legacyEdit__Lapp_kabewe_engine_Home_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;8]=core::array::from_fn(|_|bits(0));let mut s:[V;8]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Home",c"core",c"Lapp/kabewe/engine/Core;",Object,s[0].p(),None)?;
s[0]=env.field(false,c"app/kabewe/engine/Core",c"p",c"Landroid/content/SharedPreferences;",Object,s[0].p(),None)?;
local[3]=s[0].clone();
s[0]=local[1].clone();
if s[0].i()>=0{block=21;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Home",c"core",c"Lapp/kabewe/engine/Core;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"current",c"()I",Int,s[0].p(),&[])?;
local[2]=s[0].clone();
s[0]=local[2].clone();
s[1]=int(3);
if s[0].i()>=s[1].i(){block=24;continue;}
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Home",c"core",c"Lapp/kabewe/engine/Core;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"all",c"()Ljava/util/BitSet;",Object,s[0].p(),&[])?;
s[1]=int(3);
s[0]=env.call(Virtual,c"java/util/BitSet",c"nextSetBit",c"(I)I",Int,s[0].p(),&[s[1].0])?;
local[2]=s[0].clone();
block=24;continue;
},
21=>{
s[0]=local[1].clone();
local[2]=s[0].clone();
block=24;
},
24=>{
s[0]=env.alloc(c"app/kabewe/engine/DisplayFit")?;
s[1]=s[0].clone();
s[2]=local[3].clone();
s[3]=local[1].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit",c"<init>",c"(Landroid/content/SharedPreferences;I)V",Void,s[1].p(),&[s[2].0,s[3].0])?;
local[4]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.call(Static,c"app/kabewe/engine/Ui",c"card",c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",Object,0,&[s[0].0])?;
local[5]=s[0].clone();
s[0]=env.alloc(c"app/kabewe/engine/DisplayFit$Preview")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/DisplayFit$Preview",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
local[6]=s[0].clone();
s[0]=local[6].clone();
s[1]=local[4].clone();
env.field(false,c"app/kabewe/engine/DisplayFit$Preview",c"fit",c"Lapp/kabewe/engine/DisplayFit;",Object,s[0].p(),Some(s[1].0))?;
s[0]=local[2].clone();
s[1]=int(3);
if s[0].i()<s[1].i(){block=55;continue;}
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=local[6].clone();
s[3]=int(180);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[1]=local[6].clone();
s[2]=local[2].clone();
s[3]=int(0);
env.call(Virtual,c"app/kabewe/engine/Home",c"bind",c"(Landroid/widget/ImageView;IZ)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
block=55;
},
55=>{
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=local[0].clone();
s[3]=env.text16("镜像柔化只在横屏填充留白，原图比例不变；竖屏使用柔化背景。完整显示可关闭滑动。缩放超过 100% 可能裁边。")?;
s[4]=int(13);
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[5].p(),None)?;
s[2]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[3]=int(-2);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=env.field(true,c"app/kabewe/engine/DisplayFit",c"modes",c"[Ljava/lang/String;",Object,0,None)?;
s[3]=local[4].clone();
s[3]=env.field(false,c"app/kabewe/engine/DisplayFit",c"mode",c"I",Int,s[3].p(),None)?;
s[4]=local[4].clone();
s[5]=local[6].clone();
s[4]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"bind0",c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;)Lapp/kabewe/engine/DisplayFit$Change;",Object,0,&[s[4].0,s[5].0])?;
env.call(Static,c"app/kabewe/engine/DisplayFit",c"options",c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;[Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=env.field(true,c"app/kabewe/engine/DisplayFit",c"colors",c"[Ljava/lang/String;",Object,0,None)?;
s[3]=local[4].clone();
s[3]=env.field(false,c"app/kabewe/engine/DisplayFit",c"background",c"I",Int,s[3].p(),None)?;
s[4]=local[4].clone();
s[5]=local[6].clone();
s[4]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"bind1",c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;)Lapp/kabewe/engine/DisplayFit$Change;",Object,0,&[s[4].0,s[5].0])?;
env.call(Static,c"app/kabewe/engine/DisplayFit",c"options",c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;[Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=local[1].clone();
if s[0].i()<0{block=120;continue;}
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=env.text16("缩放")?;
s[3]=int(50);
s[4]=int(250);
s[5]=local[4].clone();
s[5]=env.field(false,c"app/kabewe/engine/DisplayFit",c"zoom",c"I",Int,s[5].p(),None)?;
s[6]=local[4].clone();
s[7]=local[6].clone();
s[6]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"bind2",c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;)Lapp/kabewe/engine/DisplayFit$Change;",Object,0,&[s[6].0,s[7].0])?;
env.call(Static,c"app/kabewe/engine/DisplayFit",c"slider",c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Ljava/lang/String;IIILapp/kabewe/engine/DisplayFit$Change;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0,s[6].0])?;
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=env.text16("左右")?;
s[3]=int(-100);
s[4]=int(100);
s[5]=local[4].clone();
s[5]=env.field(false,c"app/kabewe/engine/DisplayFit",c"x",c"I",Int,s[5].p(),None)?;
s[6]=local[4].clone();
s[7]=local[6].clone();
s[6]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"bind3",c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;)Lapp/kabewe/engine/DisplayFit$Change;",Object,0,&[s[6].0,s[7].0])?;
env.call(Static,c"app/kabewe/engine/DisplayFit",c"slider",c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Ljava/lang/String;IIILapp/kabewe/engine/DisplayFit$Change;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0,s[6].0])?;
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=env.text16("上下")?;
s[3]=int(-100);
s[4]=int(100);
s[5]=local[4].clone();
s[5]=env.field(false,c"app/kabewe/engine/DisplayFit",c"y",c"I",Int,s[5].p(),None)?;
s[6]=local[4].clone();
s[7]=local[6].clone();
s[6]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"bind4",c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;)Lapp/kabewe/engine/DisplayFit$Change;",Object,0,&[s[6].0,s[7].0])?;
env.call(Static,c"app/kabewe/engine/DisplayFit",c"slider",c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Ljava/lang/String;IIILapp/kabewe/engine/DisplayFit$Change;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0,s[6].0])?;
block=120;
},
120=>{
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=local[1].clone();
if s[1].i()>=0{block=129;continue;}
s[1]=env.text16("默认壁纸显示")?;
block=131;continue;
},
129=>{
s[1]=env.text16("调整这张壁纸")?;
block=131;
},
131=>{
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[5].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setView",c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("取消")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setNegativeButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=env.text16("保存")?;
s[2]=local[3].clone();
s[3]=local[1].clone();
s[4]=local[4].clone();
s[5]=local[0].clone();
s[2]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"bind5",c"(Landroid/content/SharedPreferences;ILapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/Home;)Landroid/content/DialogInterface$OnClickListener;",Object,0,&[s[2].0,s[3].0,s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"create",c"()Lapp/kabewe/engine/Sheet;",Object,s[0].p(),&[])?;
local[7]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[5].clone();
s[2]=local[1].clone();
if s[2].i()>=0{block=153;continue;}
s[2]=env.text16("恢复默认适配")?;
block=155;continue;
},
153=>{
s[2]=env.text16("恢复跟随全局")?;
block=155;
},
155=>{
s[3]=int(0);
s[4]=local[3].clone();
s[5]=local[1].clone();
s[6]=local[7].clone();
s[7]=local[0].clone();
s[4]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"bind6",c"(Landroid/content/SharedPreferences;ILapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",Object,0,&[s[4].0,s[5].0,s[6].0,s[7].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"button",c"(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0])?;
s[0]=bits(0);
s[0]=local[7].clone();
env.call(Virtual,c"app/kabewe/engine/Sheet",c"show",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit.editAction0(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_editAction0__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"mode", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.editAction1(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_editAction1__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"background", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.editAction2(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_editAction2__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"zoom", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.editAction3(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_editAction3__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"x", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.editAction4(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_editAction4__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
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
                    s[1] = local[2].clone();
                    env.field(false, c"app/kabewe/engine/DisplayFit", c"y", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Preview", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.editAction5(Landroid/content/SharedPreferences;ILapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/Home;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_editAction5__Landroid_content_SharedPreferences_2ILapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_Home_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        local[4] = bits(a4 as u64);
        local[5] = bits(a5 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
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
                    s[1] = local[1].clone();
                    s[1] = env.call(Static, c"app/kabewe/engine/DisplayFit", c"key", c"(I)Ljava/lang/String;", Object, 0, &[s[1].0])?;
                    s[2] = local[2].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/DisplayFit", c"encode", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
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
                    s[0] = local[3].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.editAction6(Landroid/content/SharedPreferences;ILapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_editAction6__Landroid_content_SharedPreferences_2ILapp_kabewe_engine_Sheet_2Lapp_kabewe_engine_Home_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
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
                    s[1] = local[1].clone();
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
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[3].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.options(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;[Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_options__Lapp_kabewe_engine_Home_2Landroid_widget_LinearLayout_2_3Ljava_lang_String_2ILapp_kabewe_engine_DisplayFit_00024Change_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: i32,
    a4: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;8]=core::array::from_fn(|_|bits(0));let mut s:[V;8]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
local[4]=bits(a4 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[1]=local[1].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[5]=s[0].clone();
s[0]=int(1);
s[0]=env.array(Object,s[0].i(),Some(c"java/lang/Runnable"))?;
local[6]=s[0].clone();
s[0]=int(1);
s[0]=env.array(Int,s[0].i(),None)?;
s[1]=s[0].clone();
s[2]=int(0);
s[3]=local[3].clone();
env.at(Int,s[1].p(),s[2].i(),Some(s[3].0))?;
local[7]=s[0].clone();
s[0]=local[6].clone();
s[1]=int(0);
s[2]=local[5].clone();
s[3]=local[2].clone();
s[4]=local[0].clone();
s[5]=local[7].clone();
s[6]=local[4].clone();
s[7]=local[6].clone();
s[2]=env.call(Static,c"app/kabewe/engine/DisplayFit",c"bind7",c"(Landroid/widget/LinearLayout;[Ljava/lang/String;Lapp/kabewe/engine/Home;[ILapp/kabewe/engine/DisplayFit$Change;[Ljava/lang/Runnable;)Ljava/lang/Runnable;",Object,0,&[s[2].0,s[3].0,s[4].0,s[5].0,s[6].0,s[7].0])?;
env.at(Object,s[0].p(),s[1].i(),Some(s[2].0))?;
s[0]=local[6].clone();
s[1]=int(0);
s[0]=env.at(Object,s[0].p(),s[1].i(),None)?;
env.call(Virtual,c"java/lang/Runnable",c"run",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit.optionsAction8(Landroid/widget/LinearLayout;[Ljava/lang/String;Lapp/kabewe/engine/Home;[ILapp/kabewe/engine/DisplayFit$Change;[Ljava/lang/Runnable;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_optionsAction8__Landroid_widget_LinearLayout_2_3Ljava_lang_String_2Lapp_kabewe_engine_Home_2_3ILapp_kabewe_engine_DisplayFit_00024Change_2_3Ljava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        local[4] = bits(a4 as u64);
        local[5] = bits(a5 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"android/widget/LinearLayout", c"removeAllViews", c"()V", Void, s[0].p(), &[])?;
                    s[0] = int(0);
                    local[6] = s[0].clone();
                    block = 5;
                }
                5 => {
                    s[0] = local[6].clone();
                    s[1] = local[1].clone();
                    s[1] = env.length(s[1].p())?;
                    if s[0].i() >= s[1].i() {
                        block = 36;
                        continue;
                    }
                    s[0] = local[6].clone();
                    local[7] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[3] = local[6].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[3] = local[3].clone();
                    s[4] = int(0);
                    s[3] = env.at(Int, s[3].p(), s[4].i(), None)?;
                    s[4] = local[6].clone();
                    if s[3].i() != s[4].i() {
                        block = 24;
                        continue;
                    }
                    s[3] = int(1);
                    block = 26;
                    continue;
                }
                24 => {
                    s[3] = int(0);
                    block = 26;
                }
                26 => {
                    s[4] = local[3].clone();
                    s[5] = local[7].clone();
                    s[6] = local[4].clone();
                    s[7] = local[5].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"bind8",
                        c"([IILapp/kabewe/engine/DisplayFit$Change;[Ljava/lang/Runnable;)Ljava/lang/Runnable;",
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
                    local[6] = int(local[6].i().wrapping_add(1));
                    block = 5;
                    continue;
                }
                36 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.optionsAction7([IILapp/kabewe/engine/DisplayFit$Change;[Ljava/lang/Runnable;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_optionsAction7___3IILapp_kabewe_engine_DisplayFit_00024Change_2_3Ljava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[2] = local[1].clone();
                    env.at(Int, s[0].p(), s[1].i(), Some(s[2].0))?;
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/DisplayFit$Change", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[3].clone();
                    s[1] = int(0);
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    env.call(Virtual, c"java/lang/Runnable", c"run", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// DisplayFit.slider(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Ljava/lang/String;IIILapp/kabewe/engine/DisplayFit$Change;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_slider__Lapp_kabewe_engine_Home_2Landroid_widget_LinearLayout_2Ljava_lang_String_2IIILapp_kabewe_engine_DisplayFit_00024Change_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        local[3] = bits(a3 as u64);
        local[4] = bits(a4 as u64);
        local[5] = bits(a5 as u64);
        local[6] = bits(a6 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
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
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = local[2].clone();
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
                    s[2] = local[5].clone();
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16("%")?;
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
                    s[2] = int(13);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[3].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[8] = s[0].clone();
                    s[0] = local[7].clone();
                    s[1] = local[8].clone();
                    s[2] = local[0].clone();
                    s[3] = int(108);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[4] = int(42);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"addView",
                        c"(Landroid/view/View;II)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = env.alloc(c"android/widget/SeekBar")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"android/widget/SeekBar", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[9] = s[0].clone();
                    s[0] = local[9].clone();
                    s[1] = local[4].clone();
                    s[2] = local[3].clone();
                    s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                    env.call(Virtual, c"android/widget/SeekBar", c"setMax", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[9].clone();
                    s[1] = local[5].clone();
                    s[2] = local[3].clone();
                    s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                    env.call(Virtual, c"android/widget/SeekBar", c"setProgress", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[9].clone();
                    s[1] = local[2].clone();
                    env.call(
                        Virtual,
                        c"android/widget/SeekBar",
                        c"setContentDescription",
                        c"(Ljava/lang/CharSequence;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[9].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/DisplayFit$SliderListener")?;
                    s[2] = s[1].clone();
                    s[3] = local[8].clone();
                    s[4] = local[2].clone();
                    s[5] = local[3].clone();
                    s[6] = local[6].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$SliderListener",
                        c"<init>",
                        c"(Landroid/widget/TextView;Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0, s[6].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/SeekBar",
                        c"setOnSeekBarChangeListener",
                        c"(Landroid/widget/SeekBar$OnSeekBarChangeListener;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[7].clone();
                    s[2] = local[9].clone();
                    s[3] = int(42);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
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
// DisplayFit.lambda$optionsAction8$8([IILapp/kabewe/engine/DisplayFit$Change;[Ljava/lang/Runnable;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024optionsAction8_000248___3IILapp_kabewe_engine_DisplayFit_00024Change_2_3Ljava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
) -> () {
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
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"optionsAction7",
                        c"([IILapp/kabewe/engine/DisplayFit$Change;[Ljava/lang/Runnable;)V",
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
// DisplayFit.lambda$options$7(Landroid/widget/LinearLayout;[Ljava/lang/String;Lapp/kabewe/engine/Home;[ILapp/kabewe/engine/DisplayFit$Change;[Ljava/lang/Runnable;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024options_000247__Landroid_widget_LinearLayout_2_3Ljava_lang_String_2Lapp_kabewe_engine_Home_2_3ILapp_kabewe_engine_DisplayFit_00024Change_2_3Ljava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;6]=core::array::from_fn(|_|bits(0));let mut s:[V;6]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
local[4]=bits(a4 as u64);
local[5]=bits(a5 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[1]=local[1].clone();
s[2]=local[2].clone();
s[3]=local[3].clone();
s[4]=local[4].clone();
s[5]=local[5].clone();
env.call(Static,c"app/kabewe/engine/DisplayFit",c"optionsAction8",c"(Landroid/widget/LinearLayout;[Ljava/lang/String;Lapp/kabewe/engine/Home;[ILapp/kabewe/engine/DisplayFit$Change;[Ljava/lang/Runnable;)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit.lambda$legacyEdit$6(Landroid/content/SharedPreferences;ILapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024legacyEdit_000246__Landroid_content_SharedPreferences_2ILapp_kabewe_engine_Sheet_2Lapp_kabewe_engine_Home_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
) -> () {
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
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/DisplayFit",
                        c"editAction6",
                        c"(Landroid/content/SharedPreferences;ILapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Home;)V",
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
// DisplayFit.lambda$legacyEdit$5(Landroid/content/SharedPreferences;ILapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/Home;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024legacyEdit_000245__Landroid_content_SharedPreferences_2ILapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_Home_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: i32,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;6]=core::array::from_fn(|_|bits(0));let mut s:[V;6]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
local[3]=bits(a3 as u64);
local[4]=bits(a4 as u64);
local[5]=bits(a5 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=local[0].clone();
s[1]=local[1].clone();
s[2]=local[2].clone();
s[3]=local[3].clone();
s[4]=local[4].clone();
s[5]=local[5].clone();
env.call(Static,c"app/kabewe/engine/DisplayFit",c"editAction5",c"(Landroid/content/SharedPreferences;ILapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/Home;Landroid/content/DialogInterface;I)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0,s[4].0,s[5].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// DisplayFit.lambda$legacyEdit$4(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024legacyEdit_000244__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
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
                        c"app/kabewe/engine/DisplayFit",
                        c"editAction4",
                        c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V",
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
// DisplayFit.lambda$legacyEdit$3(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024legacyEdit_000243__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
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
                        c"app/kabewe/engine/DisplayFit",
                        c"editAction3",
                        c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V",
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
// DisplayFit.lambda$legacyEdit$2(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024legacyEdit_000242__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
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
                        c"app/kabewe/engine/DisplayFit",
                        c"editAction2",
                        c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V",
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
// DisplayFit.lambda$legacyEdit$1(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024legacyEdit_000241__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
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
                        c"app/kabewe/engine/DisplayFit",
                        c"editAction1",
                        c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V",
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
// DisplayFit.lambda$legacyEdit$0(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_lambda_00024legacyEdit_000240__Lapp_kabewe_engine_DisplayFit_2Lapp_kabewe_engine_DisplayFit_00024Preview_2I(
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
                        c"app/kabewe/engine/DisplayFit",
                        c"editAction0",
                        c"(Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/DisplayFit$Preview;I)V",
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
// DisplayFit.rustStatic()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_DisplayFit_rustStatic__(env: Env, this: usize) -> () {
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
                    s[3] = env.text16("自动适配")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("完整显示")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("铺满屏幕")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/DisplayFit", c"modes", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = int(5);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("取色渐变")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("深色")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("纯黑")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("镜像柔化")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(4);
                    s[3] = env.text16("亚克力")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/DisplayFit", c"colors", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = env.alloc(c"android/util/LruCache")?;
                    s[1] = s[0].clone();
                    s[2] = int(8);
                    env.call(Special, c"android/util/LruCache", c"<init>", c"(I)V", Void, s[1].p(), &[s[2].0])?;
                    env.field(true, c"app/kabewe/engine/DisplayFit", c"soft", c"Landroid/util/LruCache;", Object, 0, Some(s[0].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
