use super::jni::{Kind::*, Mode::*, *};
// Performance.rustInit(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_rustInit__Lapp_kabewe_engine_Home_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 9] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        local[1] = bits(a0 as u64);
        let mut block = 2usize;
        loop {
            match block {
                2 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Core", c"p", c"Landroid/content/SharedPreferences;", Object, s[1].p(), None)?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Performance",
                        c"p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Ui",
                        c"card",
                        c"(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;",
                        Object,
                        0,
                        &[s[1].0],
                    )?;
                    env.field(
                        false,
                        c"app/kabewe/engine/Performance",
                        c"panel",
                        c"Landroid/widget/LinearLayout;",
                        Object,
                        s[0].p(),
                        Some(s[1].0),
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[1].p(), None)?;
                    s[1] = env.field(false, c"app/kabewe/engine/Home", c"page", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[2].p(), None)?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = env.text16("性能与电量")?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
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
                    s[0] = int(0);
                    local[3] = s[0].clone();
                    block = 40;
                }
                40 => {
                    s[0] = local[3].clone();
                    s[1] = int(3);
                    if s[0].i() >= s[1].i() {
                        block = 73;
                        continue;
                    }
                    s[0] = local[3].clone();
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    s[2] = int(3);
                    s[2] = env.array(Object, s[2].i(), Some(c"java/lang/String"))?;
                    s[3] = s[2].clone();
                    s[4] = int(0);
                    s[5] = env.text16("省电")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = s[2].clone();
                    s[4] = int(1);
                    s[5] = env.text16("均衡")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = s[2].clone();
                    s[4] = int(2);
                    s[5] = env.text16("高画质")?;
                    env.at(Object, s[3].p(), s[4].i(), Some(s[5].0))?;
                    s[3] = local[3].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[5] = local[4].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Performance",
                        c"bind0",
                        c"(Lapp/kabewe/engine/Performance;I)Ljava/lang/Runnable;",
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
                    local[3] = int(local[3].i().wrapping_add(1));
                    block = 40;
                    continue;
                }
                73 => {
                    s[0] = local[0].clone();
                    s[1] = env.text16("内置动态场景帧率")?;
                    s[2] = env.text16("fps")?;
                    s[3] = int(12);
                    s[4] = int(5);
                    s[4] = env.array(Int, s[4].i(), None)?;
                    s[5] = s[4].clone();
                    s[6] = int(0);
                    s[7] = int(0);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(1);
                    s[7] = int(6);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(2);
                    s[7] = int(12);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(3);
                    s[7] = int(24);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(4);
                    s[7] = int(30);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = int(5);
                    s[5] = env.array(Object, s[5].i(), Some(c"java/lang/String"))?;
                    s[6] = s[5].clone();
                    s[7] = int(0);
                    s[8] = env.text16("静止")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(1);
                    s[8] = env.text16("6")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(2);
                    s[8] = env.text16("12")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(3);
                    s[8] = env.text16("24")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(4);
                    s[8] = env.text16("30")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"choices",
                        c"(Ljava/lang/String;Ljava/lang/String;I[I[Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("桌面图片解码上限")?;
                    s[2] = env.text16("quality")?;
                    s[3] = int(0);
                    s[4] = int(3);
                    s[4] = env.array(Int, s[4].i(), None)?;
                    s[5] = s[4].clone();
                    s[6] = int(0);
                    s[7] = int(2);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(1);
                    s[7] = int(3);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(2);
                    s[7] = int(0);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = int(3);
                    s[5] = env.array(Object, s[5].i(), Some(c"java/lang/String"))?;
                    s[6] = s[5].clone();
                    s[7] = int(0);
                    s[8] = env.text16("120 万像素")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(1);
                    s[8] = env.text16("400 万像素")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(2);
                    s[8] = env.text16("840 万像素")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"choices",
                        c"(Ljava/lang/String;Ljava/lang/String;I[I[Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("图片内存缓存 · MiB")?;
                    s[2] = env.text16("memory")?;
                    s[3] = int(14);
                    s[4] = int(4);
                    s[4] = env.array(Int, s[4].i(), None)?;
                    s[5] = s[4].clone();
                    s[6] = int(0);
                    s[7] = int(6);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(1);
                    s[7] = int(14);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(2);
                    s[7] = int(32);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(3);
                    s[7] = int(64);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = int(4);
                    s[5] = env.array(Object, s[5].i(), Some(c"java/lang/String"))?;
                    s[6] = s[5].clone();
                    s[7] = int(0);
                    s[8] = env.text16("6")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(1);
                    s[8] = env.text16("14")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(2);
                    s[8] = env.text16("32")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(3);
                    s[8] = env.text16("64")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"choices",
                        c"(Ljava/lang/String;Ljava/lang/String;I[I[Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("系统省电时暂停动画")?;
                    s[2] = env.text16("savePower")?;
                    s[3] = int(1);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"toggle",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("桌面隐藏时清空图片缓存")?;
                    s[2] = env.text16("trim")?;
                    s[3] = int(0);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"toggle",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("清空缓存 · ")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                    s[3] = env.call(Virtual, c"android/util/LruCache", c"size", c"()I", Int, s[3].p(), &[])?;
                    s[4] = bits(1048576);
                    if s[4].i() == 0 {
                        return Err(env.fail(c"java/lang/ArithmeticException"));
                    }
                    s[3] = bits(s[3].i().wrapping_div(s[4].i()) as u64);
                    s[2] =
                        env.call(Virtual, c"java/lang/StringBuilder", c"append", c"(I)Ljava/lang/StringBuilder;", Object, s[2].p(), &[s[3].0])?;
                    s[3] = env.text16(" MiB")?;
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
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Performance",
                        c"bind1",
                        c"(Lapp/kabewe/engine/Performance;)Ljava/lang/Runnable;",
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[3].clone();
                    s[2] = env.text16("恢复性能默认值")?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Performance",
                        c"bind2",
                        c"(Lapp/kabewe/engine/Performance;)Ljava/lang/Runnable;",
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[3] = env.text16("静态壁纸只在切换时重绘。解码按比例降采样，不改原图。缓存上限不含正在显示的画面。")?;
                    s[4] = int(13);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[5].p(), None)?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = env.text16("壁纸与图库显示")?;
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = env.text16("默认壁纸显示 · ")?;
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = env.field(true, c"app/kabewe/engine/DisplayFit", c"modes", c"[Ljava/lang/String;", Object, 0, None)?;
                    s[4] = env.alloc(c"app/kabewe/engine/DisplayFit")?;
                    s[5] = s[4].clone();
                    s[6] = local[0].clone();
                    s[6] = env.field(
                        false,
                        c"app/kabewe/engine/Performance",
                        c"p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[6].p(),
                        None,
                    )?;
                    s[7] = int(-1);
                    s[8] = local[0].clone();
                    s[8] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[8].p(), None)?;
                    s[8] = env.call(Virtual, c"app/kabewe/engine/Home", c"isLandscape", c"()Z", Bool, s[8].p(), &[])?;
                    env.call(
                        Special,
                        c"app/kabewe/engine/DisplayFit",
                        c"<init>",
                        c"(Landroid/content/SharedPreferences;IZ)V",
                        Void,
                        s[5].p(),
                        &[s[6].0, s[7].0, s[8].0],
                    )?;
                    s[4] = env.field(false, c"app/kabewe/engine/DisplayFit", c"mode", c"I", Int, s[4].p(), None)?;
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
                    s[2] = env.call(Virtual, c"java/lang/StringBuilder", c"toString", c"()Ljava/lang/String;", Object, s[2].p(), &[])?;
                    s[3] = int(0);
                    s[4] = local[0].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Performance",
                        c"bind3",
                        c"(Lapp/kabewe/engine/Performance;)Ljava/lang/Runnable;",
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
                    s[1] = env.text16("每页数量")?;
                    s[2] = env.text16("perPage")?;
                    s[3] = int(30);
                    s[4] = int(4);
                    s[4] = env.array(Int, s[4].i(), None)?;
                    s[5] = s[4].clone();
                    s[6] = int(0);
                    s[7] = int(12);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(1);
                    s[7] = int(24);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(2);
                    s[7] = int(30);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = s[4].clone();
                    s[6] = int(3);
                    s[7] = int(48);
                    env.at(Int, s[5].p(), s[6].i(), Some(s[7].0))?;
                    s[5] = int(4);
                    s[5] = env.array(Object, s[5].i(), Some(c"java/lang/String"))?;
                    s[6] = s[5].clone();
                    s[7] = int(0);
                    s[8] = env.text16("12")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(1);
                    s[8] = env.text16("24")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(2);
                    s[8] = env.text16("30")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    s[6] = s[5].clone();
                    s[7] = int(3);
                    s[8] = env.text16("48")?;
                    env.at(Object, s[6].p(), s[7].i(), Some(s[8].0))?;
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"choices",
                        c"(Ljava/lang/String;Ljava/lang/String;I[I[Ljava/lang/String;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0, s[4].0, s[5].0],
                    )?;
                    s[0] = local[0].clone();
                    s[1] = env.text16("竖屏横图随桌面滑动")?;
                    s[2] = env.text16("portraitPan")?;
                    s[3] = int(0);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"toggle",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[3] = env.text16("仅在竖屏自动适配或铺满时生效。自动适配最多放大 20%，横屏保持全图。需要桌面传递页码或滑动事件。")?;
                    s[4] = int(13);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[5].p(), None)?;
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
                    s[1] = env.text16("缩略图显示完整构图")?;
                    s[2] = env.text16("fitThumb")?;
                    s[3] = int(1);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"toggle",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = env.text16("发现与定时收集")?;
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
                    s[1] = env.text16("过滤已知男主角色名与男主关键词")?;
                    s[2] = env.text16("skipMale")?;
                    s[3] = int(1);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Performance",
                        c"toggle",
                        c"(Ljava/lang/String;Ljava/lang/String;Z)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[0].clone();
                    s[2] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[2].p(), None)?;
                    s[3] = env.text16("根据来源提供的标题与关键词过滤，未标明角色的作品仍可能出现。")?;
                    s[4] = int(13);
                    s[5] = local[0].clone();
                    s[5] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[5].p(), None)?;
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
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.applyPreset(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_applyPreset__I(env: Env, this: usize, a0: i32) -> () {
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
                    s[0] = env.call(Static, c"app/kabewe/engine/Policy", c"preset", c"(I)I", Int, 0, &[s[0].0])?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Performance",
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
                    s[1] = env.text16("fps")?;
                    s[2] = local[2].clone();
                    s[3] = int(255);
                    s[2] = bits((s[2].i() & s[3].i()) as u64);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("quality")?;
                    s[2] = local[2].clone();
                    s[3] = int(8);
                    s[2] = bits((s[2].0 as u32).wrapping_shr(s[3].i() as u32) as u64);
                    s[3] = int(255);
                    s[2] = bits((s[2].i() & s[3].i()) as u64);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("memory")?;
                    s[2] = local[2].clone();
                    s[3] = int(16);
                    s[2] = bits((s[2].0 as u32).wrapping_shr(s[3].i() as u32) as u64);
                    s[3] = int(255);
                    s[2] = bits((s[2].i() & s[3].i()) as u64);
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"putInt",
                        c"(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[1] = env.text16("savePower")?;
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
                    s[1] = env.text16("trim")?;
                    s[2] = local[2].clone();
                    s[3] = int(24);
                    s[2] = bits((s[2].0 as u32).wrapping_shr(s[3].i() as u32) as u64);
                    if s[2].i() == 0 {
                        block = 36;
                        continue;
                    }
                    s[2] = int(1);
                    block = 38;
                    continue;
                }
                36 => {
                    s[2] = int(0);
                    block = 38;
                }
                38 => {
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
                    env.call(Virtual, c"app/kabewe/engine/Performance", c"apply", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.clearCache()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_clearCache__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 1] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                    env.call(Virtual, c"android/util/LruCache", c"evictAll", c"()V", Void, s[0].p(), &[])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.restoreDefaults()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_restoreDefaults__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Performance",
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
                    s[1] = env.text16("fps")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("quality")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("memory")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("trim")?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences$Editor",
                        c"remove",
                        c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                        Object,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    s[1] = env.text16("savePower")?;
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
                    env.call(Virtual, c"app/kabewe/engine/Performance", c"apply", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.editDefaultFit()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_editDefaultFit__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(-1);
                    env.call(Static, c"app/kabewe/engine/DisplayFit", c"edit", c"(Lapp/kabewe/engine/Home;I)V", Void, 0, &[s[0].0, s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.apply()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_apply__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 1] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(this as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"cache", c"Landroid/util/LruCache;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[1] = env.field(
                        false,
                        c"app/kabewe/engine/Performance",
                        c"p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[1].p(),
                        None,
                    )?;
                    s[2] = env.text16("memory")?;
                    s[3] = int(14);
                    s[1] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getInt",
                        c"(Ljava/lang/String;I)I",
                        Int,
                        s[1].p(),
                        &[s[2].0, s[3].0],
                    )?;
                    s[2] = bits(1048576);
                    s[1] = bits(s[1].i().wrapping_mul(s[2].i()) as u64);
                    env.call(Virtual, c"android/util/LruCache", c"resize", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.toggle(Ljava/lang/String;Ljava/lang/String;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_toggle__Ljava_lang_String_2Ljava_lang_String_2Z(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: u8,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 5] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 7] = core::array::from_fn(|_| bits(0));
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
                        c"app/kabewe/engine/Performance",
                        c"p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[0].p(),
                        None,
                    )?;
                    s[1] = local[2].clone();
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
                    local[4] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = env.alloc(c"java/lang/StringBuilder")?;
                    s[3] = s[2].clone();
                    env.call(Special, c"java/lang/StringBuilder", c"<init>", c"()V", Void, s[3].p(), &[])?;
                    s[3] = local[1].clone();
                    s[2] = env.call(
                        Virtual,
                        c"java/lang/StringBuilder",
                        c"append",
                        c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        Object,
                        s[2].p(),
                        &[s[3].0],
                    )?;
                    s[3] = local[4].clone();
                    if s[3].i() == 0 {
                        block = 20;
                        continue;
                    }
                    s[3] = env.text16(" · 开")?;
                    block = 22;
                    continue;
                }
                20 => {
                    s[3] = env.text16(" · 关")?;
                    block = 22;
                }
                22 => {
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
                    s[3] = local[4].clone();
                    s[4] = local[0].clone();
                    s[5] = local[2].clone();
                    s[6] = local[4].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Performance",
                        c"bind4",
                        c"(Lapp/kabewe/engine/Performance;Ljava/lang/String;Z)Ljava/lang/Runnable;",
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
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.toggleOption(Ljava/lang/String;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_toggleOption__Ljava_lang_String_2Z(env: Env, this: usize, a0: usize, a1: u8) -> () {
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Performance",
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
                    s[2] = local[2].clone();
                    if s[2].i() != 0 {
                        block = 9;
                        continue;
                    }
                    s[2] = int(1);
                    block = 11;
                    continue;
                }
                9 => {
                    s[2] = int(0);
                    block = 11;
                }
                11 => {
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
                    env.call(Virtual, c"app/kabewe/engine/Performance", c"apply", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.choices(Ljava/lang/String;Ljava/lang/String;I[I[Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_choices__Ljava_lang_String_2Ljava_lang_String_2I_3I_3Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: i32,
    a3: usize,
    a4: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 9] = core::array::from_fn(|_| bits(0));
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
                    s[2] = local[1].clone();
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[0].clone();
                    s[1] =
                        env.field(false, c"app/kabewe/engine/Performance", c"panel", c"Landroid/widget/LinearLayout;", Object, s[1].p(), None)?;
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
                    s[0] = int(0);
                    local[7] = s[0].clone();
                    block = 15;
                }
                15 => {
                    s[0] = local[7].clone();
                    s[1] = local[4].clone();
                    s[1] = env.length(s[1].p())?;
                    if s[0].i() >= s[1].i() {
                        block = 50;
                        continue;
                    }
                    s[0] = local[4].clone();
                    s[1] = local[7].clone();
                    s[0] = env.at(Int, s[0].p(), s[1].i(), None)?;
                    local[8] = s[0].clone();
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = local[6].clone();
                    s[2] = local[5].clone();
                    s[3] = local[7].clone();
                    s[2] = env.at(Object, s[2].p(), s[3].i(), None)?;
                    s[3] = local[0].clone();
                    s[3] = env.field(
                        false,
                        c"app/kabewe/engine/Performance",
                        c"p",
                        c"Landroid/content/SharedPreferences;",
                        Object,
                        s[3].p(),
                        None,
                    )?;
                    s[4] = local[2].clone();
                    s[5] = local[3].clone();
                    s[3] = env.call(
                        Virtual,
                        c"android/content/SharedPreferences",
                        c"getInt",
                        c"(Ljava/lang/String;I)I",
                        Int,
                        s[3].p(),
                        &[s[4].0, s[5].0],
                    )?;
                    s[4] = local[8].clone();
                    if s[3].i() != s[4].i() {
                        block = 39;
                        continue;
                    }
                    s[3] = int(1);
                    block = 41;
                    continue;
                }
                39 => {
                    s[3] = int(0);
                    block = 41;
                }
                41 => {
                    s[4] = local[0].clone();
                    s[5] = local[2].clone();
                    s[6] = local[8].clone();
                    s[4] = env.call(
                        Static,
                        c"app/kabewe/engine/Performance",
                        c"bind5",
                        c"(Lapp/kabewe/engine/Performance;Ljava/lang/String;I)Ljava/lang/Runnable;",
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
                    local[7] = int(local[7].i().wrapping_add(1));
                    block = 15;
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
// Performance.chooseValue(Ljava/lang/String;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_chooseValue__Ljava_lang_String_2I(env: Env, this: usize, a0: usize, a1: i32) -> () {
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
                    s[0] = env.field(
                        false,
                        c"app/kabewe/engine/Performance",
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
                    s[2] = local[2].clone();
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
                    s[0] = env.field(false, c"app/kabewe/engine/Performance", c"a", c"Lapp/kabewe/engine/Home;", Object, s[0].p(), None)?;
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"pageNo", c"I", Int, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Performance", c"apply", c"()V", Void, s[0].p(), &[])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Performance.lambda$choices$2(Ljava/lang/String;I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_lambda_00024choices_000242__Ljava_lang_String_2I(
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
                        c"app/kabewe/engine/Performance",
                        c"chooseValue",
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
// Performance.lambda$toggle$1(Ljava/lang/String;Z)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_lambda_00024toggle_000241__Ljava_lang_String_2Z(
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
                        c"app/kabewe/engine/Performance",
                        c"toggleOption",
                        c"(Ljava/lang/String;Z)V",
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
// Performance.lambda$new$0(I)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Performance_lambda_00024new_000240__I(env: Env, this: usize, a0: i32) -> () {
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
                    env.call(Virtual, c"app/kabewe/engine/Performance", c"applyPreset", c"(I)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
