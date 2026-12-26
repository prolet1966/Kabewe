use super::jni::{Kind::*, Mode::*, *};
// Home$1.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_000241_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home$1", c"this$0", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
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
                    s[1] = env.text16("orientFilter")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home$1", c"this$0", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[3] = env.text16("orientFilter")?;
                    s[4] = int(1);
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getBoolean",
                        c"(Ljava/lang/String;Z)Z",
                        Bool,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    if s[2].i() != 0 {
                        block = 17;
                        continue;
                    }
                    s[2] = int(1);
                    block = 19;
                    continue;
                }
                17 => {
                    s[2] = int(0);
                    block = 19;
                }
                19 => {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home$1", c"this$0", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home$1", c"this$0", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home$IntervalAdapter.getView(ILandroid/view/View;Landroid/view/ViewGroup;)Landroid/view/View;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024IntervalAdapter_getView__ILandroid_view_View_2Landroid_view_ViewGroup_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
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
                    s[0] = env.call(
                        Special,
                        c"android/widget/ArrayAdapter",
                        c"getView",
                        c"(ILandroid/view/View;Landroid/view/ViewGroup;)Landroid/view/View;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    env.cast(s[0].p(), c"android/widget/TextView")?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Home$IntervalAdapter",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/TextView", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Home$PlaylistEditor.rustInit(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Landroid/widget/TextView;Ljava/util/ArrayList;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PlaylistEditor_rustInit__Lapp_kabewe_engine_Home_2Landroid_widget_LinearLayout_2Landroid_widget_TextView_2Ljava_util_ArrayList_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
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
        let mut block = 5usize;
        loop {
            match block {
                5 => {
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"list",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"info",
                        c"Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[4].clone();
                    env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"draft",
                        c"Ljava/util/ArrayList;",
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
// Home$PlaylistEditor.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PlaylistEditor_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 20] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"list",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"android/widget/LinearLayout", c"removeAllViews", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"info",
                        c"Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        None,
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
                    s[2] =
                        env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"draft", c"Ljava/util/ArrayList;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[2].p(), &[])?;
                    s[1] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[1].p(), &[s[2].0])?;
                    s[2] = env.text16(" 张   ·   点按 ＋ 添加，箭头调整顺序")?;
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
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] =
                        env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"draft", c"Ljava/util/ArrayList;", Object, s[2].p(), None)?;
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"(Ljava/util/Collection;)V", Void, s[1].p(), &[s[2].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = int(0);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[5] = s[0].clone();
                    block = 36;
                }
                36 => {
                    s[0] = local[5].clone();
                    if s[0].i() < 0 {
                        block = 57;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[5].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() != 0 {
                        block = 49;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[5].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 49;
                }
                49 => {
                    s[0] = local[3].clone();
                    s[1] = local[5].clone();
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[5] = s[0].clone();
                    block = 36;
                    continue;
                }
                57 => {
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(30);
                    if s[0].i() <= s[1].i() {
                        block = 115;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"list",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[5].clone();
                    s[2] = env.text16("上一页")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"bind0",
                        c"(Lapp/kabewe/engine/Home$PlaylistEditor;)Ljava/lang/Runnable;",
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[5].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[3].p(), None)?;
                    s[4] = int(30);
                    if s[4].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[3] = bits(s[3].i().wrapping_div(s[4].i()) as u64);
                    s[4] = int(1);
                    s[3] = bits(s[3].i().wrapping_add(s[4].i()) as u64);
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[3] = env.text16(" / ")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = local[2].clone();
                    s[3] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[3].p(), &[])?;
                    s[4] = int(29);
                    s[3] = bits(s[3].i().wrapping_add(s[4].i()) as u64);
                    s[4] = int(30);
                    if s[4].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[3] = bits(s[3].i().wrapping_div(s[4].i()) as u64);
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"bind1",
                        c"(Lapp/kabewe/engine/Home$PlaylistEditor;)Ljava/lang/Runnable;",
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[5].clone();
                    s[2] = env.text16("下一页")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[2].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"bind2",
                        c"(Lapp/kabewe/engine/Home$PlaylistEditor;Ljava/util/ArrayList;)Ljava/lang/Runnable;",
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
                    block = 115;
                }
                115 => {
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[2].p(), None)?;
                    s[3] = int(30);
                    s[2] = bits(s[2].i().wrapping_add(s[3].i()) as u64);
                    s[3] = local[2].clone();
                    s[3] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[3].p(), &[])?;
                    s[2] = env.call(Static, c"java/lang/Math", c"min", c"(II)I", Int, 0, &[s[2].0, s[3].0])?;
                    s[0] =
                        env.call(Virtual, c"java/util/ArrayList", c"subList", c"(II)Ljava/util/List;", Object, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = env.call(Virtual, c"java/util/List", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[5] = s[0].clone();
                    block = 129;
                }
                129 => {
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 340;
                        continue;
                    }
                    s[0] = local[5].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    s[0] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[0].p(), &[])?;
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"draft", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"indexOf", c"(Ljava/lang/Object;)I", Int, s[0].p(), &[s[1].0])?;
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"list",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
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
                    s[0] = env.alloc(c"android/widget/ImageView")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    env.call(Special, c"android/widget/ImageView", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[9] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[9].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"roundImage", c"(Landroid/widget/ImageView;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[9].clone();
                    s[2] = local[6].clone();
                    s[3] = int(1);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"bind",
                        c"(Landroid/widget/ImageView;IZ)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[8].clone();
                    s[1] = local[9].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    s[3] = int(58);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[3] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[3].p(),
                        None,
                    )?;
                    s[4] = int(44);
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
                    s[0] = local[7].clone();
                    if s[0].i() >= 0 {
                        block = 181;
                        continue;
                    }
                    s[0] = env.text16("")?;
                    block = 194;
                    continue;
                }
                181 => {
                    s[0] = env.field(true, c"java/util/Locale", c"ROOT", c"Ljava/util/Locale;", Object, 0, None)?;
                    s[1] = env.text16("%02d   ")?;
                    s[2] = int(1);
                    s[2] = env.array(Object, s[2].i(), Some(c"java/lang/Object"))?;
                    s[3] = s[2].clone();
                    s[4] = int(0);
                    s[5] = local[7].clone();
                    s[6] = int(1);
                    s[5] = bits(s[5].i().wrapping_add(s[6].i()) as u64);
                    s[5] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[5].0])?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[0] = env.call(
                        Static,
                        c"java/lang/String",
                        c"format",
                        c"(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    block = 194;
                }
                194 => {
                    local[10] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    local[11] = s[0].clone();
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[10].clone();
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
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[6].clone();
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
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[12] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    local[13] = s[0].clone();
                    s[0] = local[11].clone();
                    s[1] = local[12].clone();
                    s[2] = int(13);
                    s[3] = local[7].clone();
                    if s[3].i() >= 0 {
                        block = 224;
                        continue;
                    }
                    s[3] = local[13].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[3].p(), None)?;
                    block = 227;
                    continue;
                }
                224 => {
                    s[3] = local[13].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[3].p(), None)?;
                    block = 227;
                }
                227 => {
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[14] = s[0].clone();
                    s[0] = local[14].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setSingleLine", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[14].clone();
                    s[1] =
                        env.field(true, c"android/text/TextUtils$TruncateAt", c"END", c"Landroid/text/TextUtils$TruncateAt;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setEllipsize",
                        c"(Landroid/text/TextUtils$TruncateAt;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[8].clone();
                    s[2] = local[14].clone();
                    s[3] = int(44);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = int(3);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(-1);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = int(1);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = local[4].clone();
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[15] = s[0].clone();
                    s[0] = local[4].clone();
                    local[16] = s[0].clone();
                    block = 258;
                }
                258 => {
                    s[0] = local[16].clone();
                    s[1] = int(3);
                    if s[0].i() >= s[1].i() {
                        block = 336;
                        continue;
                    }
                    s[0] = local[15].clone();
                    s[1] = local[16].clone();
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    local[17] = s[0].clone();
                    s[0] = local[17].clone();
                    if s[0].i() == 0 {
                        block = 281;
                        continue;
                    }
                    s[0] = local[7].clone();
                    if s[0].i() < 0 {
                        block = 333;
                        continue;
                    }
                    s[0] = local[7].clone();
                    s[1] = local[17].clone();
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    s[1] = s[0].clone();
                    local[1] = s[1].clone();
                    if s[0].i() < 0 {
                        block = 333;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"draft", c"Ljava/util/ArrayList;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[1].p(), &[])?;
                    if s[0].i() >= s[1].i() {
                        block = 333;
                        continue;
                    }
                    block = 281;
                }
                281 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[17].clone();
                    if s[1].i() != 0 {
                        block = 293;
                        continue;
                    }
                    s[1] = local[7].clone();
                    if s[1].i() >= 0 {
                        block = 290;
                        continue;
                    }
                    s[1] = env.text16("＋")?;
                    block = 300;
                    continue;
                }
                290 => {
                    s[1] = env.text16("−")?;
                    block = 300;
                    continue;
                }
                293 => {
                    s[1] = local[17].clone();
                    if s[1].i() >= 0 {
                        block = 298;
                        continue;
                    }
                    s[1] = env.text16("↑")?;
                    block = 300;
                    continue;
                }
                298 => {
                    s[1] = env.text16("↓")?;
                    block = 300;
                }
                300 => {
                    s[2] = int(20);
                    s[3] = local[0].clone();
                    s[3] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[3].p(),
                        None,
                    )?;
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[3].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[18] = s[0].clone();
                    s[0] = local[18].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[8].clone();
                    s[1] = local[18].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[2].p(),
                        None,
                    )?;
                    s[3] = int(42);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[3] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[3].p(),
                        None,
                    )?;
                    s[4] = int(46);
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
                    s[0] = local[0].clone();
                    s[0] =
                        env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"draft", c"Ljava/util/ArrayList;", Object, s[0].p(), None)?;
                    local[19] = s[0].clone();
                    s[0] = local[18].clone();
                    s[1] = local[0].clone();
                    s[2] = local[17].clone();
                    s[3] = local[19].clone();
                    s[4] = local[7].clone();
                    s[5] = local[6].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"bind3",
                        c"(Lapp/kabewe/engine/Home$PlaylistEditor;ILjava/util/ArrayList;II)Landroid/view/View$OnClickListener;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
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
                    block = 333;
                }
                333 => {
                    local[16] = int(local[16].i().wrapping_add(1));
                    block = 258;
                    continue;
                }
                336 => {
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    block = 129;
                    continue;
                }
                340 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home$PlaylistEditor.runAction0()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PlaylistEditor_runAction0__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[2].p(), None)?;
                    s[3] = int(30);
                    s[2] = bits(s[2].i().wrapping_sub(s[3].i()) as u64);
                    s[1] = env.call(Static, c"java/lang/Math", c"max", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home$PlaylistEditor", c"run", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home$PlaylistEditor.runAction1()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PlaylistEditor_runAction1__(env: Env, this: usize) -> () {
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
                    env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home$PlaylistEditor", c"run", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home$PlaylistEditor.runAction2(Ljava/util/ArrayList;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PlaylistEditor_runAction2__Ljava_util_ArrayList_2(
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[0].p(), None)?;
                    s[1] = int(30);
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    s[1] = local[1].clone();
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[1].p(), &[])?;
                    if s[0].i() >= s[1].i() {
                        block = 14;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = s[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[1].p(), None)?;
                    s[2] = int(30);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    env.field(false, c"app/kabewe/engine/Home$PlaylistEditor", c"pos", c"I", Int, s[0].p(), Some(s[1].0))?;
                    block = 14;
                }
                14 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home$PlaylistEditor", c"run", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home$PlaylistEditor.runAction3(ILjava/util/ArrayList;IILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PlaylistEditor_runAction3__ILjava_util_ArrayList_2IILandroid_view_View_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: i32,
    a3: i32,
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
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[3].clone();
                    s[2] = local[1].clone();
                    s[3] = local[3].clone();
                    s[2] = bits(s[2].i().wrapping_add(s[3].i()) as u64);
                    env.call(Static, c"java/util/Collections", c"swap", c"(Ljava/util/List;II)V", Void, 0, &[s[0].0, s[1].0, s[2].0])?;
                    block = 24;
                    continue;
                }
                10 => {
                    s[0] = local[3].clone();
                    if s[0].i() >= 0 {
                        block = 19;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = local[4].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 24;
                    continue;
                }
                19 => {
                    s[0] = local[2].clone();
                    s[1] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"remove", c"(I)Ljava/lang/Object;", Object, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 24;
                }
                24 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home$PlaylistEditor", c"run", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home$PlaylistEditor.lambda$run$1(ILjava/util/ArrayList;IILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PlaylistEditor_lambda_00024run_000241__ILjava_util_ArrayList_2IILandroid_view_View_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: i32,
    a3: i32,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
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
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[5] = local[5].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"runAction3",
                        c"(ILjava/util/ArrayList;IILandroid/view/View;)V",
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
// Home$PlaylistEditor.lambda$run$0(Ljava/util/ArrayList;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PlaylistEditor_lambda_00024run_000240__Ljava_util_ArrayList_2(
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
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"runAction2",
                        c"(Ljava/util/ArrayList;)V",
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
// Home$PreviewClock.run()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_00024PreviewClock_run__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PreviewClock",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"hero", c"Landroid/widget/ImageView;", Object, s[0].p(), None)?;
                    if s[0].p() == 0 {
                        block = 19;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PreviewClock",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PreviewClock",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[0].p(), &[s[1].0])?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PreviewClock",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"displayed", c"I", Int, s[1].p(), None)?;
                    if s[0].i() == s[1].i() {
                        block = 19;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PreviewClock",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"preview", c"()V", Void, s[0].p(), &[])?;
                    block = 19;
                }
                19 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Home$PreviewClock",
                        c"this$0",
                        c"Lapp/kabewe/engine/Home;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"handler", c"Landroid/os/Handler;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[2] = bits(1000);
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
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.rustInit()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_rustInit__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = int(-1);
                    env.field(false, c"app/kabewe/engine/Home", c"displayed", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/os/Handler")?;
                    s[2] = s[1].clone();
                    s[3] = env.call(Static, c"android/os/Looper", c"getMainLooper", c"()Landroid/os/Looper;", Object, 0, &[])?;
                    env.call(Special, c"android/os/Handler", c"<init>", c"(Landroid/os/Looper;)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"handler", c"Landroid/os/Handler;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/Home$PreviewClock")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Home$PreviewClock",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Home", c"clock", c"Ljava/lang/Runnable;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/util/HashSet")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/util/HashSet", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/Home", c"sheets", c"Ljava/util/HashSet;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.dp(I)I
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_dp__I(env: Env, this: usize, a0: i32) -> i32 {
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
                    s[0] = float(s[0].i() as f32);
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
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
// Home.isLandscape()Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_isLandscape__(env: Env, this: usize) -> u8 {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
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
                    s[0] = env.field(false, c"android/content/res/Configuration", c"orientation", c"I", Int, s[0].p(), None)?;
                    s[1] = int(2);
                    if s[0].i() != s[1].i() {
                        block = 9;
                        continue;
                    }
                    s[0] = int(1);
                    block = 11;
                    continue;
                }
                9 => {
                    s[0] = int(0);
                    block = 11;
                }
                11 => {
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Home.box(Z)Landroid/widget/LinearLayout;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_box__Z(env: Env, this: usize, a0: u8) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/widget/LinearLayout")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"android/widget/LinearLayout", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[1].clone();
                    if s[1].i() != 0 {
                        block = 11;
                        continue;
                    }
                    s[1] = int(1);
                    block = 13;
                    continue;
                }
                11 => {
                    s[1] = int(0);
                    block = 13;
                }
                13 => {
                    env.call(Virtual, c"android/widget/LinearLayout", c"setOrientation", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    s[1] = int(16);
                    env.call(Virtual, c"android/widget/LinearLayout", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Home.add(Landroid/widget/LinearLayout;Landroid/view/View;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_add__Landroid_widget_LinearLayout_2Landroid_view_View_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"android/widget/LinearLayout", c"getOrientation", c"()I", Int, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 6;
                        continue;
                    }
                    s[0] = int(1);
                    block = 8;
                    continue;
                }
                6 => {
                    s[0] = int(0);
                    block = 8;
                }
                8 => {
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    if s[0].i() == 0 {
                        block = 14;
                        continue;
                    }
                    s[0] = int(0);
                    block = 16;
                    continue;
                }
                14 => {
                    s[0] = int(-1);
                    block = 16;
                }
                16 => {
                    local[5] = s[0].clone();
                    s[0] = local[3].clone();
                    if s[0].i() < 0 {
                        block = 24;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[3] = s[0].clone();
                    block = 24;
                }
                24 => {
                    s[0] = env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
                    s[1] = s[0].clone();
                    s[2] = local[5].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    if s[4].i() == 0 {
                        block = 33;
                        continue;
                    }
                    s[4] = float(1.0);
                    block = 35;
                    continue;
                }
                33 => {
                    s[4] = float(0.0);
                    block = 35;
                }
                35 => {
                    env.call(
                        Special,
                        c"android/widget/LinearLayout$LayoutParams",
                        c"<init>",
                        c"(IIF)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = local[0].clone();
                    s[2] = int(4);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[3] = int(4);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[4] = int(4);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[4] = local[0].clone();
                    s[5] = int(4);
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[4].p(), &[s[5].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout$LayoutParams",
                        c"setMargins",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[1].clone();
                    s[1] = local[2].clone();
                    s[2] = local[6].clone();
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
// Home.text(Ljava/lang/String;II)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_text__Ljava_lang_String_2II(env: Env, this: usize, a0: usize, a1: i32, a2: i32) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"android/widget/TextView")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"android/widget/TextView", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[1].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[2].clone();
                    s[1] = float(s[1].i() as f32);
                    env.call(Virtual, c"android/widget/TextView", c"setTextSize", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[3].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setTextColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = int(16);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[2] = int(6);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[4] = int(6);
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
                    s[0] = local[4].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Home.button(Landroid/widget/LinearLayout;Ljava/lang/String;ZLjava/lang/Runnable;)Landroid/widget/TextView;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_button__Landroid_widget_LinearLayout_2Ljava_lang_String_2ZLjava_lang_Runnable_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
    a3: usize,
) -> usize {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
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
                    s[1] = local[2].clone();
                    s[2] = local[3].clone();
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"button",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;Z)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    local[5] = s[0].clone();
                    s[0] = local[5].clone();
                    s[1] = local[0].clone();
                    s[2] = int(4);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[4] = int(4);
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
                    s[0] = local[5].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setSingleLine", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[5].clone();
                    s[1] = int(10);
                    s[2] = int(14);
                    s[3] = int(1);
                    s[4] = int(2);
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setAutoSizeTextTypeUniformWithConfiguration",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[5].clone();
                    s[1] = local[4].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind0",
                        c"(Ljava/lang/Runnable;)Landroid/view/View$OnClickListener;",
                        Object,
                        0,
                        &[s[1].0],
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
                    s[1] = local[1].clone();
                    s[2] = local[5].clone();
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
                    s[0] = local[5].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Home.row(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_row__Landroid_widget_LinearLayout_2(env: Env, this: usize, a0: usize) -> usize {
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
                    s[1] = int(1);
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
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
                    s[0] = local[2].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Home.section(Landroid/widget/LinearLayout;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_section__Landroid_widget_LinearLayout_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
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
                    s[1] = local[2].clone();
                    s[2] = int(15);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[3].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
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
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[3].clone();
                    s[3] = int(32);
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
// Home.onCreate(Landroid/os/Bundle;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_onCreate__Landroid_os_Bundle_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(Special, c"android/app/Activity", c"onCreate", c"(Landroid/os/Bundle;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/Core")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    env.call(Special, c"app/kabewe/engine/Core", c"<init>", c"(Landroid/content/Context;)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/Library")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    env.call(Special, c"app/kabewe/engine/Library", c"<init>", c"(Lapp/kabewe/engine/Home;)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"app/kabewe/engine/Discover")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    env.call(Special, c"app/kabewe/engine/Discover", c"<init>", c"(Lapp/kabewe/engine/Home;)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"discover", c"Lapp/kabewe/engine/Discover;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/widget/FrameLayout")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    env.call(Special, c"android/widget/FrameLayout", c"<init>", c"(Landroid/content/Context;)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"root", c"Landroid/widget/FrameLayout;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/widget/ScrollView")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    env.call(Special, c"android/widget/ScrollView", c"<init>", c"(Landroid/content/Context;)V", Void, s[2].p(), &[s[3].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"scroll", c"Landroid/widget/ScrollView;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"root", c"Landroid/widget/FrameLayout;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"scroll", c"Landroid/widget/ScrollView;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/FrameLayout", c"addView", c"(Landroid/view/View;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    if s[0].p() == 0 {
                        block = 65;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.text16("tab")?;
                    s[1] = env.call(Virtual, c"android/os/Bundle", c"getInt", c"(Ljava/lang/String;)I", Int, s[1].p(), &[s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = env.text16("stars")?;
                    s[1] = env.call(Virtual, c"android/os/Bundle", c"getBoolean", c"(Ljava/lang/String;)Z", Bool, s[1].p(), &[s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = env.text16("group")?;
                    s[3] = env.text16("")?;
                    s[1] = env.call(
                        Virtual,
                        c"android/os/Bundle",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = env.text16("search")?;
                    s[3] = env.text16("")?;
                    s[1] = env.call(
                        Virtual,
                        c"android/os/Bundle",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    block = 65;
                }
                65 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"root", c"Landroid/widget/FrameLayout;", Object, s[0].p(), None)?;
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind1",
                        c"()Landroid/view/View$OnApplyWindowInsetsListener;",
                        Object,
                        0,
                        &[],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/FrameLayout",
                        c"setOnApplyWindowInsetsListener",
                        c"(Landroid/view/View$OnApplyWindowInsetsListener;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[2] = int(0);
                    s[1] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[1].p(), &[s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"getResources",
                        c"()Landroid/content/res/Resources;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[1] = env.call(
                        Virtual,
                        c"android/content/res/Resources",
                        c"getConfiguration",
                        c"()Landroid/content/res/Configuration;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[1] = env.field(false, c"android/content/res/Configuration", c"screenWidthDp", c"I", Int, s[1].p(), None)?;
                    s[2] = int(850);
                    if s[1].i() <= s[2].i() {
                        block = 84;
                        continue;
                    }
                    s[1] = int(36);
                    block = 86;
                    continue;
                }
                84 => {
                    s[1] = int(10);
                    block = 86;
                }
                86 => {
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = local[0].clone();
                    s[3] = int(12);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[2].clone();
                    s[4] = local[0].clone();
                    s[5] = int(24);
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"scroll", c"Landroid/widget/ScrollView;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/ScrollView", c"addView", c"(Landroid/view/View;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"root", c"Landroid/widget/FrameLayout;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"setContentView", c"(Landroid/view/View;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.onCreateAction1(Landroid/view/View;Landroid/view/WindowInsets;)Landroid/view/WindowInsets;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_onCreateAction1__Landroid_view_View_2Landroid_view_WindowInsets_2(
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
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[2] = local[1].clone();
                    s[2] = env.call(Virtual, c"android/view/WindowInsets", c"getSystemWindowInsetTop", c"()I", Int, s[2].p(), &[])?;
                    s[3] = int(0);
                    s[4] = local[1].clone();
                    s[4] = env.call(Virtual, c"android/view/WindowInsets", c"getSystemWindowInsetBottom", c"()I", Int, s[4].p(), &[])?;
                    env.call(Virtual, c"android/view/View", c"setPadding", c"(IIII)V", Void, s[0].p(), &[s[1].0, s[2].0, s[3].0, s[4].0])?;
                    s[0] = local[1].clone();
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as usize
}
// Home.onResume()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_onResume__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Special, c"android/app/Activity", c"onResume", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"clock", c"Ljava/lang/Runnable;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"java/lang/Runnable", c"run", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.onPause()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_onPause__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"handler", c"Landroid/os/Handler;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"clock", c"Ljava/lang/Runnable;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"android/os/Handler", c"removeCallbacks", c"(Ljava/lang/Runnable;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    env.call(Special, c"android/app/Activity", c"onPause", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.intervalDialog()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_intervalDialog__(env: Env, this: usize) -> () {
    let result=env.finish((||->R{
let mut local:[V;10]=core::array::from_fn(|_|bits(0));let mut s:[V;10]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=int(0);
local[1]=s[0].clone();
s[0]=local[0].clone();
s[1]=int(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"box",c"(Z)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[2]=s[0].clone();
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Home",c"core",c"Lapp/kabewe/engine/Core;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Core",c"customMs",c"()J",Long,s[0].p(),&[])?;
s[1]=bits(1000);
if s[1].l()==0{return Err(env.fail(c"java/lang/ArithmeticException"))}
s[0]=bits(s[0].l().wrapping_div(s[1].l()) as u64);
local[3]=s[0].clone();
s[0]=env.alloc(c"android/widget/EditText")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"android/widget/EditText",c"<init>",c"(Landroid/content/Context;)V",Void,s[1].p(),&[s[2].0])?;
local[5]=s[0].clone();
s[0]=local[5].clone();
s[1]=local[0].clone();
s[1]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[1].p(),None)?;
s[1]=env.field(false,c"app/kabewe/engine/Theme",c"textPrimary",c"I",Int,s[1].p(),None)?;
env.call(Virtual,c"android/widget/EditText",c"setTextColor",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[5].clone();
s[1]=int(2);
env.call(Virtual,c"android/widget/EditText",c"setInputType",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[5].clone();
env.call(Virtual,c"android/widget/EditText",c"setSingleLine",c"()V",Void,s[0].p(),&[])?;
s[0]=env.alloc(c"android/widget/Spinner")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"android/widget/Spinner",c"<init>",c"(Landroid/content/Context;)V",Void,s[1].p(),&[s[2].0])?;
local[6]=s[0].clone();
s[0]=local[6].clone();
s[1]=env.alloc(c"app/kabewe/engine/Home$IntervalAdapter")?;
s[2]=s[1].clone();
s[3]=local[0].clone();
s[4]=local[0].clone();
s[5]=bits(17367049);
s[6]=int(3);
s[6]=env.array(Object,s[6].i(),Some(c"java/lang/String"))?;
s[7]=s[6].clone();
s[8]=int(0);
s[9]=env.text16("秒")?;
env.at(Object,s[7].p(),s[8].i(),Some(s[9].0))?;
s[7]=s[6].clone();
s[8]=int(1);
s[9]=env.text16("分钟")?;
env.at(Object,s[7].p(),s[8].i(),Some(s[9].0))?;
s[7]=s[6].clone();
s[8]=int(2);
s[9]=env.text16("小时")?;
env.at(Object,s[7].p(),s[8].i(),Some(s[9].0))?;
env.call(Special,c"app/kabewe/engine/Home$IntervalAdapter",c"<init>",c"(Lapp/kabewe/engine/Home;Landroid/content/Context;I[Ljava/lang/String;)V",Void,s[2].p(),&[s[3].0,s[4].0,s[5].0,s[6].0])?;
env.call(Virtual,c"android/widget/Spinner",c"setAdapter",c"(Landroid/widget/SpinnerAdapter;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[3].clone();
s[1]=bits(3600);
if s[1].l()==0{return Err(env.fail(c"java/lang/ArithmeticException"))}
s[0]=bits(s[0].l().wrapping_rem(s[1].l()) as u64);
s[1]=int(0);
s[0]=int(if s[0].l()==s[1].l(){0}else if s[0].l() > s[1].l(){1}else{-1});
if s[0].i()!=0{block=64;continue;}
s[0]=int(2);
local[1]=s[0].clone();
block=73;continue;
},
64=>{
s[0]=local[3].clone();
s[1]=bits(60);
if s[1].l()==0{return Err(env.fail(c"java/lang/ArithmeticException"))}
s[0]=bits(s[0].l().wrapping_rem(s[1].l()) as u64);
s[1]=int(0);
s[0]=int(if s[0].l()==s[1].l(){0}else if s[0].l() > s[1].l(){1}else{-1});
if s[0].i()!=0{block=73;continue;}
s[0]=int(1);
local[1]=s[0].clone();
block=73;
},
73=>{
s[0]=int(3);
s[0]=env.array(Long,s[0].i(),None)?;
s[1]=s[0].clone();
s[2]=int(0);
s[3]=int(1);
env.at(Long,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(1);
s[3]=bits(60);
env.at(Long,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(2);
s[3]=bits(3600);
env.at(Long,s[1].p(),s[2].i(),Some(s[3].0))?;
local[7]=s[0].clone();
s[0]=local[6].clone();
s[1]=local[1].clone();
env.call(Virtual,c"android/widget/Spinner",c"setSelection",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[5].clone();
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[3].clone();
s[3]=local[7].clone();
s[4]=local[1].clone();
s[3]=env.at(Long,s[3].p(),s[4].i(),None)?;
if s[3].l()==0{return Err(env.fail(c"java/lang/ArithmeticException"))}
s[2]=bits(s[2].l().wrapping_div(s[3].l()) as u64);
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(J)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
env.call(Virtual,c"android/widget/EditText",c"setText",c"(Ljava/lang/CharSequence;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[5].clone();
env.call(Virtual,c"android/widget/EditText",c"selectAll",c"()V",Void,s[0].p(),&[])?;
s[0]=local[0].clone();
s[1]=local[2].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"row",c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",Object,s[0].p(),&[s[1].0])?;
local[8]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[8].clone();
s[2]=local[5].clone();
s[3]=int(54);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[1]=local[8].clone();
s[2]=local[6].clone();
s[3]=int(54);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=local[0].clone();
s[1]=local[2].clone();
s[2]=local[0].clone();
s[3]=env.text16("1 秒至 30 天，短间隔会增加耗电。")?;
s[4]=int(14);
s[5]=local[0].clone();
s[5]=env.field(false,c"app/kabewe/engine/Home",c"skin",c"Lapp/kabewe/engine/Theme;",Object,s[5].p(),None)?;
s[5]=env.field(false,c"app/kabewe/engine/Theme",c"textSecondary",c"I",Int,s[5].p(),None)?;
s[2]=env.call(Virtual,c"app/kabewe/engine/Home",c"text",c"(Ljava/lang/String;II)Landroid/widget/TextView;",Object,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[3]=int(44);
env.call(Virtual,c"app/kabewe/engine/Home",c"add",c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",Void,s[0].p(),&[s[1].0,s[2].0,s[3].0])?;
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=env.text16("启用间隔")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=env.text16("自定义轮播间隔")?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[2].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setView",c"(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("取消")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setNegativeButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"create",c"()Lapp/kabewe/engine/Sheet;",Object,s[0].p(),&[])?;
local[9]=s[0].clone();
s[0]=local[9].clone();
env.call(Virtual,c"app/kabewe/engine/Sheet",c"show",c"()V",Void,s[0].p(),&[])?;
s[0]=local[9].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet",c"primary",c"()Landroid/widget/TextView;",Object,s[0].p(),&[])?;
s[1]=local[0].clone();
s[2]=local[5].clone();
s[3]=local[7].clone();
s[4]=local[6].clone();
s[5]=local[9].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Home",c"bind2",c"(Lapp/kabewe/engine/Home;Landroid/widget/EditText;[JLandroid/widget/Spinner;Lapp/kabewe/engine/Sheet;)Landroid/view/View$OnClickListener;",Object,0,&[s[1].0,s[2].0,s[3].0,s[4].0,s[5].0])?;
env.call(Virtual,c"android/widget/TextView",c"setOnClickListener",c"(Landroid/view/View$OnClickListener;)V",Void,s[0].p(),&[s[1].0])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Home.applyInterval(Landroid/widget/EditText;[JLandroid/widget/Spinner;Lapp/kabewe/engine/Sheet;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_applyInterval__Landroid_widget_EditText_2_3JLandroid_widget_Spinner_2Lapp_kabewe_engine_Sheet_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 10] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        local[4] = bits(a3 as u64);
        local[5] = bits(a4 as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[1].clone();
                            s[0] =
                                env.call(Virtual, c"android/widget/EditText", c"getText", c"()Landroid/text/Editable;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Virtual, c"android/text/Editable", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Static, c"java/lang/Long", c"parseLong", c"(Ljava/lang/String;)J", Long, 0, &[s[0].0])?;
                            local[6] = s[0].clone();
                            block = 7;
                        }
                        7 => {
                            block = 13;
                            continue;
                        }
                        9 => {
                            local[8] = s[0].clone();
                            s[0] = int(0);
                            local[6] = s[0].clone();
                            block = 13;
                        }
                        13 => {
                            s[0] = local[2].clone();
                            s[1] = local[3].clone();
                            s[1] = env.call(Virtual, c"android/widget/Spinner", c"getSelectedItemPosition", c"()I", Int, s[1].p(), &[])?;
                            s[0] = env.at(Long, s[0].p(), s[1].i(), None)?;
                            local[8] = s[0].clone();
                            s[0] = local[6].clone();
                            s[1] = int(1);
                            s[0] = int(if s[0].l() == s[1].l() {
                                0
                            } else if s[0].l() > s[1].l() {
                                1
                            } else {
                                -1
                            });
                            if s[0].i() < 0 {
                                block = 29;
                                continue;
                            }
                            s[0] = local[6].clone();
                            s[1] = bits(2592000);
                            s[2] = local[8].clone();
                            if s[2].l() == 0 {
                                return Err(env.fail(c"java/lang/ArithmeticException"));
                            }
                            s[1] = bits(s[1].l().wrapping_div(s[2].l()) as u64);
                            s[0] = int(if s[0].l() == s[1].l() {
                                0
                            } else if s[0].l() > s[1].l() {
                                1
                            } else {
                                -1
                            });
                            if s[0].i() <= 0 {
                                block = 45;
                                continue;
                            }
                            block = 29;
                        }
                        29 => {
                            s[0] = local[1].clone();
                            s[1] = env.alloc(c"java/lang/StringBuilder")?;
                            s[2] = s[1].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                            s[2] = env.text16("请输入 1 到 ")?;
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = bits(2592000);
                            s[3] = local[8].clone();
                            if s[3].l() == 0 {
                                return Err(env.fail(c"java/lang/ArithmeticException"));
                            }
                            s[2] = bits(s[2].l().wrapping_div(s[3].l()) as u64);
                            s[1] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(J)Ljava/lang/StringBuilder;",
                                Object,
                                s[1].p(),
                                &[s[2].0],
                            )?;
                            s[2] = env.text16(" 的整数")?;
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
                            env.call(
                                Virtual,
                                c"android/widget/EditText",
                                c"setError",
                                c"(Ljava/lang/CharSequence;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            return Ok(bits(0));
                        }
                        45 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[1] = local[0].clone();
                            s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                            s[2] = local[0].clone();
                            s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                            s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[1].p(), &[s[2].0])?;
                            s[2] = local[0].clone();
                            s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                            s[2] = env.field(
                                false,
                                c"app/kabewe/engine/Core",
                                c"p",
                                c"Landroid/content/SharedPreferences;",
                                Object,
                                s[2].p(),
                                None,
                            )?;
                            s[2] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences",
                                c"edit",
                                c"()Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[2].p(),
                                &[],
                            )?;
                            s[3] = env.text16("mode")?;
                            s[4] = int(7);
                            s[2] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putInt",
                                c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                                Object,
                                s[2].p(),
                                &[s[3].0, s[4].0],
                            )?;
                            s[3] = env.text16("customMs")?;
                            s[4] = local[6].clone();
                            s[5] = local[8].clone();
                            s[4] = bits(s[4].l().wrapping_mul(s[5].l()) as u64);
                            s[5] = bits(1000);
                            s[4] = bits(s[4].l().wrapping_mul(s[5].l()) as u64);
                            s[2] = env.call(
                                Virtual,
                                c"android/content/SharedPreferences$Editor",
                                c"putLong",
                                c"(Ljava/lang/String;J)Landroid/content/SharedPreferences$Editor;",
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
                            s[0] = local[4].clone();
                            env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                            s[0] = local[0].clone();
                            env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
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
            if (1..7).contains(&block) && env.instance(ex.p(), c"java/lang/NumberFormatException")? {
                s[0] = ex;
                block = 9;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Home.preview()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_preview__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[0].p(), &[s[1].0])?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Home", c"displayed", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"title", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = int(2);
                    env.call(Virtual, c"android/widget/TextView", c"setMaxLines", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"title", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] =
                        env.field(true, c"android/text/TextUtils$TruncateAt", c"END", c"Landroid/text/TextUtils$TruncateAt;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setEllipsize",
                        c"(Landroid/text/TextUtils$TruncateAt;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"title", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[2].p(), &[])?;
                    s[3] = int(7);
                    if s[2].i() != s[3].i() {
                        block = 32;
                        continue;
                    }
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Core", c"duration", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    block = 38;
                    continue;
                }
                32 => {
                    s[2] = env.field(true, c"app/kabewe/engine/Core", c"modes", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[3].p(), &[])?;
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    block = 38;
                }
                38 => {
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16("    /    ")?;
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
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[3] = local[1].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[2].p(), &[s[3].0])?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"hero", c"Landroid/widget/ImageView;", Object, s[0].p(), None)?;
                    env.cast(s[0].p(), c"app/kabewe/engine/DisplayFit$Preview")?;
                    s[1] = local[1].clone();
                    s[2] = int(3);
                    if s[1].i() >= s[2].i() {
                        block = 57;
                        continue;
                    }
                    s[1] = bits(0);
                    block = 67;
                    continue;
                }
                57 => {
                    s[1] = env.alloc(c"app/kabewe/engine/DisplayFit")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = local[1].clone();
                    s[5] = local[0].clone();
                    s[5] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[5].p(), &[])?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit",
                        c"<init>",
                        c"(Landroid/content/SharedPreferences;IZ)V",
                        Void,
                        s[2].p(),
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    block = 67;
                }
                67 => {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"hero", c"Landroid/widget/ImageView;", Object, s[0].p(), None)?;
                    env.cast(s[0].p(), c"app/kabewe/engine/DisplayFit$Preview")?;
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[1].p(), &[])?;
                    env.field(false, c"app/kabewe/engine/DisplayFit$Preview", c"landscape", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"hero", c"Landroid/widget/ImageView;", Object, s[1].p(), None)?;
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
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.bind(Landroid/widget/ImageView;IZ)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_bind__Landroid_widget_ImageView_2IZ(
    env: Env,
    this: usize,
    a0: usize,
    a1: i32,
    a2: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.alloc(c"java/lang/Object")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/Object", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[4].clone();
                    env.call(Virtual, c"android/widget/ImageView", c"setTag", c"(Ljava/lang/Object;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    s[2] = env.text16("fitThumb")?;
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
                    if s[1].i() == 0 {
                        block = 18;
                        continue;
                    }
                    s[1] = env.field(
                        true,
                        c"android/widget/ImageView$ScaleType",
                        c"FIT_CENTER",
                        c"Landroid/widget/ImageView$ScaleType;",
                        Object,
                        0,
                        None,
                    )?;
                    block = 20;
                    continue;
                }
                18 => {
                    s[1] = env.field(
                        true,
                        c"android/widget/ImageView$ScaleType",
                        c"CENTER_CROP",
                        c"Landroid/widget/ImageView$ScaleType;",
                        Object,
                        0,
                        None,
                    )?;
                    block = 20;
                }
                20 => {
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setScaleType",
                        c"(Landroid/widget/ImageView$ScaleType;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[2].clone();
                    s[1] = int(3);
                    if s[0].i() >= s[1].i() {
                        block = 54;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].i() == 0 {
                        block = 29;
                        continue;
                    }
                    s[0] = int(360);
                    block = 31;
                    continue;
                }
                29 => {
                    s[0] = int(1280);
                    block = 31;
                }
                31 => {
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 36;
                        continue;
                    }
                    s[1] = int(210);
                    block = 38;
                    continue;
                }
                36 => {
                    s[1] = int(720);
                    block = 38;
                }
                38 => {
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
                    local[5] = s[0].clone();
                    s[0] = env.alloc(c"android/graphics/Canvas")?;
                    s[1] = s[0].clone();
                    s[2] = local[5].clone();
                    env.call(Special, c"android/graphics/Canvas", c"<init>", c"(Landroid/graphics/Bitmap;)V", Void, s[1].p(), &[s[2].0])?;
                    s[1] = local[2].clone();
                    s[2] = bits(0);
                    s[3] = int(0);
                    env.call(
                        Static,
                        c"app/kabewe/engine/Walls",
                        c"draw",
                        c"(Landroid/graphics/Canvas;ILandroid/graphics/Bitmap;J)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[1].clone();
                    s[1] = local[5].clone();
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setImageBitmap",
                        c"(Landroid/graphics/Bitmap;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    block = 72;
                    continue;
                }
                54 => {
                    s[0] = local[1].clone();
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"revision", c"I", Int, s[0].p(), None)?;
                    local[5] = s[0].clone();
                    s[0] = local[2].clone();
                    local[6] = s[0].clone();
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"IO", c"Ljava/util/concurrent/ExecutorService;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[2] = local[5].clone();
                    s[3] = local[6].clone();
                    s[4] = local[3].clone();
                    s[5] = local[1].clone();
                    s[6] = local[4].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind3",
                        c"(Lapp/kabewe/engine/Home;IIZLandroid/widget/ImageView;Ljava/lang/Object;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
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
                    block = 72;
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
// Home.decodeThumbnail(IIZLandroid/widget/ImageView;Ljava/lang/Object;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_decodeThumbnail__IIZLandroid_widget_ImageView_2Ljava_lang_Object_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: u8,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 8] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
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
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"revision", c"I", Int, s[1].p(), None)?;
                    if s[0].i() == s[1].i() {
                        block = 6;
                        continue;
                    }
                    return Ok(bits(0));
                }
                6 => {
                    s[0] = local[1].clone();
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = local[3].clone();
                    if s[2].i() == 0 {
                        block = 16;
                        continue;
                    }
                    s[2] = int(1);
                    block = 18;
                    continue;
                }
                16 => {
                    s[2] = int(2);
                    block = 18;
                }
                18 => {
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Core",
                        c"read",
                        c"(II)Landroid/graphics/Bitmap;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[2] = local[6].clone();
                    s[3] = local[4].clone();
                    s[4] = local[5].clone();
                    s[5] = local[7].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind4",
                        c"(Lapp/kabewe/engine/Home;ILandroid/widget/ImageView;Ljava/lang/Object;Landroid/graphics/Bitmap;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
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
// Home.showThumbnail(ILandroid/widget/ImageView;Ljava/lang/Object;Landroid/graphics/Bitmap;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_showThumbnail__ILandroid_widget_ImageView_2Ljava_lang_Object_2Landroid_graphics_Bitmap_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: usize,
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
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"isDestroyed", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 22;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"revision", c"I", Int, s[1].p(), None)?;
                    if s[0].i() != s[1].i() {
                        block = 22;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[0] = env.call(Virtual, c"android/widget/ImageView", c"getTag", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    s[1] = local[3].clone();
                    if !env.same(s[0].p(), s[1].p()) {
                        block = 22;
                        continue;
                    }
                    s[0] = local[4].clone();
                    if s[0].p() != 0 {
                        block = 18;
                        continue;
                    }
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
                    block = 22;
                    continue;
                }
                18 => {
                    s[0] = local[2].clone();
                    s[1] = local[4].clone();
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setImageBitmap",
                        c"(Landroid/graphics/Bitmap;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    block = 22;
                }
                22 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.go(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_go__I(env: Env, this: usize, a0: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 6;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"exit", c"()V", Void, s[0].p(), &[])?;
                    block = 6;
                }
                6 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"scroll", c"Landroid/widget/ScrollView;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    s[2] = int(0);
                    env.call(Virtual, c"android/widget/ScrollView", c"scrollTo", c"(II)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.decorate()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_decorate__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 22] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 8] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Theme",
                        c"resolve",
                        c"(Landroid/content/Context;)Lapp/kabewe/engine/Theme;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/Theme",
                        c"applySystemBars",
                        c"(Landroid/app/Activity;Lapp/kabewe/engine/Theme;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    s[0] = int(1);
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"getResources",
                        c"()Landroid/content/res/Resources;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[1] = env.call(
                        Virtual,
                        c"android/content/res/Resources",
                        c"getConfiguration",
                        c"()Landroid/content/res/Configuration;",
                        Object,
                        s[1].p(),
                        &[],
                    )?;
                    s[1] = env.field(false, c"android/content/res/Configuration", c"screenWidthDp", c"I", Int, s[1].p(), None)?;
                    s[2] = int(800);
                    if s[1].i() < s[2].i() {
                        block = 20;
                        continue;
                    }
                    s[1] = int(1);
                    block = 22;
                    continue;
                }
                20 => {
                    s[1] = int(0);
                    block = 22;
                }
                22 => {
                    env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"root", c"Landroid/widget/FrameLayout;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[2].p(), None)?;
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"dotGrid",
                        c"(Landroid/content/Context;Lapp/kabewe/engine/Theme;)Landroid/graphics/drawable/Drawable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/FrameLayout",
                        c"setBackground",
                        c"(Landroid/graphics/drawable/Drawable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"root", c"Landroid/widget/FrameLayout;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"android/widget/FrameLayout", c"getChildCount", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(1);
                    if s[0].i() <= s[1].i() {
                        block = 40;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"root", c"Landroid/widget/FrameLayout;", Object, s[0].p(), None)?;
                    s[1] = int(1);
                    env.call(Virtual, c"android/widget/FrameLayout", c"removeViewAt", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 40;
                }
                40 => {
                    s[0] = env.alloc(c"android/widget/FrameLayout$LayoutParams")?;
                    s[1] = s[0].clone();
                    s[2] = int(-1);
                    s[3] = int(-1);
                    env.call(Special, c"android/widget/FrameLayout$LayoutParams", c"<init>", c"(II)V", Void, s[1].p(), &[s[2].0, s[3].0])?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 56;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[1] = local[0].clone();
                    s[2] = int(92);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    env.field(false, c"android/widget/FrameLayout$LayoutParams", c"leftMargin", c"I", Int, s[0].p(), Some(s[1].0))?;
                    block = 62;
                    continue;
                }
                56 => {
                    s[0] = local[3].clone();
                    s[1] = local[0].clone();
                    s[2] = int(84);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    env.field(false, c"android/widget/FrameLayout$LayoutParams", c"bottomMargin", c"I", Int, s[0].p(), Some(s[1].0))?;
                    block = 62;
                }
                62 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"scroll", c"Landroid/widget/ScrollView;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    env.call(
                        Virtual,
                        c"android/widget/ScrollView",
                        c"setLayoutParams",
                        c"(Landroid/view/ViewGroup$LayoutParams;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[1].p(), None)?;
                    if s[1].i() != 0 {
                        block = 73;
                        continue;
                    }
                    s[1] = int(1);
                    block = 75;
                    continue;
                }
                73 => {
                    s[1] = int(0);
                    block = 75;
                }
                75 => {
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    local[4] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/LinearLayout", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(8);
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[5] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = local[5].clone();
                    s[2] = local[5].clone();
                    s[3] = local[5].clone();
                    s[4] = local[5].clone();
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"setPadding",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 139;
                        continue;
                    }
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"bgSurface", c"I", Int, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[3] = int(35);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"border", c"I", Int, s[3].p(), None)?;
                    s[4] = local[0].clone();
                    s[5] = int(1);
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[4].p(), &[s[5].0])?;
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
                        c"android/widget/LinearLayout",
                        c"setBackground",
                        c"(Landroid/graphics/drawable/Drawable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = env.alloc(c"android/widget/FrameLayout$LayoutParams")?;
                    s[1] = s[0].clone();
                    s[2] = int(-1);
                    s[3] = local[0].clone();
                    s[4] = int(72);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[4] = int(80);
                    env.call(
                        Special,
                        c"android/widget/FrameLayout$LayoutParams",
                        c"<init>",
                        c"(III)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = local[0].clone();
                    s[2] = int(14);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[4] = int(14);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
                    s[4] = local[0].clone();
                    s[5] = int(8);
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[4].p(), &[s[5].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/FrameLayout$LayoutParams",
                        c"setMargins",
                        c"(IIII)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[2] = int(6);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[1] = float(s[1].i() as f32);
                    env.call(Virtual, c"android/widget/LinearLayout", c"setElevation", c"(F)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[6].clone();
                    local[1] = s[0].clone();
                    block = 181;
                    continue;
                }
                139 => {
                    s[0] = local[4].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"bgRail", c"I", Int, s[1].p(), None)?;
                    env.call(Virtual, c"android/widget/LinearLayout", c"setBackgroundColor", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = env.alloc(c"android/widget/FrameLayout$LayoutParams")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[3] = int(92);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = int(-1);
                    s[4] = bits(8388611);
                    env.call(
                        Special,
                        c"android/widget/FrameLayout$LayoutParams",
                        c"<init>",
                        c"(III)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = env.text16("Kabewe")?;
                    s[2] = bits(1095761920);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[3].p(), None)?;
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
                    local[6] = s[0].clone();
                    s[0] = local[6].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[6].clone();
                    s[1] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"brandStar", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Theme", c"accentStart", c"I", Int, s[2].p(), None)?;
                    s[3] = int(36);
                    s[4] = int(1);
                    env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"icon",
                        c"(Landroid/widget/TextView;Lapp/kabewe/engine/Icons$Glyph;IIZ)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[4].clone();
                    s[1] = local[6].clone();
                    s[2] = int(-1);
                    s[3] = local[0].clone();
                    s[4] = int(90);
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
                    block = 181;
                }
                181 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 189;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    block = 191;
                    continue;
                }
                189 => {
                    s[0] = local[4].clone();
                    block = 191;
                }
                191 => {
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 208;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/LinearLayout", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[4].clone();
                    s[1] = local[6].clone();
                    s[2] = env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
                    s[3] = s[2].clone();
                    s[4] = int(-1);
                    s[5] = int(0);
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
                        c"android/widget/LinearLayout",
                        c"addView",
                        c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    block = 208;
                }
                208 => {
                    s[0] = int(4);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("图库")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("调度")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("设置")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("发现")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[7] = s[0].clone();
                    s[0] = int(4);
                    local[8] = s[0].clone();
                    s[0] = int(4);
                    s[0] = env.array(Object, s[0].i(), Some(c"app/kabewe/engine/Icons$Glyph"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"gallery", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"batches", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"settings", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.field(true, c"app/kabewe/engine/Icons$Glyph", c"search", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[9] = s[0].clone();
                    s[0] = int(4);
                    s[0] = env.array(Int, s[0].i(), None)?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = int(0);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = int(3);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = int(1);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = int(2);
                    env.at(Int, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[10] = s[0].clone();
                    s[0] = int(0);
                    local[11] = s[0].clone();
                    s[0] = int(0);
                    local[12] = s[0].clone();
                    block = 272;
                }
                272 => {
                    s[0] = env.text16("")?;
                    local[13] = s[0].clone();
                    s[0] = local[11].clone();
                    s[1] = local[8].clone();
                    if s[0].i() < s[1].i() {
                        block = 279;
                        continue;
                    }
                    block = 415;
                    continue;
                }
                279 => {
                    s[0] = local[10].clone();
                    s[1] = local[11].clone();
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    local[14] = s[0].clone();
                    s[0] = local[14].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[1].p(), None)?;
                    if s[0].i() != s[1].i() {
                        block = 290;
                        continue;
                    }
                    s[0] = local[2].clone();
                    block = 292;
                    continue;
                }
                290 => {
                    s[0] = int(0);
                    block = 292;
                }
                292 => {
                    local[15] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    local[16] = s[0].clone();
                    s[0] = local[15].clone();
                    if s[0].i() == 0 {
                        block = 302;
                        continue;
                    }
                    s[0] = local[16].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"accentOn", c"I", Int, s[0].p(), None)?;
                    block = 305;
                    continue;
                }
                302 => {
                    s[0] = local[16].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[0].p(), None)?;
                    block = 305;
                }
                305 => {
                    local[17] = s[0].clone();
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[18] = s[0].clone();
                    s[0] = local[10].clone();
                    local[19] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 328;
                        continue;
                    }
                    local[12] = int(local[12].i().wrapping_add(1));
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("0")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[12].clone();
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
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
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[13] = s[0].clone();
                    block = 328;
                }
                328 => {
                    s[0] = local[0].clone();
                    s[1] = local[18].clone();
                    s[2] = local[13].clone();
                    s[1] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = local[14].clone();
                    if s[2].i() != 0 {
                        block = 341;
                        continue;
                    }
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[2].p(), None)?;
                    if s[2].i() == 0 {
                        block = 341;
                        continue;
                    }
                    s[2] = env.text16("退出多选")?;
                    block = 345;
                    continue;
                }
                341 => {
                    s[2] = local[7].clone();
                    s[3] = local[14].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    block = 345;
                }
                345 => {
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
                    s[2] = bits(1094713344);
                    s[3] = local[17].clone();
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
                    local[20] = s[0].clone();
                    s[0] = local[20].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[7].clone();
                    local[21] = s[0].clone();
                    s[0] = local[20].clone();
                    s[1] = local[9].clone();
                    s[2] = local[14].clone();
                    s[1] = env.at(Object, s[1].p(), s[2].i(), None)?;
                    s[2] = local[17].clone();
                    s[3] = int(22);
                    s[4] = int(1);
                    env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"icon",
                        c"(Landroid/widget/TextView;Lapp/kabewe/engine/Icons$Glyph;IIZ)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    s[0] = local[15].clone();
                    if s[0].i() == 0 {
                        block = 374;
                        continue;
                    }
                    s[0] = local[20].clone();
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
                    block = 374;
                }
                374 => {
                    s[0] = local[20].clone();
                    s[1] = local[0].clone();
                    s[2] = local[14].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind5",
                        c"(Lapp/kabewe/engine/Home;I)Landroid/view/View$OnClickListener;",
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
                    s[0] = local[20].clone();
                    s[1] = local[15].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setSelected", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[6].clone();
                    s[1] = local[20].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[2].p(), None)?;
                    if s[2].i() == 0 {
                        block = 396;
                        continue;
                    }
                    s[2] = env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
                    s[3] = s[2].clone();
                    s[4] = int(-1);
                    s[5] = local[0].clone();
                    s[6] = int(74);
                    s[5] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[5].p(), &[s[6].0])?;
                    env.call(Special, c"android/widget/LinearLayout$LayoutParams", c"<init>", c"(II)V", Void, s[3].p(), &[s[4].0, s[5].0])?;
                    block = 403;
                    continue;
                }
                396 => {
                    s[2] = env.alloc(c"android/widget/LinearLayout$LayoutParams")?;
                    s[3] = s[2].clone();
                    s[4] = int(0);
                    s[5] = int(-1);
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
                    block = 403;
                }
                403 => {
                    env.call(
                        Virtual,
                        c"android/widget/LinearLayout",
                        c"addView",
                        c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    local[11] = int(local[11].i().wrapping_add(1));
                    s[0] = int(1);
                    local[2] = s[0].clone();
                    s[0] = local[21].clone();
                    local[7] = s[0].clone();
                    s[0] = local[19].clone();
                    local[10] = s[0].clone();
                    s[0] = int(4);
                    local[8] = s[0].clone();
                    block = 272;
                    continue;
                }
                415 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 450;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    s[2] = bits(1094713344);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[3].p(), None)?;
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
                    local[13] = s[0].clone();
                    s[0] = local[13].clone();
                    s[1] = env.field(true, c"app/kabewe/engine/Icons$Glyph", c"shield", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Theme", c"ink", c"I", Int, s[2].p(), None)?;
                    s[3] = int(24);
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
                    s[0] = local[13].clone();
                    s[1] = env.text16("隐私与存储")?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setContentDescription",
                        c"(Ljava/lang/CharSequence;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[13].clone();
                    s[1] = local[0].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind6",
                        c"(Lapp/kabewe/engine/Home;)Landroid/view/View$OnClickListener;",
                        Object,
                        0,
                        &[s[1].0],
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
                    s[0] = local[4].clone();
                    s[1] = local[13].clone();
                    s[2] = int(-1);
                    s[3] = local[0].clone();
                    s[4] = int(66);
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
                    block = 450;
                }
                450 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"root", c"Landroid/widget/FrameLayout;", Object, s[0].p(), None)?;
                    s[1] = local[4].clone();
                    s[2] = local[1].clone();
                    env.call(
                        Virtual,
                        c"android/widget/FrameLayout",
                        c"addView",
                        c"(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[3] = int(4);
                    s[3] = env.array(Object, s[3].i(), Some(c"java/lang/String"))?;
                    s[4] = s[3].clone();
                    s[5] = int(0);
                    s[6] = env.text16("01  //  GALLERY  ·  ギャラリー")?;
                    env.at(Object, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(1);
                    s[6] = env.text16("03  //  ENGINE  ·  スケジュール")?;
                    env.at(Object, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(2);
                    s[6] = env.text16("04  //  SETTINGS  ·  設定")?;
                    env.at(Object, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = s[3].clone();
                    s[5] = int(3);
                    s[6] = env.text16("02  //  DISCOVER  ·  見つける")?;
                    env.at(Object, s[4].p(), s[5].i(), Some(s[6].0))?;
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[4].p(), None)?;
                    s[3] = env.at(Object, s[3].p(), s[4].i(), None)?;
                    s[4] = int(4);
                    s[4] = env.array(Object, s[4].i(), Some(c"java/lang/String"))?;
                    s[5] = s[4].clone();
                    s[6] = int(0);
                    s[7] = env.text16("图库")?;
                    env.at(Object, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(1);
                    s[7] = env.text16("壁纸调度")?;
                    env.at(Object, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(2);
                    s[7] = env.text16("设置")?;
                    env.at(Object, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(3);
                    s[7] = env.text16("二次元发现")?;
                    env.at(Object, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[5].p(), None)?;
                    s[4] = env.at(Object, s[4].p(), s[5].i(), None)?;
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"heading",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;Ljava/lang/String;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[2].0, s[3].0, s[4].0],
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
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.decorateAction5(ILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_decorateAction5__ILandroid_view_View_2(env: Env, this: usize, a0: i32, a1: usize) -> () {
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
                    if s[0].i() != 0 {
                        block = 6;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"exit", c"()V", Void, s[0].p(), &[])?;
                    block = 6;
                }
                6 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"go", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.decorateAction6(Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_decorateAction6__Landroid_view_View_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"privacy", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.privacy()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_privacy__(env: Env, this: usize) -> () {
    let result=env.finish((||->R{
let mut local:[V;1]=core::array::from_fn(|_|bits(0));let mut s:[V;3]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=env.text16("04  /  STORAGE")?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"tag",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("图库与网络")?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("只复制你选中的图片。移除时仅删除应用内副本。在线取图由你手动发起或按已启用计划执行，不上传图库。\n\n最多 2,048 张外部图片，共 4 GiB。支持 JPG、PNG、WebP，单张不超过 16 MiB、6400 万像素。")?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setMessage",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("知道了")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"show",c"()V",Void,s[0].p(),&[])?;
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Home.theme(Ljava/lang/String;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_theme__Ljava_lang_String_2Ljava_lang_String_2(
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
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Theme",
                        c"prefs",
                        c"(Landroid/content/Context;)Landroid/content/SharedPreferences;",
                        Object,
                        0,
                        &[s[0].0],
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
                    env.call(Virtual, c"android/content/SharedPreferences$Editor", c"apply", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.appearance()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_appearance__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 13] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 12] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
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
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[1].clone();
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
                    s[2] = env.text16("外观与主题")?;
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
                    s[0] = int(2);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("sky")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("sakura")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[3] = s[0].clone();
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    block = 31;
                }
                31 => {
                    s[0] = int(2);
                    local[5] = s[0].clone();
                    s[0] = local[4].clone();
                    s[1] = int(2);
                    if s[0].i() < s[1].i() {
                        block = 38;
                        continue;
                    }
                    block = 139;
                    continue;
                }
                38 => {
                    s[0] = local[3].clone();
                    s[1] = local[4].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"skin", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    local[7] = s[0].clone();
                    s[0] = env.alloc(c"app/kabewe/engine/Theme")?;
                    s[1] = s[0].clone();
                    s[2] = local[6].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"mode", c"Ljava/lang/String;", Object, s[3].p(), None)?;
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[4].p(), None)?;
                    s[4] = env.field(false, c"app/kabewe/engine/Theme", c"isDark", c"Z", Bool, s[4].p(), None)?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/Theme",
                        c"<init>",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    local[8] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[6].clone();
                    s[2] = env.text16("sky")?;
                    s[1] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[1].p(), &[s[2].0])?;
                    if s[1].i() == 0 {
                        block = 67;
                        continue;
                    }
                    s[1] = env.text16("苍穹学园\nBlue Atelier")?;
                    block = 69;
                    continue;
                }
                67 => {
                    s[1] = env.text16("樱庭绘卷\nSakura Atelier")?;
                    block = 69;
                }
                69 => {
                    s[2] = int(15);
                    s[3] = local[8].clone();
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
                    local[9] = s[0].clone();
                    s[0] = local[9].clone();
                    s[1] = local[0].clone();
                    s[2] = int(15);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[4] = int(10);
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
                    s[0] = local[9].clone();
                    s[1] = int(16);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[9].clone();
                    s[1] =
                        env.field(true, c"app/kabewe/engine/Icons$Glyph", c"brandStar", c"Lapp/kabewe/engine/Icons$Glyph;", Object, 0, None)?;
                    s[2] = local[8].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Theme", c"accentStart", c"I", Int, s[2].p(), None)?;
                    s[3] = int(28);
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
                    s[0] = local[8].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"bgSurface2", c"I", Int, s[0].p(), None)?;
                    local[10] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"cardRadiusDp", c"I", Int, s[1].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[11] = s[0].clone();
                    s[0] = local[7].clone();
                    if s[0].i() == 0 {
                        block = 108;
                        continue;
                    }
                    s[0] = local[8].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"accentStart", c"I", Int, s[0].p(), None)?;
                    block = 111;
                    continue;
                }
                108 => {
                    s[0] = local[8].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Theme", c"border", c"I", Int, s[0].p(), None)?;
                    block = 111;
                }
                111 => {
                    local[12] = s[0].clone();
                    s[0] = local[7].clone();
                    if s[0].i() != 0 {
                        block = 117;
                        continue;
                    }
                    s[0] = int(1);
                    local[5] = s[0].clone();
                    block = 117;
                }
                117 => {
                    s[0] = local[9].clone();
                    s[1] = local[10].clone();
                    s[2] = local[11].clone();
                    s[3] = local[12].clone();
                    s[4] = local[0].clone();
                    s[5] = local[5].clone();
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[4].p(), &[s[5].0])?;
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
                    s[0] = local[9].clone();
                    s[1] = local[0].clone();
                    s[2] = local[6].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind7",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/view/View$OnClickListener;",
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
                    s[1] = local[2].clone();
                    s[2] = local[9].clone();
                    s[3] = int(106);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[4] = int(local[4].i().wrapping_add(1));
                    block = 31;
                    continue;
                }
                139 => {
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
                    local[5] = s[0].clone();
                    s[0] = int(3);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("system")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("light")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("dark")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[6] = s[0].clone();
                    s[0] = int(0);
                    local[7] = s[0].clone();
                    block = 161;
                }
                161 => {
                    s[0] = local[7].clone();
                    s[1] = int(3);
                    if s[0].i() >= s[1].i() {
                        block = 201;
                        continue;
                    }
                    s[0] = local[6].clone();
                    s[1] = local[7].clone();
                    s[0] = env.at(Object, s[0].p(), s[1].i(), None)?;
                    local[8] = s[0].clone();
                    s[0] = local[8].clone();
                    local[9] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[5].clone();
                    s[2] = int(3);
                    s[2] = env.array(Object, s[2].i(), Some(c"java/lang/String"))?;
                    s[3] = s[2].clone();
                    s[4] = int(0);
                    s[5] = env.text16("跟随系统")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = s[2].clone();
                    s[4] = int(1);
                    s[5] = env.text16("浅色")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = s[2].clone();
                    s[4] = int(2);
                    s[5] = env.text16("深色")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = local[7].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"mode", c"Ljava/lang/String;", Object, s[3].p(), None)?;
                    s[4] = local[8].clone();
                    s[3] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[3].p(), &[s[4].0])?;
                    s[4] = local[0].clone();
                    s[5] = local[9].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind8",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Ljava/lang/Runnable;",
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
                    local[7] = int(local[7].i().wrapping_add(1));
                    block = 161;
                    continue;
                }
                201 => {
                    s[0] = env.alloc(c"app/kabewe/engine/Performance")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"app/kabewe/engine/Performance", c"<init>", c"(Lapp/kabewe/engine/Home;)V", Void, s[1].p(), &[s[2].0])?;
                    s[0] = bits(0);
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
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[7].clone();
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
                    s[1] = local[7].clone();
                    s[2] = env.text16("图库与存储")?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    local[8] = s[0].clone();
                    s[0] = int(0);
                    local[9] = s[0].clone();
                    s[0] = local[8].clone();
                    s[1] = int(3);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[11] = s[0].clone();
                    block = 230;
                }
                230 => {
                    s[0] = local[11].clone();
                    if s[0].i() < 0 {
                        block = 248;
                        continue;
                    }
                    s[0] = local[9].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[11].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"file", c"(I)Ljava/io/File;", Object, s[1].p(), &[s[2].0])?;
                    s[1] = env.call(Virtual, c"java/io/File", c"length", c"()J", Long, s[1].p(), &[])?;
                    s[0] = bits(s[0].l().wrapping_add(s[1].l()) as u64);
                    local[9] = s[0].clone();
                    s[0] = local[8].clone();
                    s[1] = local[11].clone();
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"nextSetBit", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                    local[11] = s[0].clone();
                    block = 230;
                    continue;
                }
                248 => {
                    s[0] = local[0].clone();
                    s[1] = local[7].clone();
                    s[2] = local[0].clone();
                    s[3] = env.call(Static, c"java/util/Locale", c"getDefault", c"()Ljava/util/Locale;", Object, 0, &[])?;
                    s[4] = env.text16("已添加 %d / 2048 张   ·   %.1f / 4096 MiB")?;
                    s[5] = int(2);
                    s[5] = env.array(Object, s[5].i(), Some(c"java/lang/Object"))?;
                    s[6] = s[5].clone();
                    s[7] = int(0);
                    s[8] = local[0].clone();
                    s[8] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[8].p(), None)?;
                    s[8] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[8].p(), &[])?;
                    s[8] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[8].p(), &[])?;
                    s[9] = int(3);
                    s[8] = bits(s[8].i().wrapping_sub(s[9].i()) as u64);
                    s[8] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[8].0])?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(1);
                    s[8] = local[9].clone();
                    s[8] = double(s[8].l() as f64);
                    s[9] = bits(4697254411347427328);
                    s[8] = double(s[8].d() / s[9].d());
                    s[8] = env.call(Static, c"java/lang/Double", c"valueOf", c"(D)Ljava/lang/Double;", Object, 0, &[s[8].0])?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[3] = env.call(
                        Static,
                        c"java/lang/String",
                        c"format",
                        c"(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
                    s[4] = int(15);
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
                    s[3] = int(38);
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
                    s[1] = local[7].clone();
                    s[2] = env.text16("查看访问范围与图片限制")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind9",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[7].clone();
                    s[2] = env.call(Static, c"app/kabewe/engine/Transport", c"usb", c"()Z", Bool, 0, &[])?;
                    if s[2].i() == 0 {
                        block = 296;
                        continue;
                    }
                    s[2] = env.text16("USB 图源辅助 · 已开启")?;
                    block = 298;
                    continue;
                }
                296 => {
                    s[2] = env.text16("USB 图源辅助 · 关闭")?;
                    block = 298;
                }
                298 => {
                    s[3] = env.call(Static, c"app/kabewe/engine/Transport", c"usb", c"()Z", Bool, 0, &[])?;
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind10",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[3] = env.text16(concat!("KABEWE   /   ", env!("CARGO_PKG_VERSION"), "  ·  ARM64"))?;
                    s[4] = int(12);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[5].p(), None)?;
                    s[5] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[5].p(), None)?;
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"mono",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        0,
                        &[s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[3] = int(36);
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
// Home.appearanceAction7(Ljava/lang/String;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_appearanceAction7__Ljava_lang_String_2Landroid_view_View_2(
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
                    s[1] = env.text16("skin")?;
                    s[2] = local[1].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"theme",
                        c"(Ljava/lang/String;Ljava/lang/String;)V",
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
// Home.appearanceAction8(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_appearanceAction8__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[1] = env.text16("night_mode")?;
                    s[2] = local[1].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"theme",
                        c"(Ljava/lang/String;Ljava/lang/String;)V",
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
// Home.appearanceAction10()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_appearanceAction10__(env: Env, this: usize) -> () {
    let result=env.finish((||->R{
let mut local:[V;1]=core::array::from_fn(|_|bits(0));let mut s:[V;3]=core::array::from_fn(|_|bits(0));
local[0]=bits(this as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=env.call(Static,c"app/kabewe/engine/Transport",c"usb",c"()Z",Bool,0,&[])?;
if s[0].i()!=0{block=20;continue;}
s[0]=env.alloc(c"app/kabewe/engine/Sheet$Builder")?;
s[1]=s[0].clone();
s[2]=local[0].clone();
env.call(Special,c"app/kabewe/engine/Sheet$Builder",c"<init>",c"(Lapp/kabewe/engine/Home;)V",Void,s[1].p(),&[s[2].0])?;
s[1]=env.text16("使用已连接电脑取图？")?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setTitle",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("需在可信电脑运行 usb_sources.py。Konachan、Wallhaven、Pixiv、Safebooru、Danbooru、AIBooru、Yande.re、TheAnimeGallery 的公开查询和图片地址将经 USB 转交电脑，不传账号或图库。拔线后回到直连。")?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setMessage",c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("取消")?;
s[2]=bits(0);
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setNegativeButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=env.text16("开启")?;
s[2]=local[0].clone();
s[2]=env.call(Static,c"app/kabewe/engine/Home",c"bind11",c"(Lapp/kabewe/engine/Home;)Landroid/content/DialogInterface$OnClickListener;",Object,0,&[s[2].0])?;
s[0]=env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"setPositiveButton",c"(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"app/kabewe/engine/Sheet$Builder",c"show",c"()V",Void,s[0].p(),&[])?;
block=31;continue;
},
20=>{
s[0]=local[0].clone();
s[0]=env.field(false,c"app/kabewe/engine/Home",c"core",c"Lapp/kabewe/engine/Core;",Object,s[0].p(),None)?;
s[0]=env.field(false,c"app/kabewe/engine/Core",c"p",c"Landroid/content/SharedPreferences;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"edit",c"()Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[])?;
s[1]=env.text16("usb")?;
s[2]=int(0);
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putBoolean",c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/content/SharedPreferences$Editor",c"apply",c"()V",Void,s[0].p(),&[])?;
s[0]=local[0].clone();
env.call(Virtual,c"app/kabewe/engine/Home",c"refresh",c"()V",Void,s[0].p(),&[])?;
block=31;
},
31=>{
return Ok(bits(0));
},_=>unreachable!()}}
})());
    ()
}
// Home.appearanceAction9(Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_appearanceAction9__Landroid_content_DialogInterface_2I(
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
                    s[1] = env.text16("usb")?;
                    s[2] = int(1);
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.playlist()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_playlist__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"custom", c"()Ljava/util/ArrayList;", Object, s[0].p(), &[])?;
                    local[1] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[2].clone();
                    s[1] = local[0].clone();
                    s[2] = int(12);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[4] = int(12);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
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
                    s[0] = local[0].clone();
                    s[1] = env.text16("")?;
                    s[2] = int(13);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[3].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = local[3].clone();
                    s[3] = int(44);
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
                    s[1] = int(0);
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = local[4].clone();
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
                    s[0] = env.alloc(c"app/kabewe/engine/Home$PlaylistEditor")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[3] = local[4].clone();
                    s[4] = local[3].clone();
                    s[5] = local[1].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/Home$PlaylistEditor",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;Landroid/widget/LinearLayout;Landroid/widget/TextView;Ljava/util/ArrayList;)V",
                        Void,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    env.call(Virtual, c"app/kabewe/engine/Home$PlaylistEditor", c"run", c"()V", Void, s[0].p(), &[])?;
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
                    s[1] = env.text16("03  /  PLAYLIST")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"tag",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("自定义播放列表")?;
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
                    s[1] = env.text16("保存并启用")?;
                    s[2] = local[0].clone();
                    s[3] = local[1].clone();
                    s[2] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind12",
                        c"(Lapp/kabewe/engine/Home;Ljava/util/ArrayList;)Landroid/content/DialogInterface$OnClickListener;",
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
// Home.playlistAction11(Ljava/util/ArrayList;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_playlistAction11__Ljava_util_ArrayList_2Landroid_content_DialogInterface_2I(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        local[3] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = env.text16("请至少添加一张壁纸，原有列表已保留。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 36;
                    continue;
                }
                8 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    s[2] = int(0);
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"get", c"(I)Ljava/lang/Object;", Object, s[1].p(), &[s[2].0])?;
                    env.cast(s[1].p(), c"java/lang/Integer")?;
                    s[1] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[1].p(), &[])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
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
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = env.text16("list")?;
                    s[4] = env.text16(",")?;
                    s[5] = local[1].clone();
                    s[4] = env.call(
                        Static,
                        c"android/text/TextUtils",
                        c"join",
                        c"(Ljava/lang/CharSequence;Ljava/lang/Iterable;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[4].0, s[5].0],
                    )?;
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    s[3] = env.text16("custom")?;
                    s[4] = int(1);
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putBoolean",
                        c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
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
// Home.providers()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_providers__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 7] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    local[1] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[2] = int(16);
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = int(0);
                    s[3] = local[0].clone();
                    s[4] = int(16);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[3].p(), &[s[4].0])?;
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
                    s[1] = env.text16("01  /  SOURCES")?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Sheet$Builder",
                        c"tag",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("在线图源")?;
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
                    s[0] = int(5);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("今日风景")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("随机风景 · SFW")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("星云摄影")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("精选自然风光")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(4);
                    s[3] = env.text16("随机摄影")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    local[3] = s[0].clone();
                    s[0] = int(0);
                    local[4] = s[0].clone();
                    block = 55;
                }
                55 => {
                    s[0] = local[4].clone();
                    s[1] = env.field(true, c"app/kabewe/engine/Core", c"sources", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[1] = env.length(s[1].p())?;
                    if s[0].i() >= s[1].i() {
                        block = 105;
                        continue;
                    }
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
                    local[5] = s[0].clone();
                    s[0] = local[4].clone();
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[5].clone();
                    s[2] = env.field(true, c"app/kabewe/engine/Core", c"sources", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[4].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[2].clone();
                    s[6] = local[6].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind13",
                        c"(Lapp/kabewe/engine/Home;Lapp/kabewe/engine/Sheet;I)Ljava/lang/Runnable;",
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
                    s[1] = local[5].clone();
                    s[2] = local[0].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = env.alloc(c"java/lang/StringBuilder")?;
                    s[5] = s[4].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[5].p(), &[])?;
                    s[5] = env.text16("result")?;
                    s[4] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[4].p(),
                        &[s[5].0],
                    )?;
                    s[5] = local[4].clone();
                    s[4] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[4].p(), &[s[5].0])?;
                    s[4] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[4].p(), &[])?;
                    s[5] = local[3].clone();
                    s[6] = local[4].clone();
                    s[5] = env.at(Object, s[5].p(), s[6].i(), None)?;
                    s[3] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getString",
                        c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[3].p(),
                        &[s[4].0, s[5].0],
                    )?;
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
                    local[4] = int(local[4].i().wrapping_add(1));
                    block = 55;
                    continue;
                }
                105 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[0].clone();
                    s[3] = env.text16("点选图源获取一张，重复图片自动跳过。")?;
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
                    s[3] = int(44);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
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
// Home.selectProvider(Lapp/kabewe/engine/Sheet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_selectProvider__Lapp_kabewe_engine_Sheet_2I(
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
                    s[0] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[2].clone();
                    s[2] = bits(0);
                    env.call(Virtual, c"app/kabewe/engine/Home", c"load", c"(ILjava/util/ArrayList;)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.refresh()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_refresh__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 27] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 11] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"invalidate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = int(1);
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = s[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"revision", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    env.field(false, c"app/kabewe/engine/Home", c"revision", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"android/widget/LinearLayout", c"removeAllViews", c"()V", Void, s[0].p(), &[])?;
                    s[0] = bits(0);
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = bits(0);
                    env.field(false, c"app/kabewe/engine/Home", c"hero", c"Landroid/widget/ImageView;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"decorate", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    s[1] = int(2);
                    if s[0].i() != s[1].i() {
                        block = 29;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"appearance", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                29 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    s[1] = int(3);
                    if s[0].i() != s[1].i() {
                        block = 38;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"discover", c"Lapp/kabewe/engine/Discover;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Discover", c"render", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                38 => {
                    s[0] = int(13);
                    local[5] = s[0].clone();
                    s[0] = int(-2);
                    local[6] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    s[1] = int(1);
                    if s[0].i() != s[1].i() {
                        block = 778;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[1].p(), None)?;
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    local[7] = s[0].clone();
                    s[0] = local[7].clone();
                    s[1] = int(48);
                    env.call(Virtual, c"android/widget/LinearLayout", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[7].clone();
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
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"card",
                        c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[0].0],
                    )?;
                    local[8] = s[0].clone();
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
                    local[9] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[7].clone();
                    s[2] = local[8].clone();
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
                    s[1] = local[7].clone();
                    s[2] = local[9].clone();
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
                    s[1] = local[8].clone();
                    s[2] = env.text16("当前画面")?;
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
                    s[1] = env.alloc(c"app/kabewe/engine/DisplayFit$Preview")?;
                    s[2] = s[1].clone();
                    s[3] = local[0].clone();
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit$Preview",
                        c"<init>",
                        c"(Lapp/kabewe/engine/Home;)V",
                        Void,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Home", c"hero", c"Landroid/widget/ImageView;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"hero", c"Landroid/widget/ImageView;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"roundImage", c"(Landroid/widget/ImageView;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"hero", c"Landroid/widget/ImageView;", Object, s[2].p(), None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[3].p(), None)?;
                    if s[3].i() == 0 {
                        block = 100;
                        continue;
                    }
                    s[3] = int(298);
                    block = 102;
                    continue;
                }
                100 => {
                    s[3] = int(185);
                    block = 102;
                }
                102 => {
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
                    s[1] = local[0].clone();
                    s[2] = env.text16("")?;
                    s[3] = int(16);
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[4].p(), None)?;
                    s[4] = env.field(false, c"app/kabewe/engine/Theme", c"textPrimary", c"I", Int, s[4].p(), None)?;
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Home", c"title", c"Landroid/widget/TextView;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"title", c"Landroid/widget/TextView;", Object, s[2].p(), None)?;
                    s[3] = int(40);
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"preview", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[10] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(6);
                    if s[0].i() == s[1].i() {
                        block = 146;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[10].clone();
                    s[2] = env.text16("上一张")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind14",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[10].clone();
                    s[2] = env.text16("下一张")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind15",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    block = 146;
                }
                146 => {
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[2] = env.text16("调整当前图片")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind16",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[10].clone();
                    s[2] = env.text16("系统预览与应用")?;
                    s[3] = int(1);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind17",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[9].clone();
                    s[2] = env.text16("轮换间隔")?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"section",
                        c"(Landroid/widget/LinearLayout;Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = int(0);
                    local[11] = s[0].clone();
                    block = 169;
                }
                169 => {
                    s[0] = local[11].clone();
                    s[1] = int(6);
                    if s[0].i() >= s[1].i() {
                        block = 215;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[12] = s[0].clone();
                    s[0] = local[11].clone();
                    s[1] = int(3);
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    local[13] = s[0].clone();
                    s[0] = local[11].clone();
                    local[14] = s[0].clone();
                    block = 183;
                }
                183 => {
                    s[0] = local[14].clone();
                    s[1] = local[13].clone();
                    if s[0].i() >= s[1].i() {
                        block = 211;
                        continue;
                    }
                    s[0] = local[14].clone();
                    local[15] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[12].clone();
                    s[2] = env.field(true, c"app/kabewe/engine/Core", c"modes", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[14].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[3] = local[14].clone();
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[4].p(), None)?;
                    s[4] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[4].p(), &[])?;
                    if s[3].i() != s[4].i() {
                        block = 201;
                        continue;
                    }
                    s[3] = int(1);
                    block = 203;
                    continue;
                }
                201 => {
                    s[3] = int(0);
                    block = 203;
                }
                203 => {
                    s[4] = local[0].clone();
                    s[5] = local[15].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind18",
                        c"(Lapp/kabewe/engine/Home;I)Ljava/lang/Runnable;",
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
                    local[14] = int(local[14].i().wrapping_add(1));
                    block = 183;
                    continue;
                }
                211 => {
                    s[0] = local[13].clone();
                    local[11] = s[0].clone();
                    block = 169;
                    continue;
                }
                215 => {
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[12] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[12].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("自定义 · ")?;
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
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Core", c"duration", c"()Ljava/lang/String;", Object, s[3].p(), &[])?;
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
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[3].p(), &[])?;
                    s[4] = int(7);
                    if s[3].i() != s[4].i() {
                        block = 239;
                        continue;
                    }
                    s[3] = int(1);
                    block = 241;
                    continue;
                }
                239 => {
                    s[3] = int(0);
                    block = 241;
                }
                241 => {
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind19",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[12].clone();
                    s[2] = env.text16("按时段 · 均分全天")?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[3].p(), &[])?;
                    s[4] = int(6);
                    if s[3].i() != s[4].i() {
                        block = 256;
                        continue;
                    }
                    s[3] = int(1);
                    block = 258;
                    continue;
                }
                256 => {
                    s[3] = int(0);
                    block = 258;
                }
                258 => {
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind20",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    local[13] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("custom")?;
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
                    local[14] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                    local[15] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(6);
                    if s[0].i() == s[1].i() {
                        block = 361;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = env.text16("播放顺序")?;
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
                    s[1] = local[9].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[16] = s[0].clone();
                    s[0] = int(0);
                    local[17] = s[0].clone();
                    s[0] = int(3);
                    local[18] = s[0].clone();
                    block = 301;
                }
                301 => {
                    s[0] = local[17].clone();
                    s[1] = local[18].clone();
                    if s[0].i() >= s[1].i() {
                        block = 344;
                        continue;
                    }
                    s[0] = local[17].clone();
                    local[19] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[16].clone();
                    s[2] = int(3);
                    s[2] = env.array(Object, s[2].i(), Some(c"java/lang/String"))?;
                    s[3] = s[2].clone();
                    s[4] = int(0);
                    s[5] = env.text16("顺序循环")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = s[2].clone();
                    s[4] = int(1);
                    s[5] = env.text16("乱序循环")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = s[2].clone();
                    s[4] = int(2);
                    s[5] = env.text16("随机播放")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = local[17].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Core", c"sequence", c"()I", Int, s[3].p(), &[])?;
                    s[4] = local[17].clone();
                    if s[3].i() != s[4].i() {
                        block = 332;
                        continue;
                    }
                    s[3] = int(1);
                    block = 334;
                    continue;
                }
                332 => {
                    s[3] = int(0);
                    block = 334;
                }
                334 => {
                    s[4] = local[0].clone();
                    s[5] = local[19].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind21",
                        c"(Lapp/kabewe/engine/Home;I)Ljava/lang/Runnable;",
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
                    local[17] = int(local[17].i().wrapping_add(1));
                    s[0] = int(3);
                    local[18] = s[0].clone();
                    block = 301;
                    continue;
                }
                344 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"sequence", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(2);
                    if s[0].i() != s[1].i() {
                        block = 361;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = local[0].clone();
                    s[3] = env.text16("随机抽取，连续两张不重复。")?;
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
                    s[3] = int(32);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    block = 361;
                }
                361 => {
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = env.text16("播放范围")?;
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
                    s[1] = local[9].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[16] = s[0].clone();
                    s[0] = int(0);
                    local[17] = s[0].clone();
                    s[0] = int(2);
                    local[18] = s[0].clone();
                    block = 374;
                }
                374 => {
                    s[0] = local[17].clone();
                    s[1] = local[18].clone();
                    if s[0].i() >= s[1].i() {
                        block = 418;
                        continue;
                    }
                    s[0] = local[17].clone();
                    s[1] = int(1);
                    if s[0].i() != s[1].i() {
                        block = 383;
                        continue;
                    }
                    s[0] = int(1);
                    block = 385;
                    continue;
                }
                383 => {
                    s[0] = int(0);
                    block = 385;
                }
                385 => {
                    local[19] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[16].clone();
                    s[2] = local[19].clone();
                    if s[2].i() == 0 {
                        block = 393;
                        continue;
                    }
                    s[2] = env.text16("仅收藏")?;
                    block = 395;
                    continue;
                }
                393 => {
                    s[2] = env.text16("全库")?;
                    block = 395;
                }
                395 => {
                    s[3] = local[13].clone();
                    s[3] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[3].p(), &[])?;
                    if s[3].i() == 0 {
                        block = 406;
                        continue;
                    }
                    s[3] = local[14].clone();
                    if s[3].i() != 0 {
                        block = 406;
                        continue;
                    }
                    s[3] = local[19].clone();
                    s[4] = local[15].clone();
                    if s[3].i() != s[4].i() {
                        block = 406;
                        continue;
                    }
                    s[3] = int(1);
                    block = 408;
                    continue;
                }
                406 => {
                    s[3] = int(0);
                    block = 408;
                }
                408 => {
                    s[4] = local[0].clone();
                    s[5] = local[19].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind22",
                        c"(Lapp/kabewe/engine/Home;Z)Ljava/lang/Runnable;",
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
                    local[17] = int(local[17].i().wrapping_add(1));
                    s[0] = int(2);
                    local[18] = s[0].clone();
                    block = 374;
                    continue;
                }
                418 => {
                    s[0] = local[0].clone();
                    s[1] = local[16].clone();
                    s[2] = local[14].clone();
                    if s[2].i() == 0 {
                        block = 425;
                        continue;
                    }
                    s[2] = env.text16("编辑列表")?;
                    block = 427;
                    continue;
                }
                425 => {
                    s[2] = env.text16("自定义列表")?;
                    block = 427;
                }
                427 => {
                    s[3] = local[14].clone();
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind23",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[0] = local[13].clone();
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 455;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("正在轮播 · ")?;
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
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[3].p(), None)?;
                    s[4] = local[13].clone();
                    s[3] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Library",
                        c"label",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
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
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = int(1);
                    s[4] = local[0].clone();
                    s[5] = local[13].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind24",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Ljava/lang/Runnable;",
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
                    block = 455;
                }
                455 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"order", c"()Ljava/util/ArrayList;", Object, s[0].p(), &[])?;
                    local[18] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = env.text16("轮播判定条件")?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("orientFilter")?;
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
                    local[19] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = local[19].clone();
                    if s[2].i() == 0 {
                        block = 477;
                        continue;
                    }
                    s[2] = env.text16("按屏幕方向筛选壁纸 · 开")?;
                    block = 479;
                    continue;
                }
                477 => {
                    s[2] = env.text16("按屏幕方向筛选壁纸 · 关")?;
                    block = 479;
                }
                479 => {
                    s[3] = local[19].clone();
                    s[4] = env.alloc(c"app/kabewe/engine/Home$1")?;
                    s[5] = s[4].clone();
                    s[6] = local[0].clone();
                    env.call(Special, c"app/kabewe/engine/Home$1", c"<init>", c"(Lapp/kabewe/engine/Home;)V", Void, s[5].p(), &[s[6].0])?;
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
                    s[0] = int(0);
                    local[20] = s[0].clone();
                    s[0] = local[18].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[21] = s[0].clone();
                    block = 492;
                }
                492 => {
                    s[0] = local[21].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 511;
                        continue;
                    }
                    s[0] = local[21].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    local[22] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[22].clone();
                    s[1] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[1].p(), &[])?;
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"suits", c"(IZ)Z", Bool, s[0].p(), &[s[1].0, s[2].0])?;
                    if s[0].i() == 0 {
                        block = 509;
                        continue;
                    }
                    local[20] = int(local[20].i().wrapping_add(1));
                    block = 509;
                }
                509 => {
                    block = 492;
                    continue;
                }
                511 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"order", c"(Z)Ljava/util/ArrayList;", Object, s[0].p(), &[s[1].0])?;
                    local[21] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 523;
                        continue;
                    }
                    s[0] = env.text16("横屏")?;
                    block = 525;
                    continue;
                }
                523 => {
                    s[0] = env.text16("竖屏")?;
                    block = 525;
                }
                525 => {
                    local[22] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("anchor")?;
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
                    local[23] = s[0].clone();
                    s[0] = local[18].clone();
                    s[1] = local[23].clone();
                    s[1] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"contains", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 548;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[23].clone();
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"suits", c"(IZ)Z", Bool, s[0].p(), &[s[1].0, s[2].0])?;
                    if s[0].i() != 0 {
                        block = 548;
                        continue;
                    }
                    s[0] = int(1);
                    block = 550;
                    continue;
                }
                548 => {
                    s[0] = int(0);
                    block = 550;
                }
                550 => {
                    local[24] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = local[0].clone();
                    s[3] = local[19].clone();
                    if s[3].i() == 0 {
                        block = 604;
                        continue;
                    }
                    s[3] = local[20].clone();
                    if s[3].i() != 0 {
                        block = 575;
                        continue;
                    }
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = env.text16("当前方向 ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[22].clone();
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = env.text16(" 无适配图，已回退全部 ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[18].clone();
                    s[4] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[4].p(), &[])?;
                    s[3] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[3].p(), &[s[4].0])?;
                    s[4] = env.text16(" 张")?;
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
                    block = 616;
                    continue;
                }
                575 => {
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = env.text16("当前方向 ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[22].clone();
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = env.text16("：适配 ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[20].clone();
                    s[3] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[3].p(), &[s[4].0])?;
                    s[4] = env.text16(" 张 · 参与轮换 ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[21].clone();
                    s[4] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[4].p(), &[])?;
                    s[3] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[3].p(), &[s[4].0])?;
                    s[4] = env.text16(" 张")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[24].clone();
                    if s[4].i() == 0 {
                        block = 598;
                        continue;
                    }
                    s[4] = env.text16("（含当前手选 1 张）")?;
                    block = 600;
                    continue;
                }
                598 => {
                    s[4] = env.text16("")?;
                    block = 600;
                }
                600 => {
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
                    block = 616;
                    continue;
                }
                604 => {
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = env.text16("按屏幕方向筛选已关闭：两个方向共用全部 ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[18].clone();
                    s[4] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[4].p(), &[])?;
                    s[3] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[3].p(), &[s[4].0])?;
                    s[4] = env.text16(" 张")?;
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
                    block = 616;
                }
                616 => {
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
                    s[3] = int(44);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[19].clone();
                    if s[0].i() == 0 {
                        block = 637;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = local[0].clone();
                    s[3] = env.text16("方向变化时使用对应方向队列；当前方向无适配图时回退全部范围；手选当前图在目标方向优先保留。")?;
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
                    s[3] = int(32);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    block = 637;
                }
                637 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"mode", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(6);
                    if s[0].i() != s[1].i() {
                        block = 732;
                        continue;
                    }
                    s[0] = int(0);
                    local[25] = s[0].clone();
                    block = 645;
                }
                645 => {
                    s[0] = local[25].clone();
                    s[1] = int(12);
                    s[2] = local[21].clone();
                    s[2] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[2].p(), &[])?;
                    s[1] = env.call(Static, c"java/lang/Math", c"min", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    if s[0].i() >= s[1].i() {
                        block = 715;
                        continue;
                    }
                    s[0] = bits(86400);
                    s[1] = local[25].clone();
                    s[0] = bits(s[0].i().wrapping_mul(s[1].i()) as u64);
                    s[1] = local[21].clone();
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[1].p(), &[])?;
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    s[1] = int(1);
                    s[0] = bits(s[0].i().wrapping_sub(s[1].i()) as u64);
                    s[1] = local[21].clone();
                    s[1] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[1].p(), &[])?;
                    if s[1].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[0] = bits(s[0].i().wrapping_div(s[1].i()) as u64);
                    local[26] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[2] = local[0].clone();
                    s[3] = env.field(true, c"java/util/Locale", c"ROOT", c"Ljava/util/Locale;", Object, 0, None)?;
                    s[4] = env.text16("%02d:%02d:%02d    %s")?;
                    s[5] = int(4);
                    s[5] = env.array(Object, s[5].i(), Some(c"java/lang/Object"))?;
                    s[6] = s[5].clone();
                    s[7] = int(0);
                    s[8] = local[26].clone();
                    s[9] = int(3600);
                    if s[9].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[8] = bits(s[8].i().wrapping_div(s[9].i()) as u64);
                    s[8] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[8].0])?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(1);
                    s[8] = local[26].clone();
                    s[9] = int(60);
                    if s[9].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[8] = bits(s[8].i().wrapping_div(s[9].i()) as u64);
                    s[9] = int(60);
                    if s[9].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[8] = bits(s[8].i().wrapping_rem(s[9].i()) as u64);
                    s[8] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[8].0])?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(2);
                    s[8] = local[26].clone();
                    s[9] = int(60);
                    if s[9].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[8] = bits(s[8].i().wrapping_rem(s[9].i()) as u64);
                    s[8] = env.call(Static, c"java/lang/Integer", c"valueOf", c"(I)Ljava/lang/Integer;", Object, 0, &[s[8].0])?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(3);
                    s[8] = local[0].clone();
                    s[8] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[8].p(), None)?;
                    s[9] = local[21].clone();
                    s[10] = local[25].clone();
                    s[9] = env.call(Virtual, c"java/util/ArrayList", c"get", c"(I)Ljava/lang/Object;", Object, s[9].p(), &[s[10].0])?;
                    env.cast(s[9].p(), c"java/lang/Integer")?;
                    s[9] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[9].p(), &[])?;
                    s[8] = env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[8].p(), &[s[9].0])?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[3] = env.call(
                        Static,
                        c"java/lang/String",
                        c"format",
                        c"(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
                        Object,
                        0,
                        &[s[3].0, s[4].0, s[5].0],
                    )?;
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
                    s[3] = int(32);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[25] = int(local[25].i().wrapping_add(1));
                    block = 645;
                    continue;
                }
                715 => {
                    s[0] = local[21].clone();
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[0].p(), &[])?;
                    s[1] = int(12);
                    if s[0].i() <= s[1].i() {
                        block = 755;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[2] = local[0].clone();
                    s[3] = env.text16("仅显示前 12 个时段")?;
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
                    s[3] = int(32);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    block = 755;
                    continue;
                }
                732 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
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
                    local[25] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[2] = local[25].clone();
                    if s[2].i() == 0 {
                        block = 746;
                        continue;
                    }
                    s[2] = env.text16("双击换图 · 已开启")?;
                    block = 748;
                    continue;
                }
                746 => {
                    s[2] = env.text16("双击换图 · 已关闭")?;
                    block = 748;
                }
                748 => {
                    s[3] = local[25].clone();
                    s[4] = local[0].clone();
                    s[5] = local[25].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind25",
                        c"(Lapp/kabewe/engine/Home;Z)Ljava/lang/Runnable;",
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
                    block = 755;
                }
                755 => {
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = local[0].clone();
                    s[3] = env.alloc(c"java/lang/StringBuilder")?;
                    s[4] = s[3].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[4].p(), &[])?;
                    s[4] = env.text16("当前方向参与轮换 ")?;
                    s[3] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[3].p(),
                        &[s[4].0],
                    )?;
                    s[4] = local[21].clone();
                    s[4] = env.call(Virtual, c"java/util/ArrayList", c"size", c"()I", Int, s[4].p(), &[])?;
                    s[3] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[3].p(), &[s[4].0])?;
                    s[4] = env.text16(" 张   ·   桌面不可见时暂停绘制")?;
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
                    s[3] = int(44);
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
                778 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 880;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[1].p(), None)?;
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[7].clone();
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
                    s[1] = local[7].clone();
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
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("全部 ")?;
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
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[3].p(), None)?;
                    s[4] = int(0);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Library", c"filter", c"(Z)Ljava/util/BitSet;", Object, s[3].p(), &[s[4].0])?;
                    s[3] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[3].p(), &[])?;
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[3].p(), None)?;
                    if s[3].i() != 0 {
                        block = 817;
                        continue;
                    }
                    s[3] = int(1);
                    block = 819;
                    continue;
                }
                817 => {
                    s[3] = int(0);
                    block = 819;
                }
                819 => {
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind26",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[8].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("收藏 ")?;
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
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[3].p(), None)?;
                    s[4] = int(1);
                    s[3] = env.call(Virtual, c"app/kabewe/engine/Library", c"filter", c"(Z)Ljava/util/BitSet;", Object, s[3].p(), &[s[4].0])?;
                    s[3] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[3].p(), &[])?;
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[3].p(), None)?;
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind27",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[7].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[9] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = env.text16("本地选图")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind28",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[9].clone();
                    s[2] = env.text16("文件夹建册")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind29",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[9].clone();
                    s[2] = env.text16("更多图源")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind30",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[9].clone();
                    s[2] = env.text16("二次元发现")?;
                    s[3] = int(1);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind31",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    block = 880;
                }
                880 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"tools", c"(Landroid/widget/LinearLayout;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 892;
                        continue;
                    }
                    s[0] = env.text16("正在处理图片…")?;
                    local[1] = s[0].clone();
                    block = 924;
                    continue;
                }
                892 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 912;
                        continue;
                    }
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
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[1].p(), &[])?;
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(" 张 · 按返回键退出多选")?;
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
                    local[1] = s[0].clone();
                    block = 924;
                    continue;
                }
                912 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 919;
                        continue;
                    }
                    s[0] = env.text16("点按进入调度 · 长按多选 · 点 ⋯ 查看详情与编辑")?;
                    block = 922;
                    continue;
                }
                919 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    block = 922;
                }
                922 => {
                    local[1] = s[0].clone();
                    block = 924;
                }
                924 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[3] = int(13);
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[4].p(), None)?;
                    s[4] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[4].p(), None)?;
                    s[1] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0, s[4].0],
                    )?;
                    env.field(false, c"app/kabewe/engine/Home", c"status", c"Landroid/widget/TextView;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"status", c"Landroid/widget/TextView;", Object, s[2].p(), None)?;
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
                    s[1] = local[0].clone();
                    s[2] = int(0);
                    s[1] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[1].p(), &[s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"grid", c"Landroid/widget/LinearLayout;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"grid", c"Landroid/widget/LinearLayout;", Object, s[2].p(), None)?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Library", c"filter", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    local[7] = s[0].clone();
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
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[1].p(), None)?;
                    s[2] = local[7].clone();
                    s[2] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[2].p(), &[])?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[3].p(), None)?;
                    s[4] = env.text16("perPage")?;
                    s[5] = int(30);
                    s[3] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getInt",
                        c"(Ljava/lang/String;I)I",
                        Int,
                        s[3].p(),
                        &[s[4].0, s[5].0],
                    )?;
                    s[4] = local[0].clone();
                    s[4] = env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[4].p(), None)?;
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Policy",
                        c"grid",
                        c"(IZIII)J",
                        Long,
                        0,
                        &[s[0].0, s[1].0, s[2].0, s[3].0, s[4].0],
                    )?;
                    local[8] = s[0].clone();
                    s[0] = local[8].clone();
                    s[1] = int(48);
                    s[0] = bits((s[0].0 as u64).wrapping_shr(s[1].i() as u32) as u64);
                    s[0] = int(s[0].l() as i32);
                    local[10] = s[0].clone();
                    s[0] = local[8].clone();
                    s[1] = int(32);
                    s[0] = bits((s[0].0 as u64).wrapping_shr(s[1].i() as u32) as u64);
                    s[0] = int(s[0].l() as i32);
                    s[1] = bits(65535);
                    s[0] = bits((s[0].i() & s[1].i()) as u64);
                    local[11] = s[0].clone();
                    s[0] = local[8].clone();
                    s[1] = int(16);
                    s[0] = bits((s[0].0 as u64).wrapping_shr(s[1].i() as u32) as u64);
                    s[0] = int(s[0].l() as i32);
                    s[1] = bits(65535);
                    s[0] = bits((s[0].i() & s[1].i()) as u64);
                    local[12] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[8].clone();
                    s[1] = int(s[1].l() as i32);
                    s[2] = bits(65535);
                    s[1] = bits((s[1].i() & s[2].i()) as u64);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[12].clone();
                    s[1] = int(1);
                    if s[0].i() <= s[1].i() {
                        block = 1045;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"grid", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[13] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[13].clone();
                    s[2] = env.text16("上一页")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind32",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[13].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[3].p(), None)?;
                    s[4] = int(1);
                    s[3] = bits(s[3].i().wrapping_add(s[4].i()) as u64);
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[3] = env.text16(" / ")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = local[12].clone();
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind33",
                        c"(Lapp/kabewe/engine/Home;)Ljava/lang/Runnable;",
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
                    s[1] = local[13].clone();
                    s[2] = env.text16("下一页")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[12].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind34",
                        c"(Lapp/kabewe/engine/Home;I)Ljava/lang/Runnable;",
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
                    block = 1045;
                }
                1045 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[7].clone();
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
                    local[13] = s[0].clone();
                    s[0] = int(-1);
                    local[14] = s[0].clone();
                    s[0] = int(0);
                    local[15] = s[0].clone();
                    block = 1056;
                }
                1056 => {
                    s[0] = local[13].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 1348;
                        continue;
                    }
                    s[0] = local[13].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"java/lang/Integer")?;
                    s[0] = env.call(Virtual, c"java/lang/Integer", c"intValue", c"()I", Int, s[0].p(), &[])?;
                    local[16] = s[0].clone();
                    s[0] = local[14].clone();
                    s[1] = local[3].clone();
                    if s[1].i() == 0 {
                        block = 1070;
                        continue;
                    }
                    s[1] = int(1);
                    block = 1072;
                    continue;
                }
                1070 => {
                    s[1] = int(0);
                    block = 1072;
                }
                1072 => {
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    local[14] = s[0].clone();
                    s[0] = local[14].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[1].p(), None)?;
                    s[2] = local[11].clone();
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    if s[0].i() < s[1].i() {
                        block = 1346;
                        continue;
                    }
                    s[0] = local[14].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[1].p(), None)?;
                    s[2] = local[3].clone();
                    if s[2].i() == 0 {
                        block = 1088;
                        continue;
                    }
                    s[2] = int(1);
                    block = 1090;
                    continue;
                }
                1088 => {
                    s[2] = int(0);
                    block = 1090;
                }
                1090 => {
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    s[2] = local[11].clone();
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    if s[0].i() < s[1].i() {
                        block = 1096;
                        continue;
                    }
                    block = 1348;
                    continue;
                }
                1096 => {
                    s[0] = local[15].clone();
                    s[1] = int(1);
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    local[17] = s[0].clone();
                    s[0] = local[15].clone();
                    s[1] = local[10].clone();
                    if s[1].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[0] = bits(s[0].i().wrapping_rem(s[1].i()) as u64);
                    if s[0].i() != 0 {
                        block = 1110;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"grid", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[4] = s[0].clone();
                    block = 1110;
                }
                1110 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[0] =
                        env.call(Virtual, c"app/kabewe/engine/Home", c"box", c"(Z)Landroid/widget/LinearLayout;", Object, s[0].p(), &[s[1].0])?;
                    local[18] = s[0].clone();
                    s[0] = local[18].clone();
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
                    s[1] = local[4].clone();
                    s[2] = local[18].clone();
                    s[3] = local[6].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = env.alloc(c"android/widget/ImageView")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    env.call(Special, c"android/widget/ImageView", c"<init>", c"(Landroid/content/Context;)V", Void, s[1].p(), &[s[2].0])?;
                    local[19] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[19].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"roundImage", c"(Landroid/widget/ImageView;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[19].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[16].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[1].p(), &[s[2].0])?;
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setContentDescription",
                        c"(Ljava/lang/CharSequence;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[18].clone();
                    s[2] = local[19].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"wide", c"Z", Bool, s[3].p(), None)?;
                    if s[3].i() == 0 {
                        block = 1147;
                        continue;
                    }
                    s[3] = int(158);
                    block = 1149;
                    continue;
                }
                1147 => {
                    s[3] = int(116);
                    block = 1149;
                }
                1149 => {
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
                    s[1] = local[19].clone();
                    s[2] = local[16].clone();
                    s[3] = local[3].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"bind",
                        c"(Landroid/widget/ImageView;IZ)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
                    s[1] = env.text16("fitThumb")?;
                    s[2] = local[3].clone();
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
                        block = 1166;
                        continue;
                    }
                    s[0] = local[19].clone();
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
                    block = 1166;
                }
                1166 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 1182;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[1] = local[16].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"get", c"(I)Z", Bool, s[0].p(), &[s[1].0])?;
                    if s[0].i() == 0 {
                        block = 1182;
                        continue;
                    }
                    s[0] = local[18].clone();
                    s[1] = local[0].clone();
                    s[2] = local[3].clone();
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
                    block = 1182;
                }
                1182 => {
                    s[0] = local[19].clone();
                    s[1] = local[0].clone();
                    s[2] = local[16].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind35",
                        c"(Lapp/kabewe/engine/Home;I)Landroid/view/View$OnLongClickListener;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setOnLongClickListener",
                        c"(Landroid/view/View$OnLongClickListener;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[19].clone();
                    s[1] = local[0].clone();
                    s[2] = local[16].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind36",
                        c"(Lapp/kabewe/engine/Home;I)Landroid/view/View$OnClickListener;",
                        Object,
                        0,
                        &[s[1].0, s[2].0],
                    )?;
                    env.call(
                        Virtual,
                        c"android/widget/ImageView",
                        c"setOnClickListener",
                        c"(Landroid/view/View$OnClickListener;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[18].clone();
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"row",
                        c"(Landroid/widget/LinearLayout;)Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[20] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"stars", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    s[1] = local[16].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"get", c"(I)Z", Bool, s[0].p(), &[s[1].0])?;
                    local[21] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[2].p(), None)?;
                    if s[2].i() == 0 {
                        block = 1219;
                        continue;
                    }
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[2].p(), None)?;
                    s[3] = local[16].clone();
                    s[2] = env.call(Virtual, c"java/util/BitSet", c"get", c"(I)Z", Bool, s[2].p(), &[s[3].0])?;
                    if s[2].i() == 0 {
                        block = 1219;
                        continue;
                    }
                    s[2] = env.text16("✓ ")?;
                    block = 1221;
                    continue;
                }
                1219 => {
                    s[2] = env.text16("")?;
                    block = 1221;
                }
                1221 => {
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
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[3] = local[16].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Core", c"name", c"(I)Ljava/lang/String;", Object, s[2].p(), &[s[3].0])?;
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
                    s[2] = local[5].clone();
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
                    local[22] = s[0].clone();
                    s[0] = local[22].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setSingleLine", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[22].clone();
                    s[1] =
                        env.field(true, c"android/text/TextUtils$TruncateAt", c"END", c"Landroid/text/TextUtils$TruncateAt;", Object, 0, None)?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setEllipsize",
                        c"(Landroid/text/TextUtils$TruncateAt;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[20].clone();
                    s[2] = local[22].clone();
                    s[3] = int(44);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[22].clone();
                    s[1] = local[19].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind37",
                        c"(Landroid/widget/ImageView;)Landroid/view/View$OnClickListener;",
                        Object,
                        0,
                        &[s[1].0],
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
                    s[0] = local[21].clone();
                    if s[0].i() == 0 {
                        block = 1253;
                        continue;
                    }
                    s[0] = env.text16("★")?;
                    block = 1255;
                    continue;
                }
                1253 => {
                    s[0] = env.text16("☆")?;
                    block = 1255;
                }
                1255 => {
                    local[23] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[0].p(), None)?;
                    local[24] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[23].clone();
                    s[2] = int(22);
                    s[3] = local[21].clone();
                    if s[3].i() == 0 {
                        block = 1268;
                        continue;
                    }
                    s[3] = local[24].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"accentStart", c"I", Int, s[3].p(), None)?;
                    block = 1271;
                    continue;
                }
                1268 => {
                    s[3] = local[24].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[3].p(), None)?;
                    block = 1271;
                }
                1271 => {
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[25] = s[0].clone();
                    s[0] = local[25].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[25].clone();
                    s[1] = local[21].clone();
                    if s[1].i() == 0 {
                        block = 1282;
                        continue;
                    }
                    s[1] = env.text16("取消收藏")?;
                    block = 1284;
                    continue;
                }
                1282 => {
                    s[1] = env.text16("收藏")?;
                    block = 1284;
                }
                1284 => {
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setContentDescription",
                        c"(Ljava/lang/CharSequence;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[25].clone();
                    s[1] = local[0].clone();
                    s[2] = local[16].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind38",
                        c"(Lapp/kabewe/engine/Home;I)Landroid/view/View$OnClickListener;",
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 1304;
                        continue;
                    }
                    s[0] = local[20].clone();
                    s[1] = local[25].clone();
                    s[2] = local[0].clone();
                    s[3] = int(44);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[4] = int(44);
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
                    block = 1304;
                }
                1304 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 1337;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = env.text16("⋯")?;
                    s[2] = int(22);
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"textSecondary", c"I", Int, s[3].p(), None)?;
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"text",
                        c"(Ljava/lang/String;II)Landroid/widget/TextView;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    local[26] = s[0].clone();
                    s[0] = local[26].clone();
                    s[1] = int(17);
                    env.call(Virtual, c"android/widget/TextView", c"setGravity", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[26].clone();
                    s[1] = env.text16("图片详情与操作")?;
                    env.call(
                        Virtual,
                        c"android/widget/TextView",
                        c"setContentDescription",
                        c"(Ljava/lang/CharSequence;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[26].clone();
                    s[1] = local[0].clone();
                    s[2] = local[16].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind39",
                        c"(Lapp/kabewe/engine/Home;I)Landroid/view/View$OnClickListener;",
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
                    s[0] = local[20].clone();
                    s[1] = local[26].clone();
                    s[2] = local[0].clone();
                    s[3] = int(44);
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"dp", c"(I)I", Int, s[2].p(), &[s[3].0])?;
                    s[3] = local[0].clone();
                    s[4] = int(44);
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
                    block = 1337;
                }
                1337 => {
                    s[0] = local[17].clone();
                    local[15] = s[0].clone();
                    s[0] = int(1);
                    local[3] = s[0].clone();
                    s[0] = int(13);
                    local[5] = s[0].clone();
                    s[0] = int(-2);
                    local[6] = s[0].clone();
                    block = 1346;
                }
                1346 => {
                    block = 1056;
                    continue;
                }
                1348 => {
                    s[0] = local[15].clone();
                    if s[0].i() != 0 {
                        block = 1371;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"grid", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Library", c"adding", c"Z", Bool, s[3].p(), None)?;
                    if s[3].i() == 0 {
                        block = 1361;
                        continue;
                    }
                    s[3] = env.text16("图库中没有其他可添加的图片。")?;
                    block = 1363;
                    continue;
                }
                1361 => {
                    s[3] = env.text16("当前范围暂无图片，可调整搜索或添加图片。")?;
                    block = 1363;
                }
                1363 => {
                    s[4] = int(15);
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
                    s[3] = int(90);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    block = 1371;
                }
                1371 => {
                    s[0] = local[15].clone();
                    s[1] = int(1);
                    s[0] = bits(s[0].i().wrapping_add(s[1].i()) as u64);
                    local[16] = s[0].clone();
                    s[0] = local[15].clone();
                    s[1] = local[10].clone();
                    if s[1].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[0] = bits(s[0].i().wrapping_rem(s[1].i()) as u64);
                    if s[0].i() == 0 {
                        block = 1391;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[4].clone();
                    s[2] = env.alloc(c"android/view/View")?;
                    s[3] = s[2].clone();
                    s[4] = local[0].clone();
                    env.call(Special, c"android/view/View", c"<init>", c"(Landroid/content/Context;)V", Void, s[3].p(), &[s[4].0])?;
                    s[3] = int(1);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"add",
                        c"(Landroid/widget/LinearLayout;Landroid/view/View;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[16].clone();
                    local[15] = s[0].clone();
                    block = 1393;
                    continue;
                }
                1391 => {
                    return Ok(bits(0));
                }
                1393 => {
                    block = 1371;
                    continue;
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.previousWallpaper()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_previousWallpaper__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = int(-1);
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"step", c"(IZ)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"preview", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.nextWallpaper()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_nextWallpaper__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = int(1);
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                    env.call(Virtual, c"app/kabewe/engine/Core", c"step", c"(IZ)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"preview", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.editWallpaper()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_editWallpaper__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"displayed", c"I", Int, s[0].p(), None)?;
                    local[1] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = int(3);
                    if s[0].i() < s[1].i() {
                        block = 11;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(Static, c"app/kabewe/engine/DisplayFit", c"edit", c"(Lapp/kabewe/engine/Home;I)V", Void, 0, &[s[0].0, s[1].0])?;
                    block = 15;
                    continue;
                }
                11 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("内置场景会按屏幕尺寸绘制。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 15;
                }
                15 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.selectInterval(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_selectInterval__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[],
                    )?;
                    s[3] = env.text16("mode")?;
                    s[4] = local[1].clone();
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.useDaySchedule()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_useDaySchedule__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[],
                    )?;
                    s[3] = env.text16("mode")?;
                    s[4] = int(6);
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.chooseSequence(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_chooseSequence__I(env: Env, this: usize, a0: i32) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"edit",
                        c"()Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[],
                    )?;
                    s[3] = env.text16("mix")?;
                    s[4] = local[1].clone();
                    s[5] = int(1);
                    if s[4].i() != s[5].i() {
                        block = 18;
                        continue;
                    }
                    s[4] = int(1);
                    block = 20;
                    continue;
                }
                18 => {
                    s[4] = int(0);
                    block = 20;
                }
                20 => {
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putBoolean",
                        c"(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[s[3].0, s[4].0],
                    )?;
                    s[3] = env.text16("random")?;
                    s[4] = local[1].clone();
                    s[5] = int(2);
                    if s[4].i() != s[5].i() {
                        block = 28;
                        continue;
                    }
                    s[4] = int(1);
                    block = 30;
                    continue;
                }
                28 => {
                    s[4] = int(0);
                    block = 30;
                }
                30 => {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.setFavoritesOnly(Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_setFavoritesOnly__Z(env: Env, this: usize, a0: u8) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    if s[0].i() == 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"stars", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 12;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = env.text16("请先在图库收藏壁纸。")?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 35;
                    continue;
                }
                12 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[2].p(), &[])?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[1].p(), &[s[2].0])?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[2].p(), None)?;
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
                    s[2] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = env.text16("only")?;
                    s[4] = local[1].clone();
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    block = 35;
                }
                35 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.openAlbum(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_openAlbum__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.toggleDoubleTap(Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_toggleDoubleTap__Z(env: Env, this: usize, a0: u8) -> () {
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
                    s[1] = env.text16("tap")?;
                    s[2] = local[1].clone();
                    if s[2].i() != 0 {
                        block = 10;
                        continue;
                    }
                    s[2] = int(1);
                    block = 12;
                    continue;
                }
                10 => {
                    s[2] = int(0);
                    block = 12;
                }
                12 => {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.showAll()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_showAll__(env: Env, this: usize) -> () {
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
                    env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.showFavorites()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_showFavorites__(env: Env, this: usize) -> () {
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
                    env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.chooseImages()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_chooseImages__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 5;
                        continue;
                    }
                    return Ok(bits(0));
                }
                5 => {
                    s[0] = local[0].clone();
                    s[1] = env.alloc(c"android/content/Intent")?;
                    s[2] = s[1].clone();
                    s[3] = env.text16("android.intent.action.OPEN_DOCUMENT")?;
                    env.call(Special, c"android/content/Intent", c"<init>", c"(Ljava/lang/String;)V", Void, s[2].p(), &[s[3].0])?;
                    s[2] = env.text16("android.intent.category.OPENABLE")?;
                    s[1] = env.call(
                        Virtual,
                        c"android/content/Intent",
                        c"addCategory",
                        c"(Ljava/lang/String;)Landroid/content/Intent;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16("image/*")?;
                    s[1] = env.call(
                        Virtual,
                        c"android/content/Intent",
                        c"setType",
                        c"(Ljava/lang/String;)Landroid/content/Intent;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[2] = env.text16("android.intent.extra.ALLOW_MULTIPLE")?;
                    s[3] = int(1);
                    s[1] = env.call(
                        Virtual,
                        c"android/content/Intent",
                        c"putExtra",
                        c"(Ljava/lang/String;Z)Landroid/content/Intent;",
                        Object,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    s[2] = int(8);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"startActivityForResult",
                        c"(Landroid/content/Intent;I)V",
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
// Home.chooseFolder()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_chooseFolder__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Static, c"app/kabewe/engine/Folder", c"choose", c"(Lapp/kabewe/engine/Home;)V", Void, 0, &[s[0].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.openSettings()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_openSettings__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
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
// Home.previousPage()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_previousPage__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[2].p(), None)?;
                    s[3] = int(1);
                    s[2] = bits(s[2].i().wrapping_sub(s[3].i()) as u64);
                    s[1] = env.call(Static, c"java/lang/Math", c"max", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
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
// Home.firstPage()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_firstPage__(env: Env, this: usize) -> () {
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
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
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
// Home.nextPage(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_nextPage__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[1] = local[1].clone();
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[2].p(), None)?;
                    s[3] = int(1);
                    s[2] = bits(s[2].i().wrapping_add(s[3].i()) as u64);
                    s[1] = env.call(Static, c"java/lang/Math", c"min", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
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
// Home.beginSelection(ILandroid/view/View;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_beginSelection__ILandroid_view_View_2(env: Env, this: usize, a0: i32, a1: usize) -> u8 {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"selected", c"Ljava/util/BitSet;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"java/util/BitSet", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    s[0] = int(1);
                    return Ok(s[0].clone());
                }
                _ => unreachable!(),
            }
        }
    })());
    result as u8
}
// Home.openOrToggle(ILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_openOrToggle__ILandroid_view_View_2(env: Env, this: usize, a0: i32, a1: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"toggle", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 18;
                    continue;
                }
                10 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Core", c"select", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"app/kabewe/engine/Home", c"go", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    block = 18;
                }
                18 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.toggleFavorite(ILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_toggleFavorite__ILandroid_view_View_2(env: Env, this: usize, a0: i32, a1: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"stars", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    local[3] = s[0].clone();
                    s[0] = local[3].clone();
                    s[1] = local[1].clone();
                    env.call(Virtual, c"java/util/BitSet", c"flip", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"current", c"(Z)I", Int, s[0].p(), &[s[1].0])?;
                    local[5] = s[0].clone();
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[0].p(), None)?;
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
                        block = 40;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 40;
                        continue;
                    }
                    s[0] = int(1);
                    local[7] = s[0].clone();
                    block = 40;
                }
                40 => {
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
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.showDetails(ILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_showDetails__ILandroid_view_View_2(env: Env, this: usize, a0: i32, a1: usize) -> () {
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
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"details", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.roundImage(Landroid/widget/ImageView;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_roundImage__Landroid_widget_ImageView_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[1].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Theme", c"bgSurface2", c"I", Int, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[3] = local[0].clone();
                    s[3] = env.field(false, c"app/kabewe/engine/Home", c"skin", c"Lapp/kabewe/engine/Theme;", Object, s[3].p(), None)?;
                    s[3] = env.field(false, c"app/kabewe/engine/Theme", c"tileRadiusDp", c"I", Int, s[3].p(), None)?;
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
                        c"android/widget/ImageView",
                        c"setBackground",
                        c"(Landroid/graphics/drawable/Drawable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[0] = local[1].clone();
                    s[1] = int(1);
                    env.call(Virtual, c"android/widget/ImageView", c"setClipToOutline", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.message(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_message__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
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
                    s[1] = env.text16("提示")?;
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
                        c"setMessage",
                        c"(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("知道了")?;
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
                    env.call(Virtual, c"app/kabewe/engine/Sheet$Builder", c"show", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.onDestroy()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_onDestroy__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"discover", c"Lapp/kabewe/engine/Discover;", Object, s[0].p(), None)?;
                    s[1] = s[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Discover", c"token", c"I", Int, s[1].p(), None)?;
                    s[2] = int(1);
                    s[1] = bits(s[1].i().wrapping_add(s[2].i()) as u64);
                    env.field(false, c"app/kabewe/engine/Discover", c"token", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = env.alloc(c"java/util/HashSet")?;
                    s[1] = s[0].clone();
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"sheets", c"Ljava/util/HashSet;", Object, s[2].p(), None)?;
                    env.call(Special, c"java/util/HashSet", c"<init>", c"(Ljava/util/Collection;)V", Void, s[1].p(), &[s[2].0])?;
                    s[0] = env.call(Virtual, c"java/util/HashSet", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                    local[1] = s[0].clone();
                    block = 18;
                }
                18 => {
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 27;
                        continue;
                    }
                    s[0] = local[1].clone();
                    s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                    env.cast(s[0].p(), c"app/kabewe/engine/Sheet")?;
                    env.call(Virtual, c"app/kabewe/engine/Sheet", c"dismiss", c"()V", Void, s[0].p(), &[])?;
                    block = 18;
                    continue;
                }
                27 => {
                    s[0] = local[0].clone();
                    env.call(Special, c"android/app/Activity", c"onDestroy", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.onSaveInstanceState(Landroid/os/Bundle;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_onSaveInstanceState__Landroid_os_Bundle_2(env: Env, this: usize, a0: usize) -> () {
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
                    env.call(Special, c"android/app/Activity", c"onSaveInstanceState", c"(Landroid/os/Bundle;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    s[1] = env.text16("tab")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[2].p(), None)?;
                    env.call(Virtual, c"android/os/Bundle", c"putInt", c"(Ljava/lang/String;I)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[1].clone();
                    s[1] = env.text16("stars")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[2].p(), None)?;
                    env.call(Virtual, c"android/os/Bundle", c"putBoolean", c"(Ljava/lang/String;Z)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    s[0] = local[1].clone();
                    s[1] = env.text16("group")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    env.call(
                        Virtual,
                        c"android/os/Bundle",
                        c"putString",
                        c"(Ljava/lang/String;Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = local[1].clone();
                    s[1] = env.text16("search")?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[2].p(), None)?;
                    s[2] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[2].p(), None)?;
                    env.call(
                        Virtual,
                        c"android/os/Bundle",
                        c"putString",
                        c"(Ljava/lang/String;Ljava/lang/String;)V",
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
// Home.onBackPressed()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_onBackPressed__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.call(Virtual, c"app/kabewe/engine/Home", c"go", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                8 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"editing", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 18;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = env.text16("")?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"finish", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                18 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 31;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = env.text16("")?;
                    env.field(false, c"app/kabewe/engine/Library", c"query", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    block = 45;
                    continue;
                }
                31 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"java/lang/String", c"isEmpty", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 40;
                        continue;
                    }
                    s[0] = local[0].clone();
                    env.call(Special, c"android/app/Activity", c"onBackPressed", c"()V", Void, s[0].p(), &[])?;
                    block = 45;
                    continue;
                }
                40 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = env.text16("")?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 45;
                }
                45 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.apply()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_apply__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 1usize;
        loop {
            let run = (|| -> R {
                loop {
                    match block {
                        1 => {
                            s[0] = local[0].clone();
                            s[1] = env.alloc(c"android/content/Intent")?;
                            s[2] = s[1].clone();
                            s[3] = env.text16("android.service.wallpaper.CHANGE_LIVE_WALLPAPER")?;
                            env.call(Special, c"android/content/Intent", c"<init>", c"(Ljava/lang/String;)V", Void, s[2].p(), &[s[3].0])?;
                            s[2] = env.text16("android.service.wallpaper.extra.LIVE_WALLPAPER_COMPONENT")?;
                            s[3] = env.alloc(c"android/content/ComponentName")?;
                            s[4] = s[3].clone();
                            s[5] = local[0].clone();
                            s[6] = env.class(c"app/kabewe/engine/Walls")?;
                            env.call(
                                Special,
                                c"android/content/ComponentName",
                                c"<init>",
                                c"(Landroid/content/Context;Ljava/lang/Class;)V",
                                Void,
                                s[4].p(),
                                &[s[5].0, s[6].0],
                            )?;
                            s[1] = env.call(
                                Virtual,
                                c"android/content/Intent",
                                c"putExtra",
                                c"(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;",
                                Object,
                                s[1].p(),
                                &[s[2].0, s[3].0],
                            )?;
                            env.call(
                                Virtual,
                                c"app/kabewe/engine/Home",
                                c"startActivity",
                                c"(Landroid/content/Intent;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 15;
                        }
                        15 => {
                            block = 22;
                            continue;
                        }
                        17 => {
                            local[1] = s[0].clone();
                            s[0] = local[0].clone();
                            s[1] = env.text16("请在系统动态壁纸中选择 Kabewe 引擎。")?;
                            env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                            block = 22;
                        }
                        22 => {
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
            if (1..15).contains(&block) && env.instance(ex.p(), c"android/content/ActivityNotFoundException")? {
                s[0] = ex;
                block = 17;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Home.onActivityResult(IILandroid/content/Intent;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_onActivityResult__IILandroid_content_Intent_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: usize,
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
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    env.call(
                        Special,
                        c"android/app/Activity",
                        c"onActivityResult",
                        c"(IILandroid/content/Intent;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[1].clone();
                    s[1] = int(81);
                    if s[0].i() != s[1].i() {
                        block = 22;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = int(-1);
                    if s[0].i() != s[1].i() {
                        block = 22;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].p() == 0 {
                        block = 22;
                        continue;
                    }
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"android/content/Intent", c"getData", c"()Landroid/net/Uri;", Object, s[0].p(), &[])?;
                    if s[0].p() == 0 {
                        block = 22;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[1] = local[3].clone();
                    s[1] = env.call(Virtual, c"android/content/Intent", c"getData", c"()Landroid/net/Uri;", Object, s[1].p(), &[])?;
                    env.call(
                        Static,
                        c"app/kabewe/engine/Folder",
                        c"load",
                        c"(Lapp/kabewe/engine/Home;Landroid/net/Uri;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    return Ok(bits(0));
                }
                22 => {
                    s[0] = local[1].clone();
                    s[1] = int(8);
                    if s[0].i() != s[1].i() {
                        block = 31;
                        continue;
                    }
                    s[0] = local[2].clone();
                    s[1] = int(-1);
                    if s[0].i() != s[1].i() {
                        block = 31;
                        continue;
                    }
                    s[0] = local[3].clone();
                    if s[0].p() != 0 {
                        block = 33;
                        continue;
                    }
                    block = 31;
                }
                31 => {
                    return Ok(bits(0));
                }
                33 => {
                    s[0] = env.alloc(c"java/util/ArrayList")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/util/ArrayList", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    local[4] = s[0].clone();
                    s[0] = local[3].clone();
                    s[0] =
                        env.call(Virtual, c"android/content/Intent", c"getClipData", c"()Landroid/content/ClipData;", Object, s[0].p(), &[])?;
                    local[5] = s[0].clone();
                    s[0] = local[5].clone();
                    if s[0].p() == 0 {
                        block = 63;
                        continue;
                    }
                    s[0] = int(0);
                    local[6] = s[0].clone();
                    block = 45;
                }
                45 => {
                    s[0] = local[6].clone();
                    s[1] = local[5].clone();
                    s[1] = env.call(Virtual, c"android/content/ClipData", c"getItemCount", c"()I", Int, s[1].p(), &[])?;
                    s[2] = int(60);
                    s[1] = env.call(Static, c"java/lang/Math", c"min", c"(II)I", Int, 0, &[s[1].0, s[2].0])?;
                    if s[0].i() >= s[1].i() {
                        block = 61;
                        continue;
                    }
                    s[0] = local[4].clone();
                    s[1] = local[5].clone();
                    s[2] = local[6].clone();
                    s[1] = env.call(
                        Virtual,
                        c"android/content/ClipData",
                        c"getItemAt",
                        c"(I)Landroid/content/ClipData$Item;",
                        Object,
                        s[1].p(),
                        &[s[2].0],
                    )?;
                    s[1] = env.call(Virtual, c"android/content/ClipData$Item", c"getUri", c"()Landroid/net/Uri;", Object, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    local[6] = int(local[6].i().wrapping_add(1));
                    block = 45;
                    continue;
                }
                61 => {
                    block = 72;
                    continue;
                }
                63 => {
                    s[0] = local[3].clone();
                    s[0] = env.call(Virtual, c"android/content/Intent", c"getData", c"()Landroid/net/Uri;", Object, s[0].p(), &[])?;
                    if s[0].p() == 0 {
                        block = 72;
                        continue;
                    }
                    s[0] = local[4].clone();
                    s[1] = local[3].clone();
                    s[1] = env.call(Virtual, c"android/content/Intent", c"getData", c"()Landroid/net/Uri;", Object, s[1].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/util/ArrayList", c"add", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                    s[0] = bits(0);
                    block = 72;
                }
                72 => {
                    s[0] = local[0].clone();
                    s[1] = int(-1);
                    s[2] = local[4].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"load", c"(ILjava/util/ArrayList;)V", Void, s[0].p(), &[s[1].0, s[2].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.load(ILjava/util/ArrayList;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_load__ILjava_util_ArrayList_2(env: Env, this: usize, a0: i32, a1: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 5] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        local[2] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"discover", c"Lapp/kabewe/engine/Discover;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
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
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[0].p(), None)?;
                    local[3] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"status", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = env.text16("正在获取并检查图片…")?;
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[1].clone();
                    local[4] = s[0].clone();
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"NET", c"Ljava/util/concurrent/ExecutorService;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[2] = local[4].clone();
                    s[3] = local[2].clone();
                    s[4] = local[3].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"bind40",
                        c"(Lapp/kabewe/engine/Home;ILjava/util/ArrayList;Ljava/lang/String;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0, s[4].0],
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
// Home.importImages(ILjava/util/ArrayList;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_importImages__ILjava_util_ArrayList_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 17] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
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
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                            s[0] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[0].p(), &[])?;
                            local[8] = s[0].clone();
                            s[0] = env.alloc(c"java/util/BitSet")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"java/util/BitSet", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            local[9] = s[0].clone();
                            s[0] = int(-1);
                            local[10] = s[0].clone();
                            s[0] = int(0);
                            local[11] = s[0].clone();
                            s[0] = local[1].clone();
                            if s[0].i() < 0 {
                                block = 103;
                                continue;
                            }
                            block = 16;
                        }
                        16 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[1] = local[1].clone();
                            s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"fetch", c"(I)I", Int, s[0].p(), &[s[1].0])?;
                            local[10] = s[0].clone();
                            s[0] = local[9].clone();
                            s[1] = local[10].clone();
                            env.call(Virtual, c"java/util/BitSet", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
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
                            s[2] = local[10].clone();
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
                            s[2] = env.field(true, c"app/kabewe/engine/Core", c"sources", c"[Ljava/lang/String;", Object, 0, None)?;
                            s[3] = local[1].clone();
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
                            s[0] = env.text16("")?;
                            local[5] = s[0].clone();
                            s[0] = int(0);
                            local[6] = s[0].clone();
                            block = 46;
                        }
                        46 => {
                            block = 99;
                            continue;
                        }
                        48 => {
                            local[12] = s[0].clone();
                            s[0] = local[12].clone();
                            s[0] = int(env.instance(s[0].p(), c"java/net/SocketTimeoutException")? as i32);
                            if s[0].i() == 0 {
                                block = 56;
                                continue;
                            }
                            s[0] = env.text16("连接超时")?;
                            local[4] = s[0].clone();
                            block = 94;
                            continue;
                        }
                        56 => {
                            s[0] = local[12].clone();
                            s[0] = int(env.instance(s[0].p(), c"java/net/UnknownHostException")? as i32);
                            if s[0].i() == 0 {
                                block = 63;
                                continue;
                            }
                            s[0] = env.text16("无法解析图源地址")?;
                            local[4] = s[0].clone();
                            block = 94;
                            continue;
                        }
                        63 => {
                            s[0] = local[12].clone();
                            s[0] = int(env.instance(s[0].p(), c"javax/net/ssl/SSLException")? as i32);
                            if s[0].i() == 0 {
                                block = 70;
                                continue;
                            }
                            s[0] = env.text16("安全连接失败")?;
                            local[4] = s[0].clone();
                            block = 94;
                            continue;
                        }
                        70 => {
                            s[0] = local[12].clone();
                            s[0] = int(env.instance(s[0].p(), c"org/json/JSONException")? as i32);
                            if s[0].i() == 0 {
                                block = 77;
                                continue;
                            }
                            s[0] = env.text16("图源返回格式异常")?;
                            local[4] = s[0].clone();
                            block = 94;
                            continue;
                        }
                        77 => {
                            s[0] = local[12].clone();
                            s[0] = env.call(Virtual, c"java/lang/Exception", c"getMessage", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            if s[0].p() == 0 {
                                block = 86;
                                continue;
                            }
                            s[0] = local[12].clone();
                            s[0] = env.call(Virtual, c"java/lang/Exception", c"getMessage", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            s[1] = env.text16("HTTP [0-9]+")?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"matches", c"(Ljava/lang/String;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() != 0 {
                                block = 89;
                                continue;
                            }
                            block = 86;
                        }
                        86 => {
                            s[0] = env.text16("图片不可用或超过限额")?;
                            block = 92;
                            continue;
                        }
                        89 => {
                            s[0] = local[12].clone();
                            s[0] = env.call(Virtual, c"java/lang/Exception", c"getMessage", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                            block = 92;
                        }
                        92 => {
                            local[4] = s[0].clone();
                            block = 94;
                        }
                        94 => {
                            s[0] = local[4].clone();
                            local[5] = s[0].clone();
                            s[0] = int(1);
                            local[6] = s[0].clone();
                            block = 99;
                        }
                        99 => {
                            s[0] = local[10].clone();
                            local[7] = s[0].clone();
                            block = 190;
                            continue;
                        }
                        103 => {
                            s[0] = local[2].clone();
                            s[0] = env.call(Virtual, c"java/util/ArrayList", c"iterator", c"()Ljava/util/Iterator;", Object, s[0].p(), &[])?;
                            local[12] = s[0].clone();
                            block = 107;
                        }
                        107 => {
                            s[0] = local[12].clone();
                            s[0] = env.call(Virtual, c"java/util/Iterator", c"hasNext", c"()Z", Bool, s[0].p(), &[])?;
                            if s[0].i() == 0 {
                                block = 183;
                                continue;
                            }
                            s[0] = local[12].clone();
                            s[0] = env.call(Virtual, c"java/util/Iterator", c"next", c"()Ljava/lang/Object;", Object, s[0].p(), &[])?;
                            env.cast(s[0].p(), c"android/net/Uri")?;
                            local[13] = s[0].clone();
                            block = 115;
                        }
                        115 => {
                            s[0] = env.text16("content")?;
                            s[1] = local[13].clone();
                            s[1] = env.call(Virtual, c"android/net/Uri", c"getScheme", c"()Ljava/lang/String;", Object, s[1].p(), &[])?;
                            s[0] = env.call(Virtual, c"java/lang/String", c"equals", c"(Ljava/lang/Object;)Z", Bool, s[0].p(), &[s[1].0])?;
                            if s[0].i() != 0 {
                                block = 125;
                                continue;
                            }
                            s[0] = env.alloc(c"java/io/IOException")?;
                            s[1] = s[0].clone();
                            env.call(Special, c"java/io/IOException", c"<init>", c"()V", Void, s[1].p(), &[])?;
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        125 => {
                            s[0] = local[0].clone();
                            s[0] = env.call(
                                Virtual,
                                c"app/kabewe/engine/Home",
                                c"getContentResolver",
                                c"()Landroid/content/ContentResolver;",
                                Object,
                                s[0].p(),
                                &[],
                            )?;
                            s[1] = local[13].clone();
                            s[0] = env.call(
                                Virtual,
                                c"android/content/ContentResolver",
                                c"openInputStream",
                                c"(Landroid/net/Uri;)Ljava/io/InputStream;",
                                Object,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            local[14] = s[0].clone();
                            block = 131;
                        }
                        131 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[1] = local[14].clone();
                            s[2] = env.alloc(c"java/lang/StringBuilder")?;
                            s[3] = s[2].clone();
                            env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                            s[3] = env.text16("本地图片 · ")?;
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
                            s[3] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[3].p(), None)?;
                            s[3] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[3].p(), &[])?;
                            s[3] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[3].p(), &[])?;
                            s[4] = int(2);
                            s[3] = bits(s[3].i().wrapping_sub(s[4].i()) as u64);
                            s[2] = env.call(
                                Virtual,
                                c"java/lang/StringBuilder",
                                c"append",
                                c"(I)Ljava/lang/StringBuilder;",
                                Object,
                                s[2].p(),
                                &[s[3].0],
                            )?;
                            s[2] =
                                env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                            s[0] = env.call(
                                Virtual,
                                c"app/kabewe/engine/Core",
                                c"store",
                                c"(Ljava/io/InputStream;Ljava/lang/String;)I",
                                Int,
                                s[0].p(),
                                &[s[1].0, s[2].0],
                            )?;
                            local[10] = s[0].clone();
                            s[0] = local[9].clone();
                            s[1] = local[10].clone();
                            env.call(Virtual, c"java/util/BitSet", c"set", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                            s[0] = local[14].clone();
                            if s[0].p() == 0 {
                                block = 157;
                                continue;
                            }
                            s[0] = local[14].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 157;
                        }
                        157 => {
                            block = 176;
                            continue;
                        }
                        159 => {
                            local[15] = s[0].clone();
                            s[0] = local[14].clone();
                            if s[0].p() == 0 {
                                block = 173;
                                continue;
                            }
                            block = 163;
                        }
                        163 => {
                            s[0] = local[14].clone();
                            env.call(Virtual, c"java/io/InputStream", c"close", c"()V", Void, s[0].p(), &[])?;
                            block = 166;
                        }
                        166 => {
                            block = 173;
                            continue;
                        }
                        168 => {
                            local[16] = s[0].clone();
                            s[0] = local[15].clone();
                            s[1] = local[16].clone();
                            env.call(
                                Virtual,
                                c"java/lang/Throwable",
                                c"addSuppressed",
                                c"(Ljava/lang/Throwable;)V",
                                Void,
                                s[0].p(),
                                &[s[1].0],
                            )?;
                            block = 173;
                        }
                        173 => {
                            s[0] = local[15].clone();
                            return Err(if s[0].p() == 0 { env.fail(c"java/lang/NullPointerException") } else { s[0].clone() });
                        }
                        176 => {
                            block = 181;
                            continue;
                        }
                        178 => {
                            local[14] = s[0].clone();
                            local[11] = int(local[11].i().wrapping_add(1));
                            block = 181;
                        }
                        181 => {
                            block = 107;
                            continue;
                        }
                        183 => {
                            s[0] = env.text16("")?;
                            local[5] = s[0].clone();
                            s[0] = local[11].clone();
                            local[6] = s[0].clone();
                            s[0] = local[10].clone();
                            local[7] = s[0].clone();
                            block = 190;
                        }
                        190 => {
                            s[0] = local[0].clone();
                            s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                            s[1] = local[3].clone();
                            s[2] = local[9].clone();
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
                            s[0] = local[1].clone();
                            local[12] = s[0].clone();
                            s[0] = local[5].clone();
                            local[13] = s[0].clone();
                            s[0] = local[6].clone();
                            local[14] = s[0].clone();
                            s[0] = local[0].clone();
                            s[1] = local[0].clone();
                            s[2] = local[12].clone();
                            s[3] = local[7].clone();
                            s[4] = local[13].clone();
                            s[5] = local[8].clone();
                            s[6] = local[14].clone();
                            s[1] = env.call(
                                Static,
                                c"app/kabewe/engine/Home",
                                c"bind41",
                                c"(Lapp/kabewe/engine/Home;IILjava/lang/String;II)Ljava/lang/Runnable;",
                                Object,
                                0,
                                &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0, s[6].0],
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
            if (16..46).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 48;
                continue;
            }
            if (131..157).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 159;
                continue;
            }
            if (163..166).contains(&block) && env.instance(ex.p(), c"java/lang/Throwable")? {
                s[0] = ex;
                block = 168;
                continue;
            }
            if (115..176).contains(&block) && env.instance(ex.p(), c"java/lang/Exception")? {
                s[0] = ex;
                block = 178;
                continue;
            }
            return Err(ex);
        }
    })());
    ()
}
// Home.finishImport(IILjava/lang/String;II)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_finishImport__IILjava_lang_String_2II(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: usize,
    a3: i32,
    a4: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 11] = core::array::from_fn(|_| bits(0));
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
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"isDestroyed", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() == 0 {
                        block = 8;
                        continue;
                    }
                    return Ok(bits(0));
                }
                8 => {
                    s[0] = local[1].clone();
                    if s[0].i() < 0 {
                        block = 49;
                        continue;
                    }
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
                    local[9] = s[0].clone();
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("result")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[1].clone();
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[0] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[0].p(), &[])?;
                    local[10] = s[0].clone();
                    s[0] = local[2].clone();
                    if s[0].i() >= 0 {
                        block = 30;
                        continue;
                    }
                    s[0] = local[3].clone();
                    local[8] = s[0].clone();
                    block = 43;
                    continue;
                }
                30 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[0].p(), &[])?;
                    s[0] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[0].p(), &[])?;
                    s[1] = local[4].clone();
                    if s[0].i() <= s[1].i() {
                        block = 39;
                        continue;
                    }
                    s[0] = env.text16("已添加")?;
                    block = 41;
                    continue;
                }
                39 => {
                    s[0] = env.text16("图片已存在")?;
                    block = 41;
                }
                41 => {
                    local[8] = s[0].clone();
                    block = 43;
                }
                43 => {
                    s[0] = local[9].clone();
                    s[1] = local[10].clone();
                    s[2] = local[8].clone();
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
                    block = 49;
                }
                49 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = local[1].clone();
                    if s[1].i() >= 0 {
                        block = 57;
                        continue;
                    }
                    s[1] = env.text16("")?;
                    block = 68;
                    continue;
                }
                57 => {
                    s[1] = env.alloc(c"java/lang/StringBuilder")?;
                    s[2] = s[1].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[2].p(), &[])?;
                    s[2] = env.field(true, c"app/kabewe/engine/Core", c"sources", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[3] = local[1].clone();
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
                    s[2] = env.text16("  ·  ")?;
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
                    block = 68;
                }
                68 => {
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    local[9] = s[0].clone();
                    s[0] = local[2].clone();
                    if s[0].i() >= 0 {
                        block = 119;
                        continue;
                    }
                    s[0] = local[1].clone();
                    if s[0].i() >= 0 {
                        block = 78;
                        continue;
                    }
                    s[0] = env.text16("未添加图片，请检查格式或图库限额。")?;
                    local[7] = s[0].clone();
                    block = 88;
                    continue;
                }
                78 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("获取失败 · ")?;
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
                    local[7] = s[0].clone();
                    block = 88;
                }
                88 => {
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = local[7].clone();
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
                    env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 107;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 107;
                }
                107 => {
                    s[0] = local[2].clone();
                    if s[0].i() < 0 {
                        block = 113;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"app/kabewe/engine/Home", c"hasWindowFocus", c"()Z", Bool, s[0].p(), &[])?;
                    if s[0].i() != 0 {
                        block = 113;
                        continue;
                    }
                    block = 113;
                }
                113 => {
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"message", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                119 => {
                    s[0] = env.alloc(c"java/lang/StringBuilder")?;
                    s[1] = s[0].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[1].p(), &[])?;
                    s[1] = env.text16("新增 ")?;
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
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.call(Virtual, c"app/kabewe/engine/Core", c"all", c"()Ljava/util/BitSet;", Object, s[1].p(), &[])?;
                    s[1] = env.call(Virtual, c"java/util/BitSet", c"cardinality", c"()I", Int, s[1].p(), &[])?;
                    s[2] = local[4].clone();
                    s[1] = bits(s[1].i().wrapping_sub(s[2].i()) as u64);
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    s[1] = env.text16(" 张，重复图片自动复用，失败 ")?;
                    s[0] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = local[5].clone();
                    s[0] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[0].p(), &[s[1].0])?;
                    local[6] = s[0].clone();
                    s[0] = env.text16(" 张。")?;
                    local[3] = s[0].clone();
                    s[0] = local[6].clone();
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
                    local[7] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = local[9].clone();
                    s[2] = local[7].clone();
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
                    env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"filterStars", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 162;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Library", c"group", c"Ljava/lang/String;", Object, s[1].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 162;
                }
                162 => {
                    s[0] = local[2].clone();
                    if s[0].i() >= 0 {
                        block = 165;
                        continue;
                    }
                    block = 165;
                }
                165 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$importImages$24(IILjava/lang/String;II)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024importImages_0002424__IILjava_lang_String_2II(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: usize,
    a3: i32,
    a4: i32,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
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
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[5] = local[5].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"finishImport",
                        c"(IILjava/lang/String;II)V",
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
// Home.lambda$load$23(ILjava/util/ArrayList;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024load_0002423__ILjava_util_ArrayList_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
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
                        c"app/kabewe/engine/Home",
                        c"importImages",
                        c"(ILjava/util/ArrayList;Ljava/lang/String;)V",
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
// Home.lambda$refresh$22(ILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002422__ILandroid_view_View_2(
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
                        c"app/kabewe/engine/Home",
                        c"showDetails",
                        c"(ILandroid/view/View;)V",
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
// Home.lambda$refresh$21(ILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002421__ILandroid_view_View_2(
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
                        c"app/kabewe/engine/Home",
                        c"toggleFavorite",
                        c"(ILandroid/view/View;)V",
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
// Home.lambda$refresh$20(Landroid/widget/ImageView;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002420__Landroid_widget_ImageView_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.call(Virtual, c"android/widget/ImageView", c"performClick", c"()Z", Bool, s[0].p(), &[])?;
                    s[0] = bits(0);
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$refresh$19(ILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002419__ILandroid_view_View_2(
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
                        c"app/kabewe/engine/Home",
                        c"openOrToggle",
                        c"(ILandroid/view/View;)V",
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
// Home.lambda$refresh$18(ILandroid/view/View;)Z
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002418__ILandroid_view_View_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
) -> u8 {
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
                    s[0] = env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"beginSelection",
                        c"(ILandroid/view/View;)Z",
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
// Home.lambda$refresh$17(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002417__I(env: Env, this: usize, a0: i32) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"nextPage", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$refresh$16(Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002416__Z(env: Env, this: usize, a0: u8) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"toggleDoubleTap", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$refresh$15(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002415__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"openAlbum", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$refresh$14(Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002414__Z(env: Env, this: usize, a0: u8) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"setFavoritesOnly", c"(Z)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$refresh$13(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002413__I(env: Env, this: usize, a0: i32) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"chooseSequence", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$refresh$12(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024refresh_0002412__I(env: Env, this: usize, a0: i32) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"selectInterval", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$providers$11(Lapp/kabewe/engine/Sheet;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024providers_0002411__Lapp_kabewe_engine_Sheet_2I(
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
                        c"app/kabewe/engine/Home",
                        c"selectProvider",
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
// Home.lambda$playlist$10(Ljava/util/ArrayList;Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024playlist_0002410__Ljava_util_ArrayList_2Landroid_content_DialogInterface_2I(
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
                        c"app/kabewe/engine/Home",
                        c"playlistAction11",
                        c"(Ljava/util/ArrayList;Landroid/content/DialogInterface;I)V",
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
// Home.lambda$appearanceAction10$9(Landroid/content/DialogInterface;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024appearanceAction10_000249__Landroid_content_DialogInterface_2I(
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
                        c"app/kabewe/engine/Home",
                        c"appearanceAction9",
                        c"(Landroid/content/DialogInterface;I)V",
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
// Home.lambda$appearance$8(Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024appearance_000248__Ljava_lang_String_2(env: Env, this: usize, a0: usize) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"appearanceAction8", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$appearance$7(Ljava/lang/String;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024appearance_000247__Ljava_lang_String_2Landroid_view_View_2(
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
                        c"app/kabewe/engine/Home",
                        c"appearanceAction7",
                        c"(Ljava/lang/String;Landroid/view/View;)V",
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
// Home.lambda$decorate$6(Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024decorate_000246__Landroid_view_View_2(env: Env, this: usize, a0: usize) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Home", c"decorateAction6", c"(Landroid/view/View;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Home.lambda$decorate$5(ILandroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024decorate_000245__ILandroid_view_View_2(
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
                        c"app/kabewe/engine/Home",
                        c"decorateAction5",
                        c"(ILandroid/view/View;)V",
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
// Home.lambda$decodeThumbnail$4(ILandroid/widget/ImageView;Ljava/lang/Object;Landroid/graphics/Bitmap;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024decodeThumbnail_000244__ILandroid_widget_ImageView_2Ljava_lang_Object_2Landroid_graphics_Bitmap_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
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
                        c"app/kabewe/engine/Home",
                        c"showThumbnail",
                        c"(ILandroid/widget/ImageView;Ljava/lang/Object;Landroid/graphics/Bitmap;)V",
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
// Home.lambda$bind$3(IIZLandroid/widget/ImageView;Ljava/lang/Object;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024bind_000243__IIZLandroid_widget_ImageView_2Ljava_lang_Object_2(
    env: Env,
    this: usize,
    a0: i32,
    a1: i32,
    a2: u8,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 6] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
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
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[5] = local[5].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"decodeThumbnail",
                        c"(IIZLandroid/widget/ImageView;Ljava/lang/Object;)V",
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
// Home.lambda$intervalDialog$2(Landroid/widget/EditText;[JLandroid/widget/Spinner;Lapp/kabewe/engine/Sheet;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024intervalDialog_000242__Landroid_widget_EditText_2_3JLandroid_widget_Spinner_2Lapp_kabewe_engine_Sheet_2Landroid_view_View_2(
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
        let mut s: [V; 6] = core::array::from_fn(|_| bits(0));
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
                    s[2] = local[2].clone();
                    s[3] = local[3].clone();
                    s[4] = local[4].clone();
                    s[5] = local[5].clone();
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"applyInterval",
                        c"(Landroid/widget/EditText;[JLandroid/widget/Spinner;Lapp/kabewe/engine/Sheet;Landroid/view/View;)V",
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
// Home.lambda$onCreate$1(Landroid/view/View;Landroid/view/WindowInsets;)Landroid/view/WindowInsets;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024onCreate_000241__Landroid_view_View_2Landroid_view_WindowInsets_2(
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
                    s[0] = env.call(
                        Static,
                        c"app/kabewe/engine/Home",
                        c"onCreateAction1",
                        c"(Landroid/view/View;Landroid/view/WindowInsets;)Landroid/view/WindowInsets;",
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
// Home.lambda$button$0(Ljava/lang/Runnable;Landroid/view/View;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Home_lambda_00024button_000240__Ljava_lang_Runnable_2Landroid_view_View_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    env.call(Virtual, c"java/lang/Runnable", c"run", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
