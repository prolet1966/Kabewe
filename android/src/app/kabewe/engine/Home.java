package app.kabewe.engine;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ComponentName;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.text.TextUtils;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.widget.ArrayAdapter;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.Spinner;
import android.widget.SpinnerAdapter;
import android.widget.TextView;
import java.io.IOException;
import java.io.InputStream;
import java.net.SocketTimeoutException;
import java.net.UnknownHostException;
import java.util.ArrayList;
import java.util.BitSet;
import java.util.Collections;
import java.util.HashSet;
import java.util.Iterator;
import java.util.Locale;
import javax.net.ssl.SSLException;
import org.json.JSONException;

public final class Home extends Activity {
    static final int ACC = -9116979;
    static final int BG = -16051680;
    static final int CARD = -15326150;
    static final int INK = -1313793;
    static final int SUB = -5982771;
    boolean busy;
    boolean closed;
    Core core;
    Discover discover;
    boolean filterStars;
    LinearLayout grid;
    ImageView hero;
    Library library;
    LinearLayout page;
    int pageNo;
    volatile int revision;
    FrameLayout root;
    ScrollView scroll;
    Theme skin;
    TextView status;
    int tab;
    TextView title;
    boolean wide;
    int displayed = -1;
    final Handler handler = new Handler(Looper.getMainLooper());
    final Runnable clock = new PreviewClock();
    final HashSet<Sheet> sheets = new HashSet<>();
    String notice = "";

    int dp(int i) {
        return Math.round(i * getResources().getDisplayMetrics().density);
    }

    boolean isLandscape() {
        return getResources().getConfiguration().orientation == Configuration.ORIENTATION_LANDSCAPE;
    }

    LinearLayout box(boolean z) {
        LinearLayout linearLayout = new LinearLayout(this);
        linearLayout.setOrientation(!z ? 1 : 0);
        linearLayout.setGravity(16);
        return linearLayout;
    }

    void add(LinearLayout linearLayout, View view, int i) {
        boolean z = linearLayout.getOrientation() == 0;
        int i2 = z ? 0 : -1;
        if (i >= 0) {
            i = dp(i);
        }
        LinearLayout.LayoutParams layoutParams = new LinearLayout.LayoutParams(i2, i, z ? 1.0f : 0.0f);
        layoutParams.setMargins(dp(4), dp(4), dp(4), dp(4));
        linearLayout.addView(view, layoutParams);
    }

    TextView text(String str, int i, int i2) {
        TextView textView = new TextView(this);
        textView.setText(str);
        textView.setTextSize(i);
        textView.setTextColor(i2);
        textView.setGravity(16);
        textView.setPadding(dp(6), 0, dp(6), 0);
        return textView;
    }

    TextView button(LinearLayout linearLayout, String str, boolean z, Runnable runnable) {
        TextView textViewButton = Ui.button(this, str, z);
        textViewButton.setPadding(dp(4), 0, dp(4), 0);
        textViewButton.setSingleLine();
        textViewButton.setAutoSizeTextTypeUniformWithConfiguration(10, 14, 1, 2);
        textViewButton.setOnClickListener((clickedView) -> runnable.run());
        add(linearLayout, textViewButton, 48);
        return textViewButton;
    }

    LinearLayout row(LinearLayout linearLayout) {
        LinearLayout linearLayoutBox = box(true);
        add(linearLayout, linearLayoutBox, -2);
        return linearLayoutBox;
    }

    void section(LinearLayout linearLayout, String str) {
        TextView textViewText = text(str, 15, this.skin.ink);
        textViewText.setTypeface(Typeface.DEFAULT_BOLD);
        add(linearLayout, textViewText, 32);
    }

    @Override
    protected void onCreate(Bundle bundle) {
        super.onCreate(bundle);
        this.core = new Core(this);
        this.library = new Library(this);
        this.discover = new Discover(this);
        this.root = new FrameLayout(this);
        this.scroll = new ScrollView(this);
        this.root.addView(this.scroll);
        if (bundle != null) {
            this.tab = bundle.getInt("tab");
            this.filterStars = bundle.getBoolean("stars");
            this.library.group = bundle.getString("group", "");
            this.library.query = bundle.getString("search", "");
        }
        this.root.setOnApplyWindowInsetsListener((clickedView, newInsets) -> Home.onCreateAction1(clickedView, newInsets));
        this.page = box(false);
        int iDp = dp(getResources().getConfiguration().screenWidthDp > 850 ? 36 : 10);
        this.page.setPadding(iDp, dp(12), iDp, dp(24));
        this.scroll.addView(this.page);
        setContentView(this.root);
        refresh();
    }

    static WindowInsets onCreateAction1(View view, WindowInsets windowInsets) {
        view.setPadding(0, windowInsets.getSystemWindowInsetTop(), 0, windowInsets.getSystemWindowInsetBottom());
        return windowInsets;
    }

    class PreviewClock implements Runnable {
        PreviewClock() {
        }

        @Override
        public void run() {
            if (Home.this.hero != null && Home.this.core.current(Home.this.isLandscape()) != Home.this.displayed) {
                Home.this.preview();
            }
            Home.this.handler.postDelayed(this, 1000L);
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        this.core.invalidate();
        this.clock.run();
    }

    @Override
    protected void onPause() {
        this.handler.removeCallbacks(this.clock);
        super.onPause();
    }

    void intervalDialog() {
        int i = 0;
        LinearLayout linearLayoutBox = box(false);
        long jCustomMs = this.core.customMs() / 1000;
        EditText editText = new EditText(this);
        editText.setTextColor(this.skin.textPrimary);
        editText.setInputType(2);
        editText.setSingleLine();
        Spinner spinner = new Spinner(this);
        spinner.setAdapter((SpinnerAdapter) new IntervalAdapter(this, android.R.layout.simple_spinner_dropdown_item, new String[]{"秒", "分钟", "小时"}));
        if (jCustomMs % 3600 == 0) {
            i = 2;
        } else if (jCustomMs % 60 == 0) {
            i = 1;
        }
        long[] jArr = {1, 60, 3600};
        spinner.setSelection(i);
        editText.setText("" + (jCustomMs / jArr[i]));
        editText.selectAll();
        LinearLayout linearLayoutRow = row(linearLayoutBox);
        add(linearLayoutRow, editText, 54);
        add(linearLayoutRow, spinner, 54);
        add(linearLayoutBox, text("1 秒至 30 天，短间隔会增加耗电。", 14, this.skin.textSecondary), 44);
        Sheet sheetCreate = new Sheet.Builder(this).setPositiveButton("启用间隔", null).setTitle("自定义轮播间隔").setView(linearLayoutBox).setNegativeButton("取消", null).create();
        sheetCreate.show();
        sheetCreate.primary().setOnClickListener((clickedView) -> this.applyInterval(editText, jArr, spinner, sheetCreate, clickedView));
    }

    class IntervalAdapter extends ArrayAdapter<String> {
        IntervalAdapter(Context context, int i, String[] strArr) {
            super(context, i, strArr);
        }

        @Override
        public View getView(int i, View view, ViewGroup viewGroup) {
            TextView textView = (TextView) super.getView(i, view, viewGroup);
            textView.setTextColor(Home.this.skin.textPrimary);
            return textView;
        }
    }

    void applyInterval(EditText editText, long[] jArr, Spinner spinner, Sheet sheet, View view) {
        long j;
        try {
            j = Long.parseLong(editText.getText().toString());
        } catch (NumberFormatException e) {
            j = 0;
        }
        long j2 = jArr[spinner.getSelectedItemPosition()];
        if (j < 1 || j > 2592000 / j2) {
            editText.setError("请输入 1 到 " + (2592000 / j2) + " 的整数");
            return;
        }
        this.core.set(this.core.current(isLandscape()), this.core.p.edit().putInt("mode", 7).putLong("customMs", j * j2 * 1000));
        sheet.dismiss();
        refresh();
    }

    void preview() {
        int iCurrent = this.core.current(isLandscape());
        this.displayed = iCurrent;
        this.title.setMaxLines(2);
        this.title.setEllipsize(TextUtils.TruncateAt.END);
        this.title.setText((this.core.mode() == 7 ? this.core.duration() : Core.modes[this.core.mode()]) + "    /    " + this.core.name(iCurrent));
        ((DisplayFit.Preview) this.hero).fit = iCurrent < 3 ? null : new DisplayFit(this.core.p, iCurrent, isLandscape());
        ((DisplayFit.Preview) this.hero).landscape = isLandscape();
        bind(this.hero, iCurrent, false);
    }

    void bind(ImageView imageView, int i, boolean z) {
        Object obj = new Object();
        imageView.setTag(obj);
        imageView.setScaleType(this.core.p.getBoolean("fitThumb", true) ? ImageView.ScaleType.FIT_CENTER : ImageView.ScaleType.CENTER_CROP);
        if (i < 3) {
            Bitmap bitmapCreateBitmap = Bitmap.createBitmap(z ? 360 : 1280, z ? 210 : 720, Bitmap.Config.ARGB_8888);
            Walls.draw(new Canvas(bitmapCreateBitmap), i, null, 0L);
            imageView.setImageBitmap(bitmapCreateBitmap);
        } else {
            imageView.setImageDrawable(null);
            final int bindRevision = this.revision;
            final int slotId = i;
            Core.IO.execute(() -> this.decodeThumbnail(bindRevision, slotId, z, imageView, obj));
        }
    }

    void decodeThumbnail(int i, int i2, boolean z, ImageView imageView, Object obj) {
        if (i != this.revision) {
            return;
        }
        final int expectedRevision = i;
        final Bitmap thumbnail = this.core.read(i2, z ? 1 : 2);
        runOnUiThread(() -> this.showThumbnail(expectedRevision, imageView, obj, thumbnail));
    }

    void showThumbnail(int i, ImageView imageView, Object obj, Bitmap bitmap) {
        if (!isDestroyed() && i == this.revision && imageView.getTag() == obj) {
            if (bitmap == null) {
                imageView.setImageDrawable(null);
            } else {
                imageView.setImageBitmap(bitmap);
            }
        }
    }

    void go(int i) {
        if (i != 0) {
            this.library.exit();
        }
        this.tab = i;
        refresh();
        this.scroll.scrollTo(0, 0);
    }

    void decorate() {
        FrameLayout.LayoutParams layoutParams;
        this.skin = Theme.resolve(this);
        Theme.applySystemBars(this, this.skin);
        boolean z = true;
        this.wide = getResources().getConfiguration().screenWidthDp >= 800;
        this.root.setBackground(Ui.dotGrid(this, this.skin));
        if (this.root.getChildCount() > 1) {
            this.root.removeViewAt(1);
        }
        FrameLayout.LayoutParams layoutParams2 = new FrameLayout.LayoutParams(-1, -1);
        if (this.wide) {
            layoutParams2.leftMargin = dp(92);
        } else {
            layoutParams2.bottomMargin = dp(84);
        }
        this.scroll.setLayoutParams(layoutParams2);
        LinearLayout linearLayoutBox = box(!this.wide);
        linearLayoutBox.setGravity(17);
        int iDp = dp(8);
        linearLayoutBox.setPadding(iDp, iDp, iDp, iDp);
        if (!this.wide) {
            linearLayoutBox.setBackground(Ui.round(this.skin.bgSurface, dp(35), this.skin.border, dp(1)));
            FrameLayout.LayoutParams layoutParams3 = new FrameLayout.LayoutParams(-1, dp(72), 80);
            layoutParams3.setMargins(dp(14), 0, dp(14), dp(8));
            linearLayoutBox.setElevation(dp(6));
            layoutParams = layoutParams3;
        } else {
            linearLayoutBox.setBackgroundColor(this.skin.bgRail);
            layoutParams = new FrameLayout.LayoutParams(dp(92), -1, 8388611);
            TextView textViewText = Ui.text(this, "Kabewe", 13.0f, this.skin.ink, true);
            textViewText.setGravity(17);
            Ui.icon(textViewText, Icons.Glyph.brandStar, this.skin.accentStart, 36, true);
            linearLayoutBox.addView(textViewText, -1, dp(90));
        }
        LinearLayout linearLayoutBox2 = this.wide ? box(false) : linearLayoutBox;
        if (this.wide) {
            linearLayoutBox2.setGravity(17);
            linearLayoutBox.addView(linearLayoutBox2, new LinearLayout.LayoutParams(-1, 0, 1.0f));
        }
        String[] strArr = {"图库", "调度", "设置", "发现"};
        int i = 4;
        Icons.Glyph[] glyphArr = {Icons.Glyph.gallery, Icons.Glyph.batches, Icons.Glyph.settings, Icons.Glyph.search};
        int[] iArr = {0, 3, 1, 2};
        int i2 = 0;
        int i3 = 0;
        while (true) {
            String str = "";
            if (i2 >= i) {
                break;
            }
            int i4 = iArr[i2];
            boolean z2 = i4 == this.tab ? z : false;
            Theme theme = this.skin;
            int i5 = z2 ? theme.accentOn : theme.textSecondary;
            StringBuilder sb = new StringBuilder();
            int[] iArr2 = iArr;
            if (this.wide) {
                i3++;
                str = "0" + i3 + " ";
            }
            TextView textViewText2 = Ui.text(this, sb.append(str).append((i4 == 0 && this.library.editing) ? "退出多选" : strArr[i4]).toString(), 12.0f, i5, true);
            textViewText2.setGravity(17);
            String[] strArr2 = strArr;
            Ui.icon(textViewText2, glyphArr[i4], i5, 22, true);
            if (z2) {
                textViewText2.setBackground(Ui.action(this, true, 0));
            }
            textViewText2.setOnClickListener((clickedView) -> this.decorateAction5(i4, clickedView));
            textViewText2.setSelected(z2);
            linearLayoutBox2.addView(textViewText2, this.wide ? new LinearLayout.LayoutParams(-1, dp(74)) : new LinearLayout.LayoutParams(0, -1, 1.0f));
            i2++;
            z = true;
            strArr = strArr2;
            iArr = iArr2;
            i = 4;
        }
        if (this.wide) {
            TextView textViewText3 = Ui.text(this, "", 12.0f, this.skin.ink, false);
            Ui.icon(textViewText3, Icons.Glyph.shield, this.skin.ink, 24, false);
            textViewText3.setContentDescription("隐私与存储");
            textViewText3.setOnClickListener((clickedView) -> this.decorateAction6(clickedView));
            linearLayoutBox.addView(textViewText3, -1, dp(66));
        }
        this.root.addView(linearLayoutBox, layoutParams);
        add(this.page, Ui.heading(this, new String[]{"01  //  GALLERY  ·  ギャラリー", "03  //  ENGINE  ·  スケジュール", "04  //  SETTINGS  ·  設定", "02  //  DISCOVER  ·  見つける"}[this.tab], new String[]{"图库", "壁纸调度", "设置", "二次元发现"}[this.tab]), -2);
    }

    void decorateAction5(int i, View view) {
        if (i == 0) {
            this.library.exit();
        }
        go(i);
    }

    void decorateAction6(View view) {
        privacy();
    }

    void privacy() {
        new Sheet.Builder(this).tag("04  /  STORAGE").setTitle("图库与网络").setMessage("只复制你选中的图片。移除时仅删除应用内副本。在线取图由你手动发起或按已启用计划执行，不上传图库。\n\n最多 2,048 张外部图片，共 4 GiB。支持 JPG、PNG、WebP，单张不超过 16 MiB、6400 万像素。").setPositiveButton("知道了", null).show();
    }

    void theme(String str, String str2) {
        Theme.prefs(this).edit().putString(str, str2).apply();
        refresh();
    }

    void appearance() {
        LinearLayout linearLayoutCard = Ui.card(this);
        add(this.page, linearLayoutCard, -2);
        section(linearLayoutCard, "外观与主题");
        LinearLayout linearLayoutRow = row(linearLayoutCard);
        String[] strArr = {"sky", "sakura"};
        int i = 0;
        while (true) {
            int i2 = 2;
            if (i >= 2) {
                break;
            }
            String str = strArr[i];
            boolean zEquals = this.skin.skin.equals(str);
            Theme theme = new Theme(str, this.skin.mode, this.skin.isDark);
            TextView textViewText = text(str.equals("sky") ? "苍穹学园\nBlue Atelier" : "樱庭绘卷\nSakura Atelier", 15, theme.textPrimary);
            textViewText.setPadding(dp(15), 0, dp(10), 0);
            textViewText.setGravity(16);
            Ui.icon(textViewText, Icons.Glyph.brandStar, theme.accentStart, 28, false);
            int i3 = theme.bgSurface2;
            int iDp = dp(theme.cardRadiusDp);
            int i4 = zEquals ? theme.accentStart : theme.border;
            if (!zEquals) {
                i2 = 1;
            }
            textViewText.setBackground(Ui.round(i3, iDp, i4, dp(i2)));
            textViewText.setOnClickListener((clickedView) -> this.appearanceAction7(str, clickedView));
            add(linearLayoutRow, textViewText, 106);
            i++;
        }
        LinearLayout linearLayoutRow2 = row(linearLayoutCard);
        String[] strArr2 = {"system", "light", "dark"};
        for (int i5 = 0; i5 < 3; i5++) {
            String str2 = strArr2[i5];
            final String themeMode = str2;
            button(linearLayoutRow2, new String[]{"跟随系统", "浅色", "深色"}[i5], this.skin.mode.equals(str2), () -> this.appearanceAction8(themeMode));
        }
        new Performance(this);
        LinearLayout linearLayoutCard2 = Ui.card(this);
        add(this.page, linearLayoutCard2, -2);
        section(linearLayoutCard2, "图库与存储");
        BitSet bitSetAll = this.core.all();
        long length = 0;
        for (int iNextSetBit = bitSetAll.nextSetBit(3); iNextSetBit >= 0; iNextSetBit = bitSetAll.nextSetBit(iNextSetBit + 1)) {
            length += this.core.file(iNextSetBit).length();
        }
        add(linearLayoutCard2, text(String.format(Locale.getDefault(), "已添加 %d / 2048 张   ·   %.1f / 4096 MiB", Integer.valueOf(this.core.all().cardinality() - 3), Double.valueOf(length / 1048576.0d)), 15, this.skin.textSecondary), 38);
        button(linearLayoutCard2, "查看访问范围与图片限制", false, this::privacy);
        button(linearLayoutCard2, Transport.usb() ? "USB 图源辅助 · 已开启" : "USB 图源辅助 · 关闭", Transport.usb(), this::appearanceAction10);
        add(this.page, Ui.mono(this, "KABEWE   /   3.0.0 α9  ·  ARM64", 12, this.skin.textSecondary), 36);
    }

    void appearanceAction7(String str, View view) {
        theme("skin", str);
    }

    void appearanceAction8(String str) {
        theme("night_mode", str);
    }

    void appearanceAction10() {
        if (!Transport.usb()) {
            new Sheet.Builder(this).setTitle("使用已连接电脑取图？").setMessage("需在可信电脑运行 usb_sources.py。Konachan、Wallhaven、Pixiv、Safebooru、Danbooru、AIBooru、Yande.re、TheAnimeGallery 的公开查询和图片地址将经 USB 转交电脑，不传账号或图库。拔线后回到直连。").setNegativeButton("取消", null).setPositiveButton("开启", (clickedDialog, arg1) -> this.appearanceAction9(clickedDialog, arg1)).show();
        } else {
            this.core.p.edit().putBoolean("usb", false).apply();
            refresh();
        }
    }

    void appearanceAction9(DialogInterface dialogInterface, int i) {
        this.core.p.edit().putBoolean("usb", true).apply();
        refresh();
    }

    void playlist() {
        ArrayList<Integer> arrayListCustom = this.core.custom();
        LinearLayout linearLayoutBox = box(false);
        linearLayoutBox.setPadding(dp(12), 0, dp(12), 0);
        TextView textViewText = text("", 13, this.skin.textSecondary);
        add(linearLayoutBox, textViewText, 44);
        LinearLayout linearLayoutBox2 = box(false);
        add(linearLayoutBox, linearLayoutBox2, -2);
        new PlaylistEditor(linearLayoutBox2, textViewText, arrayListCustom).run();
        new Sheet.Builder(this).tag("03  /  PLAYLIST").setTitle("自定义播放列表").setView(linearLayoutBox).setNegativeButton("取消", null).setPositiveButton("保存并启用", (clickedDialog, arg1) -> this.playlistAction11(arrayListCustom, clickedDialog, arg1)).show();
    }

    class PlaylistEditor implements Runnable {
        int pos;
        final ArrayList draft;
        final TextView info;
        final LinearLayout list;

        PlaylistEditor(LinearLayout linearLayout, TextView textView, ArrayList arrayList) {
            this.list = linearLayout;
            this.info = textView;
            this.draft = arrayList;
        }

        @Override
        public void run() {
            int i;
            this.list.removeAllViews();
            this.info.setText("已选 " + this.draft.size() + " 张   ·   点按 ＋ 添加，箭头调整顺序");
            ArrayList arrayList = new ArrayList(this.draft);
            BitSet bitSetAll = Home.this.core.all();
            int i2 = 0;
            for (int iNextSetBit = bitSetAll.nextSetBit(0); iNextSetBit >= 0; iNextSetBit = bitSetAll.nextSetBit(iNextSetBit + 1)) {
                if (!arrayList.contains(Integer.valueOf(iNextSetBit))) {
                    arrayList.add(Integer.valueOf(iNextSetBit));
                }
            }
            if (arrayList.size() > 30) {
                LinearLayout linearLayoutRow = Home.this.row(this.list);
                Home.this.button(linearLayoutRow, "上一页", false, this::runAction0);
                Home.this.button(linearLayoutRow, ((this.pos / 30) + 1) + " / " + ((arrayList.size() + 29) / 30), false, this::runAction1);
                Home.this.button(linearLayoutRow, "下一页", false, () -> this.runAction2(arrayList));
            }
            Iterator it = arrayList.subList(this.pos, Math.min(this.pos + 30, arrayList.size())).iterator();
            while (it.hasNext()) {
                int iIntValue = ((Integer) it.next()).intValue();
                int iIndexOf = this.draft.indexOf(Integer.valueOf(iIntValue));
                LinearLayout linearLayoutRow2 = Home.this.row(this.list);
                ImageView imageView = new ImageView(Home.this);
                Home.this.roundImage(imageView);
                Home.this.bind(imageView, iIntValue, true);
                linearLayoutRow2.addView(imageView, Home.this.dp(58), Home.this.dp(44));
                String str = iIndexOf < 0 ? "" : String.format(Locale.ROOT, "%02d   ", Integer.valueOf(iIndexOf + 1));
                Home home = Home.this;
                String str2 = str + Home.this.core.name(iIntValue);
                Theme theme = Home.this.skin;
                TextView textViewText = home.text(str2, 13, iIndexOf < 0 ? theme.textSecondary : theme.ink);
                textViewText.setSingleLine();
                textViewText.setEllipsize(TextUtils.TruncateAt.END);
                Home.this.add(linearLayoutRow2, textViewText, 44);
                int[] iArr = {-1, 1, i2};
                for (int i3 = i2; i3 < 3; i3++) {
                    int i4 = iArr[i3];
                    if (i4 == 0 || (iIndexOf >= 0 && (i = iIndexOf + i4) >= 0 && i < this.draft.size())) {
                        TextView textViewText2 = Home.this.text(i4 == 0 ? iIndexOf < 0 ? "＋" : "−" : i4 < 0 ? "↑" : "↓", 20, Home.this.skin.ink);
                        textViewText2.setGravity(17);
                        linearLayoutRow2.addView(textViewText2, Home.this.dp(42), Home.this.dp(46));
                        final ArrayList draftItems = this.draft;
                        textViewText2.setOnClickListener((clickedView) -> this.runAction3(i4, draftItems, iIndexOf, iIntValue, clickedView));
                    }
                }
                i2 = 0;
            }
        }

        void runAction0() {
            this.pos = Math.max(0, this.pos - 30);
            run();
        }

        void runAction1() {
            this.pos = 0;
            run();
        }

        void runAction2(ArrayList arrayList) {
            if (this.pos + 30 < arrayList.size()) {
                this.pos += 30;
            }
            run();
        }

        void runAction3(int i, ArrayList arrayList, int i2, int i3, View view) {
            if (i != 0) {
                Collections.swap(arrayList, i2, i + i2);
            } else if (i2 < 0) {
                arrayList.add(Integer.valueOf(i3));
            } else {
                arrayList.remove(i2);
            }
            run();
        }
    }

    void playlistAction11(ArrayList arrayList, DialogInterface dialogInterface, int i) {
        if (arrayList.isEmpty()) {
            message("请至少添加一张壁纸，原有列表已保留。");
        } else {
            this.core.set(((Integer) arrayList.get(0)).intValue(), this.core.p.edit().remove("scope").putString("list", TextUtils.join(",", arrayList)).putBoolean("custom", true).putBoolean("only", false));
            refresh();
        }
    }

    void providers() {
        LinearLayout linearLayoutBox = box(false);
        linearLayoutBox.setPadding(dp(16), 0, dp(16), 0);
        Sheet sheetCreate = new Sheet.Builder(this).tag("01  /  SOURCES").setTitle("在线图源").setView(linearLayoutBox).setPositiveButton("关闭", null).create();
        String[] strArr = {"今日风景", "随机风景 · SFW", "星云摄影", "精选自然风光", "随机摄影"};
        for (int i = 0; i < Core.sources.length; i++) {
            LinearLayout linearLayoutRow = row(linearLayoutBox);
            final int provider = i;
            button(linearLayoutRow, Core.sources[i], false, () -> this.selectProvider(sheetCreate, provider));
            add(linearLayoutRow, text(this.core.p.getString("result" + i, strArr[i]), 13, this.skin.textSecondary), 48);
        }
        add(linearLayoutBox, text("点选图源获取一张，重复图片自动跳过。", 13, this.skin.textSecondary), 44);
        sheetCreate.show();
    }

    void selectProvider(Sheet sheet, int i) {
        sheet.dismiss();
        load(i, null);
    }

    void refresh() {
        String str;
        int i;
        this.core.invalidate();
        boolean z = true;
        this.revision++;
        this.page.removeAllViews();
        LinearLayout linearLayoutRow = null;
        this.hero = null;
        decorate();
        if (this.tab == 2) {
            appearance();
            return;
        }
        if (this.tab == 3) {
            this.discover.render();
            return;
        }
        int i2 = 13;
        int i3 = -2;
        if (this.tab == 1) {
            LinearLayout linearLayoutBox = box(this.wide);
            linearLayoutBox.setGravity(48);
            add(this.page, linearLayoutBox, -2);
            LinearLayout linearLayoutCard = Ui.card(this);
            LinearLayout linearLayoutCard2 = Ui.card(this);
            add(linearLayoutBox, linearLayoutCard, -2);
            add(linearLayoutBox, linearLayoutCard2, -2);
            section(linearLayoutCard, "当前画面");
            this.hero = new DisplayFit.Preview(this);
            roundImage(this.hero);
            add(linearLayoutCard, this.hero, this.wide ? 298 : 185);
            this.title = text("", 16, this.skin.textPrimary);
            add(linearLayoutCard, this.title, 40);
            preview();
            LinearLayout linearLayoutRow2 = row(linearLayoutCard);
            if (this.core.mode() != 6) {
                button(linearLayoutRow2, "上一张", false, this::previousWallpaper);
                button(linearLayoutRow2, "下一张", false, this::nextWallpaper);
            }
            button(linearLayoutCard, "调整当前图片", false, this::editWallpaper);
            button(linearLayoutRow2, "系统预览与应用", true, this::apply);
            section(linearLayoutCard2, "轮换间隔");
            int i4 = 0;
            while (i4 < 6) {
                LinearLayout linearLayoutRow3 = row(linearLayoutCard2);
                int iEnd = i4 + 3;
                int i5 = i4;
                while (i5 < iEnd) {
                    final int intervalMode = i5;
                    button(linearLayoutRow3, Core.modes[i5], i5 == this.core.mode(), () -> this.selectInterval(intervalMode));
                    i5++;
                }
                i4 = iEnd;
            }
            LinearLayout linearLayoutRow4 = row(linearLayoutCard2);
            button(linearLayoutRow4, "自定义 · " + this.core.duration(), this.core.mode() == 7, this::intervalDialog);
            button(linearLayoutRow4, "按时段 · 均分全天", this.core.mode() == 6, this::useDaySchedule);
            String string = this.core.p.getString("scope", "");
            boolean z2 = this.core.p.getBoolean("custom", false);
            boolean z3 = this.core.p.getBoolean("only", false);
            if (this.core.mode() != 6) {
                section(linearLayoutCard2, "播放顺序");
                LinearLayout linearLayoutRow5 = row(linearLayoutCard2);
                int i6 = 0;
                for (int i7 = 3; i6 < i7; i7 = 3) {
                    final int sequenceMode = i6;
                    button(linearLayoutRow5, new String[]{"顺序循环", "乱序循环", "随机播放"}[i6], this.core.sequence() == i6, () -> this.chooseSequence(sequenceMode));
                    i6++;
                }
                if (this.core.sequence() == 2) {
                    add(linearLayoutCard2, text("随机抽取，连续两张不重复。", 13, this.skin.textSecondary), 32);
                }
            }
            section(linearLayoutCard2, "播放范围");
            LinearLayout linearLayoutRow6 = row(linearLayoutCard2);
            int i8 = 0;
            for (int i9 = 2; i8 < i9; i9 = 2) {
                boolean z4 = i8 == 1;
                button(linearLayoutRow6, z4 ? "仅收藏" : "全库", string.isEmpty() && !z2 && z4 == z3, () -> this.setFavoritesOnly(z4));
                i8++;
            }
            button(linearLayoutRow6, z2 ? "编辑列表" : "自定义列表", z2, this::playlist);
            if (!string.isEmpty()) {
                button(linearLayoutCard2, "正在轮播 · " + this.library.label(string), true, () -> this.openAlbum(string));
            }
            ArrayList<Integer> arrayListOrder = this.core.order();
            section(linearLayoutCard2, "轮播判定条件");
            final boolean orientFilter = this.core.p.getBoolean("orientFilter", true);
            button(linearLayoutCard2, orientFilter ? "按屏幕方向筛选壁纸 · 开" : "按屏幕方向筛选壁纸 · 关", orientFilter, new Runnable() {
                @Override
                public void run() {
                    core.p.edit().putBoolean("orientFilter", !core.p.getBoolean("orientFilter", true)).apply();
                    core.invalidate();
                    refresh();
                }
            });
            int dirCount = 0;
            for (Integer integer : arrayListOrder) {
                if (this.core.suits(integer.intValue(), isLandscape())) {
                    dirCount++;
                }
            }
            ArrayList<Integer> dirOrder = this.core.order(isLandscape());
            String dirName = isLandscape() ? "横屏" : "竖屏";
            int anchor = this.core.p.getInt("anchor", 0);
            boolean anchorOverride = arrayListOrder.contains(Integer.valueOf(anchor)) && !this.core.suits(anchor, isLandscape());
            add(linearLayoutCard2, text(orientFilter
                    ? (dirCount == 0 ? "当前方向 " + dirName + " 无适配图，已回退全部 " + arrayListOrder.size() + " 张" : "当前方向 " + dirName + "：适配 " + dirCount + " 张 · 参与轮换 " + dirOrder.size() + " 张" + (anchorOverride ? "（含当前手选 1 张）" : ""))
                    : "按屏幕方向筛选已关闭：两个方向共用全部 " + arrayListOrder.size() + " 张", 13, this.skin.textSecondary), 44);
            if (orientFilter) {
                add(linearLayoutCard2, text("方向变化时使用对应方向队列；当前方向无适配图时回退全部范围；手选当前图在目标方向优先保留。", 12, this.skin.textSecondary), 32);
            }
            if (this.core.mode() == 6) {
                for (int i10 = 0; i10 < Math.min(12, dirOrder.size()); i10++) {
                    int size = (((86400 * i10) + dirOrder.size()) - 1) / dirOrder.size();
                    add(linearLayoutCard, text(String.format(Locale.ROOT, "%02d:%02d:%02d    %s", Integer.valueOf(size / 3600), Integer.valueOf((size / 60) % 60), Integer.valueOf(size % 60), this.core.name(dirOrder.get(i10).intValue())), 13, this.skin.textSecondary), 32);
                }
                if (dirOrder.size() > 12) {
                    add(linearLayoutCard, text("仅显示前 12 个时段", 12, this.skin.textSecondary), 32);
                }
            } else {
                boolean z5 = this.core.p.getBoolean("tap", false);
                button(linearLayoutCard, z5 ? "双击换图 · 已开启" : "双击换图 · 已关闭", z5, () -> this.toggleDoubleTap(z5));
            }
            add(linearLayoutCard2, text("当前方向参与轮换 " + dirOrder.size() + " 张   ·   桌面不可见时暂停绘制", 13, this.skin.textSecondary), 44);
            return;
        }
        if (!this.library.editing) {
            LinearLayout linearLayoutBox2 = box(this.wide);
            add(this.page, linearLayoutBox2, -2);
            LinearLayout linearLayoutRow7 = row(linearLayoutBox2);
            button(linearLayoutRow7, "全部 " + this.library.filter(false).cardinality(), !this.filterStars, this::showAll);
            button(linearLayoutRow7, "收藏 " + this.library.filter(true).cardinality(), this.filterStars, this::showFavorites);
            LinearLayout linearLayoutRow8 = row(linearLayoutBox2);
            button(linearLayoutRow8, "本地选图", false, this::chooseImages);
            button(linearLayoutRow8, "文件夹建册", false, this::chooseFolder);
            button(linearLayoutRow8, "更多图源", false, this::providers);
            button(linearLayoutRow8, "二次元发现", true, this::openSettings);
        }
        this.library.tools(this.page);
        if (this.busy) {
            str = "正在处理图片…";
        } else if (this.library.editing) {
            str = "已选 " + this.library.selected.cardinality() + " 张 · 按返回键退出多选";
        } else {
            str = this.notice.isEmpty() ? "点按进入调度 · 长按多选 · 点 ⋯ 查看详情与编辑" : this.notice;
        }
        this.status = text(str, 13, this.skin.textSecondary);
        add(this.page, this.status, -2);
        this.grid = box(false);
        add(this.page, this.grid, -2);
        BitSet bitSetFilter = this.library.filter();
        long plan=Policy.grid(getResources().getConfiguration().screenWidthDp,wide,
                bitSetFilter.cardinality(),core.p.getInt("perPage",30),pageNo);
        int iMax=(int)(plan>>>48);
        int i11=(int)(plan>>>32)&65535;
        int iMax2=(int)(plan>>>16)&65535;
        pageNo=(int)plan&65535;
        if (iMax2 > 1) {
            LinearLayout linearLayoutRow9 = row(this.grid);
            button(linearLayoutRow9, "上一页", false, this::previousPage);
            button(linearLayoutRow9, (this.pageNo + 1) + " / " + iMax2, false, this::firstPage);
            button(linearLayoutRow9, "下一页", false, () -> this.nextPage(iMax2));
        }
        Iterator<Integer> it = this.library.sorted(bitSetFilter).iterator();
        int i12 = -1;
        int i13 = 0;
        while (it.hasNext()) {
            int iIntValue = it.next().intValue();
            i12 += z ? 1 : 0;
            if (i12 >= this.pageNo * i11) {
                if (i12 >= (this.pageNo + (z ? 1 : 0)) * i11) {
                    break;
                }
                int i14 = i13 + 1;
                if (i13 % iMax == 0) {
                    linearLayoutRow = row(this.grid);
                }
                LinearLayout linearLayoutBox3 = box(false);
                linearLayoutBox3.setBackground(Ui.surface(this, false));
                add(linearLayoutRow, linearLayoutBox3, i3);
                ImageView imageView = new ImageView(this);
                roundImage(imageView);
                imageView.setContentDescription(this.core.name(iIntValue));
                add(linearLayoutBox3, imageView, this.wide ? 158 : 116);
                bind(imageView, iIntValue, z);
                if (this.core.p.getBoolean("fitThumb", z)) {
                    imageView.setScaleType(ImageView.ScaleType.FIT_CENTER);
                }
                if (this.library.editing && this.library.selected.get(iIntValue)) {
                    linearLayoutBox3.setBackground(Ui.surface(this, z));
                }
                imageView.setOnLongClickListener((clickedView) -> this.beginSelection(iIntValue, clickedView));
                imageView.setOnClickListener((clickedView) -> this.openOrToggle(iIntValue, clickedView));
                LinearLayout linearLayoutRow10 = row(linearLayoutBox3);
                boolean z6 = this.core.stars().get(iIntValue);
                TextView textViewText = text(((this.library.editing && this.library.selected.get(iIntValue)) ? "✓ " : "") + this.core.name(iIntValue), i2, this.skin.textPrimary);
                textViewText.setSingleLine();
                textViewText.setEllipsize(TextUtils.TruncateAt.END);
                add(linearLayoutRow10, textViewText, 44);
                textViewText.setOnClickListener((clickedView) -> imageView.performClick());
                String str2 = z6 ? "★" : "☆";
                Theme theme = this.skin;
                TextView textViewText2 = text(str2, 22, z6 ? theme.accentStart : theme.textSecondary);
                textViewText2.setGravity(17);
                textViewText2.setContentDescription(z6 ? "取消收藏" : "收藏");
                textViewText2.setOnClickListener((clickedView) -> this.toggleFavorite(iIntValue, clickedView));
                if (!this.library.editing) {
                    linearLayoutRow10.addView(textViewText2, dp(44), dp(44));
                }
                if (!this.library.editing) {
                    TextView textViewText3 = text("⋯", 22, this.skin.textSecondary);
                    textViewText3.setGravity(17);
                    textViewText3.setContentDescription("图片详情与操作");
                    textViewText3.setOnClickListener((clickedView) -> this.showDetails(iIntValue, clickedView));
                    linearLayoutRow10.addView(textViewText3, dp(44), dp(44));
                }
                i13 = i14;
                z = true;
                i2 = 13;
                i3 = -2;
            }
        }
        if (i13 == 0) {
            add(this.grid, text(this.library.adding ? "图库中没有其他可添加的图片。" : "当前范围暂无图片，可调整搜索或添加图片。", 15, this.skin.textSecondary), 90);
        }
        while (true) {
            int i15 = i13 + 1;
            if (i13 % iMax != 0) {
                add(linearLayoutRow, new View(this), 1);
                i13 = i15;
            } else {
                return;
            }
        }
    }

    void previousWallpaper() {
        this.core.step(-1, isLandscape());
        preview();
    }

    void nextWallpaper() {
        this.core.step(1, isLandscape());
        preview();
    }

    void editWallpaper() {
        int i = this.displayed;
        if (i >= 3) {
            DisplayFit.edit(this, i);
        } else {
            message("内置场景会按屏幕尺寸绘制。");
        }
    }

    void selectInterval(int i) {
        this.core.set(this.core.current(isLandscape()), this.core.p.edit().putInt("mode", i));
        refresh();
    }

    void useDaySchedule() {
        this.core.set(this.core.current(isLandscape()), this.core.p.edit().putInt("mode", 6));
        refresh();
    }

    void chooseSequence(int i) {
        this.core.set(this.core.current(isLandscape()), this.core.p.edit().putBoolean("mix", i == 1).putBoolean("random", i == 2));
        refresh();
    }

    void setFavoritesOnly(boolean z) {
        if (z && this.core.stars().isEmpty()) {
            message("请先在图库收藏壁纸。");
        } else {
            this.core.set(this.core.current(isLandscape()), this.core.p.edit().remove("scope").putBoolean("only", z).putBoolean("custom", false));
            refresh();
        }
    }

    void openAlbum(String str) {
        this.library.open(str);
    }

    void toggleDoubleTap(boolean z) {
        this.core.p.edit().putBoolean("tap", !z).apply();
        refresh();
    }

    void showAll() {
        this.filterStars = false;
        this.pageNo = 0;
        refresh();
    }

    void showFavorites() {
        this.filterStars = true;
        this.pageNo = 0;
        refresh();
    }

    void chooseImages() {
        if (this.busy) {
            return;
        }
        startActivityForResult(new Intent("android.intent.action.OPEN_DOCUMENT").addCategory("android.intent.category.OPENABLE").setType("image/*").putExtra("android.intent.extra.ALLOW_MULTIPLE", true), 8);
    }

    void chooseFolder() {
        Folder.choose(this);
    }

    void openSettings() {
        go(3);
    }

    void previousPage() {
        this.pageNo = Math.max(0, this.pageNo - 1);
        go(0);
    }

    void firstPage() {
        this.pageNo = 0;
        go(0);
    }

    void nextPage(int i) {
        this.pageNo = Math.min(i - 1, this.pageNo + 1);
        go(0);
    }

    boolean beginSelection(int i, View view) {
        this.library.editing = true;
        this.library.selected.set(i);
        refresh();
        return true;
    }

    void openOrToggle(int i, View view) {
        if (this.library.editing) {
            this.library.toggle(i);
        } else {
            this.core.select(i);
            go(1);
        }
    }

    void toggleFavorite(int i, View view) {
        BitSet bitSetStars = this.core.stars();
        bitSetStars.flip(i);
        Core core = this.core;
        int iCurrent = this.core.current(isLandscape());
        SharedPreferences.Editor editorPutString = this.core.p.edit().putString("starsV2", Core.encode(bitSetStars));
        boolean z = false;
        if (this.core.p.getBoolean("only", false) && !bitSetStars.isEmpty()) {
            z = true;
        }
        core.set(iCurrent, editorPutString.putBoolean("only", z));
        refresh();
    }

    void showDetails(int i, View view) {
        this.library.details(i);
    }

    void roundImage(ImageView imageView) {
        imageView.setBackground(Ui.round(this.skin.bgSurface2, dp(this.skin.tileRadiusDp), 0, 0));
        imageView.setClipToOutline(true);
    }

    void message(String str) {
        new Sheet.Builder(this).setTitle("提示").setMessage(str).setPositiveButton("知道了", null).show();
    }

    @Override
    protected void onDestroy() {
        this.closed = true;
        this.discover.token++;
        Iterator it = new HashSet(this.sheets).iterator();
        while (it.hasNext()) {
            ((Sheet) it.next()).dismiss();
        }
        super.onDestroy();
    }

    @Override
    protected void onSaveInstanceState(Bundle bundle) {
        super.onSaveInstanceState(bundle);
        bundle.putInt("tab", this.tab);
        bundle.putBoolean("stars", this.filterStars);
        bundle.putString("group", this.library.group);
        bundle.putString("search", this.library.query);
    }

    @Override
    public void onBackPressed() {
        if (this.tab != 0) {
            go(0);
            return;
        }
        if (this.library.editing) {
            this.library.finish("");
            return;
        }
        if (!this.library.query.isEmpty()) {
            this.library.query = "";
            refresh();
        } else if (this.library.group.isEmpty()) {
            super.onBackPressed();
        } else {
            this.library.open("");
        }
    }

    void apply() {
        try {
            startActivity(new Intent("android.service.wallpaper.CHANGE_LIVE_WALLPAPER").putExtra("android.service.wallpaper.extra.LIVE_WALLPAPER_COMPONENT", new ComponentName(this, (Class<?>) Walls.class)));
        } catch (ActivityNotFoundException e) {
            message("请在系统动态壁纸中选择 Kabewe 引擎。");
        }
    }

    @Override
    protected void onActivityResult(int i, int i2, Intent intent) {
        super.onActivityResult(i, i2, intent);
        if (i == 81 && i2 == -1 && intent != null && intent.getData() != null) {
            Folder.load(this, intent.getData());
            return;
        }
        if (i != 8 || i2 != -1 || intent == null) {
            return;
        }
        ArrayList<Uri> arrayList = new ArrayList<>();
        ClipData clipData = intent.getClipData();
        if (clipData != null) {
            for (int i3 = 0; i3 < Math.min(clipData.getItemCount(), 60); i3++) {
                arrayList.add(clipData.getItemAt(i3).getUri());
            }
        } else if (intent.getData() != null) {
            arrayList.add(intent.getData());
        }
        load(-1, arrayList);
    }

    void load(int i, ArrayList<Uri> arrayList) {
        if (this.busy || this.discover.working) {
            return;
        }
        String str = this.library.group;
        this.busy = true;
        this.status.setText("正在获取并检查图片…");
        final int importProvider = i;
        Core.NET.execute(() -> this.importImages(importProvider, arrayList, str));
    }

    void importImages(int i, ArrayList arrayList, String str) {
        String message;
        String str2;
        int i2;
        int i3;
        int iCardinality = this.core.all().cardinality();
        BitSet bitSet = new BitSet();
        int iFetch = -1;
        int i4 = 0;
        if (i >= 0) {
            try {
                iFetch = this.core.fetch(i);
                bitSet.set(iFetch);
                this.core.p.edit().putString("source" + iFetch, Core.sources[i]).apply();
                str2 = "";
                i2 = 0;
            } catch (Exception e) {
                if (e instanceof SocketTimeoutException) {
                    message = "连接超时";
                } else if (e instanceof UnknownHostException) {
                    message = "无法解析图源地址";
                } else if (e instanceof SSLException) {
                    message = "安全连接失败";
                } else if (e instanceof JSONException) {
                    message = "图源返回格式异常";
                } else {
                    message = (e.getMessage() == null || !e.getMessage().matches("HTTP [0-9]+")) ? "图片不可用或超过限额" : e.getMessage();
                }
                str2 = message;
                i2 = 1;
            }
            i3 = iFetch;
        } else {
            Iterator it = arrayList.iterator();
            while (it.hasNext()) {
                Uri uri = (Uri) it.next();
                try {
                    if (!"content".equals(uri.getScheme())) {
                        throw new IOException();
                    }
                    InputStream inputStreamOpenInputStream = getContentResolver().openInputStream(uri);
                    try {
                        iFetch = this.core.store(inputStreamOpenInputStream, "本地图片 · " + (this.core.all().cardinality() - 2));
                        bitSet.set(iFetch);
                        if (inputStreamOpenInputStream != null) {
                            inputStreamOpenInputStream.close();
                        }
                    } catch (Throwable th) {
                        if (inputStreamOpenInputStream != null) {
                            try {
                                inputStreamOpenInputStream.close();
                            } catch (Throwable th2) {
                                th.addSuppressed(th2);
                            }
                        }
                        throw th;
                    }
                } catch (Exception e2) {
                    i4++;
                }
            }
            str2 = "";
            i2 = i4;
            i3 = iFetch;
        }
        Library.change(this.core, str, bitSet, true);
        final int importProvider = i;
        final String resultMessage = str2;
        final int resultCount = i2;
        runOnUiThread(() -> this.finishImport(importProvider, i3, resultMessage, iCardinality, resultCount));
    }

    void finishImport(int i, int i2, String str, int i3, int i4) {
        StringBuilder sbAppend;
        String string;
        String str2;
        this.busy = false;
        if (isDestroyed()) {
            return;
        }
        if (i >= 0) {
            SharedPreferences.Editor editorEdit = this.core.p.edit();
            String str3 = "result" + i;
            if (i2 < 0) {
                str2 = str;
            } else {
                str2 = this.core.all().cardinality() > i3 ? "已添加" : "图片已存在";
            }
            editorEdit.putString(str3, str2).apply();
        }
        StringBuilder sbAppend2 = new StringBuilder().append(i < 0 ? "" : Core.sources[i] + "  ·  ");
        if (i2 < 0) {
            if (i < 0) {
                string = "未添加图片，请检查格式或图库限额。";
            } else {
                string = "获取失败 · " + str;
            }
            this.notice = sbAppend2.append(string).toString();
            this.filterStars = false;
            if (this.tab == 0) {
                this.library.open(this.library.group);
            }
            if (i2 < 0 || !hasWindowFocus()) {
            }
            message(this.notice);
            return;
        }
        sbAppend = new StringBuilder().append("新增 ").append(this.core.all().cardinality() - i3).append(" 张，重复图片自动复用，失败 ").append(i4);
        str = " 张。";
        string = sbAppend.append(str).toString();
        this.notice = sbAppend2.append(string).toString();
        this.filterStars = false;
        if (this.tab == 0) {
            this.library.open(this.library.group);
        }
        if (i2 < 0) {
        }
    }
}
