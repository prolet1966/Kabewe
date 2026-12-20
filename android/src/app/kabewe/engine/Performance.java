package app.kabewe.engine;

import android.content.SharedPreferences;
import android.widget.LinearLayout;

final class Performance {
    final Home a;
    final SharedPreferences p;
    final LinearLayout panel;

    Performance(Home home) {
        this.a = home;
        this.p = this.a.core.p;
        this.panel = Ui.card(this.a);
        this.a.add(this.a.page, this.panel, -2);
        this.a.section(this.panel, "性能与电量");
        LinearLayout linearLayoutRow = this.a.row(this.panel);
        for (int i = 0; i < 3; i++) {
            final int presetIndex = i;
            this.a.button(linearLayoutRow, new String[]{"省电", "均衡", "高画质"}[i], false, () -> this.applyPreset(presetIndex));
        }
        choices("内置动态场景帧率", "fps", 12, new int[]{0, 6, 12, 24, 30}, new String[]{"静止", "6", "12", "24", "30"});
        choices("桌面图片解码上限", "quality", 0, new int[]{2, 3, 0}, new String[]{"120 万像素", "400 万像素", "840 万像素"});
        choices("图片内存缓存 · MiB", "memory", 14, new int[]{6, 14, 32, 64}, new String[]{"6", "14", "32", "64"});
        toggle("系统省电时暂停动画", "savePower", true);
        toggle("桌面隐藏时清空图片缓存", "trim", false);
        LinearLayout linearLayoutRow2 = this.a.row(this.panel);
        this.a.button(linearLayoutRow2, "清空缓存 · " + (Core.cache.size() / 1048576) + " MiB", false, this::clearCache);
        this.a.button(linearLayoutRow2, "恢复性能默认值", false, this::restoreDefaults);
        this.a.add(this.panel, this.a.text("静态壁纸只在切换时重绘。解码按比例降采样，不改原图。缓存上限不含正在显示的画面。", 13, this.a.skin.textSecondary), -2);
        this.a.section(this.panel, "壁纸与图库显示");
        this.a.button(this.panel, "默认壁纸显示 · " + DisplayFit.modes[new DisplayFit(this.p, -1, this.a.isLandscape()).mode], false, this::editDefaultFit);
        choices("每页数量", "perPage", 30, new int[]{12, 24, 30, 48}, new String[]{"12", "24", "30", "48"});
        toggle("竖屏横图随桌面滑动", "portraitPan", false);
        this.a.add(this.panel, this.a.text("仅在竖屏自动适配或铺满时生效。自动适配最多放大 20%，横屏保持全图。需要桌面传递页码或滑动事件。", 13, this.a.skin.textSecondary), -2);
        toggle("缩略图显示完整构图", "fitThumb", true);
        this.a.section(this.panel, "发现与定时收集");
        toggle("过滤已知男主角色名与男主关键词", "skipMale", true);
        this.a.add(this.panel, this.a.text("根据来源提供的标题与关键词过滤，未标明角色的作品仍可能出现。", 13, this.a.skin.textSecondary), -2);
    }

    void applyPreset(int i) {
        int preset=Policy.preset(i);
        p.edit().putInt("fps",preset&255).putInt("quality",(preset>>>8)&255)
                .putInt("memory",(preset>>>16)&255).putBoolean("savePower",true)
                .putBoolean("trim",(preset>>>24)!=0).apply();
        apply();
    }

    void clearCache() {
        Core.cache.evictAll();
        this.a.refresh();
    }

    void restoreDefaults() {
        this.p.edit().remove("fps").remove("quality").remove("memory").remove("trim").remove("savePower").apply();
        apply();
    }

    void editDefaultFit() {
        DisplayFit.edit(this.a, -1);
    }

    void apply() {
        Core.cache.resize(this.p.getInt("memory", 14) * 1048576);
        this.a.refresh();
    }

    void toggle(String str, String str2, boolean z) {
        boolean z2 = this.p.getBoolean(str2, z);
        this.a.button(this.panel, str + (z2 ? " · 开" : " · 关"), z2, () -> this.toggleOption(str2, z2));
    }

    void toggleOption(String str, boolean z) {
        this.p.edit().putBoolean(str, !z).apply();
        apply();
    }

    void choices(String str, String str2, int i, int[] iArr, String[] strArr) {
        this.a.section(this.panel, str);
        LinearLayout linearLayoutRow = this.a.row(this.panel);
        for (int i2 = 0; i2 < iArr.length; i2++) {
            int i3 = iArr[i2];
            this.a.button(linearLayoutRow, strArr[i2], this.p.getInt(str2, i) == i3, () -> this.chooseValue(str2, i3));
        }
    }

    void chooseValue(String str, int i) {
        this.p.edit().putInt(str, i).apply();
        this.a.pageNo = 0;
        apply();
    }
}
