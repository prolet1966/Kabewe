package app.kabewe.engine;

import android.app.Activity;
import android.content.DialogInterface;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.Drawable;
import android.util.DisplayMetrics;
import android.util.LruCache;
import android.view.View;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.SeekBar;
import android.widget.TextView;
import java.util.ArrayList;
import java.util.BitSet;

final class DisplayFit {
    int background;
    int mode;
    boolean scroll;
    int x;
    int y;
    int zoom;
    static final String[] modes = {"自动适配", "完整显示", "铺满屏幕"};
    static final String[] colors = {"取色渐变", "深色", "纯黑", "亚克力"};
    private static final LruCache<Integer, Bitmap> soft = new LruCache<>(8);

    interface Change {
        void set(int i);
    }

    static String key(int i) {
        return i < 0 ? "fitDefault" : "fit:" + i;
    }

    static String key(int i, boolean landscape) {
        if (i < 0) {
            return landscape ? "fitLDefault" : "fitPDefault";
        }
        return (landscape ? "fitL:" : "fitP:") + i;
    }

    DisplayFit(SharedPreferences sharedPreferences, int i) {
        this(sharedPreferences, i, false);
    }

    DisplayFit(SharedPreferences sharedPreferences, int i, boolean landscape) {
        this.zoom = 100;
        this.scroll = sharedPreferences.getBoolean("portraitPan", false);
        String value = sharedPreferences.getString(key(i, landscape), null);
        if (value == null) {
            value = sharedPreferences.getString(key(i), null);
        }
        if (value == null && i >= 0) {
            value = sharedPreferences.getString(key(-1, landscape), null);
            if (value == null) {
                value = sharedPreferences.getString(key(-1), null);
            }
        }
        applyEncoded(value);
    }

    void applyEncoded(String value) {
        int m = 0;
        int b = 3;
        int z = 100;
        int px = 0;
        int py = 0;
        if (value != null && !value.isEmpty()) {
            try {
                String[] parts = value.split(",");
                if (parts.length >= 5) {
                    m = Integer.parseInt(parts[0].trim());
                    b = Integer.parseInt(parts[1].trim());
                    z = Integer.parseInt(parts[2].trim());
                    px = Integer.parseInt(parts[3].trim());
                    py = Integer.parseInt(parts[4].trim());
                }
            } catch (Exception ignored) {
                m = 0;
                b = 3;
                z = 100;
                px = 0;
                py = 0;
            }
        }
        long fit=Policy.fit(m,b,z,px,py);
        this.mode=(int)(fit>>>32);
        this.background=(int)(fit>>>24)&255;
        this.zoom=(int)(fit>>>16)&255;
        this.x=((int)(fit>>>8)&255)-100;
        this.y=((int)fit&255)-100;
    }

    static int clamp(int value, int min, int max) {
        return Math.max(min, Math.min(max, value));
    }

    String encode() {
        return this.mode + "," + this.background + "," + this.zoom + "," + this.x + "," + this.y;
    }

    static int tone(Bitmap bitmap, boolean z) {
        int x=(int)(bitmap.getWidth()*(z?0.84f:0.16f));
        int h=bitmap.getHeight();
        return Policy.tone(bitmap.getPixel(x,h/5),bitmap.getPixel(x,2*h/5),
                bitmap.getPixel(x,3*h/5),bitmap.getPixel(x,4*h/5));
    }

    static Bitmap frosted(Bitmap bitmap) {
        int generationId = bitmap.getGenerationId();
        Bitmap bitmap2 = soft.get(Integer.valueOf(generationId));
        if (bitmap2 != null) {
            return bitmap2;
        }
        Bitmap bitmapCreateBitmap = Bitmap.createBitmap(32, 32, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bitmapCreateBitmap);
        canvas.drawColor(-14076854);
        canvas.drawBitmap(bitmap, (Rect) null, new Rect(0, 0, 32, 32), new Paint(2));
        int[] pixels=new int[2048];
        bitmapCreateBitmap.getPixels(pixels,0,32,0,0,32,32);
        Policy.blur(pixels);
        bitmapCreateBitmap.setPixels(pixels,0,32,0,0,32,32);
        soft.put(Integer.valueOf(generationId), bitmapCreateBitmap);
        return bitmapCreateBitmap;
    }

    void paint(Canvas canvas, Bitmap bitmap, float f, float f2) {
        paint(canvas, bitmap, f, f2, 0.5f);
    }

    void paint(Canvas canvas, Bitmap bitmap, float f, float f2, float f3) {
        float f4;
        float f5;
        float f6;
        Rect rect;
        Paint paint;
        float f7;
        int width = bitmap.getWidth();
        int height = bitmap.getHeight();
        Framing framing = new Framing(width, height, f, f2, this.mode, this.zoom, this.x, this.y, this.scroll, f3);
        float f8 = framing.width;
        float f9 = framing.height;
        float f10 = framing.left;
        float f11 = framing.top;
        Paint paint2 = new Paint(2);
        boolean z = f8 + 0.1f < f || 0.1f + f9 < f2 || bitmap.hasAlpha();
        if (this.background == 3 && z) {
            float f12 = width;
            float f13 = height;
            float fMax = Math.max(f / f12, f2 / f13);
            float f14 = (f - (f12 * fMax)) / 2.0f;
            float f15 = (f2 - (fMax * f13)) / 2.0f;
            canvas.drawBitmap(frosted(bitmap), (Rect) null, new RectF(f14, f15, f - f14, f2 - f15), paint2);
            paint2.setShader(new LinearGradient(0.0f, 0.0f, 0.0f, f2, 1195726192, -2011683268, Shader.TileMode.CLAMP));
            f5 = f9;
            f4 = f8;
            canvas.drawRect(0.0f, 0.0f, f, f2, paint2);
            paint2.setShader(null);
            f6 = f10;
            rect = null;
            paint = paint2;
            f7 = f11;
        } else {
            f4 = f8;
            f5 = f9;
            if (this.background != 0 || !z) {
                f6 = f10;
                rect = null;
                paint = paint2;
                f7 = f11;
                canvas.drawColor(this.background == 2 ? -16777216 : -15722715);
            } else {
                paint2.setShader(new LinearGradient(0.0f, 0.0f, f, f2, tone(bitmap, false), tone(bitmap, true), Shader.TileMode.CLAMP));
                f7 = f11;
                paint = paint2;
                rect = null;
                f6 = f10;
                canvas.drawRect(0.0f, 0.0f, f, f2, paint);
                paint.setShader(null);
            }
        }
        canvas.drawBitmap(bitmap, rect, new RectF(f6, f7, f6 + f4, f7 + f5), paint);
    }

    static class Preview extends ImageView {
        DisplayFit fit;
        boolean landscape;

        Preview(Home home) {
            super(home);
        }

        @Override
        protected void onDraw(Canvas canvas) {
            Drawable drawable = getDrawable();
            Bitmap drawableBitmap = drawable instanceof BitmapDrawable ? ((BitmapDrawable) drawable).getBitmap() : null;
            if (this.fit == null || drawableBitmap == null) {
                super.onDraw(canvas);
                return;
            }
            DisplayMetrics displayMetrics = new DisplayMetrics();
            ((Activity) getContext()).getWindowManager().getDefaultDisplay().getRealMetrics(displayMetrics);
            int dw = displayMetrics.widthPixels;
            int dh = displayMetrics.heightPixels;
            if ((this.landscape && dw < dh) || (!this.landscape && dw > dh)) {
                int tmp = dw;
                dw = dh;
                dh = tmp;
            }
            if (dw <= 0 || dh <= 0) {
                super.onDraw(canvas);
                return;
            }
            float fMin = Math.min((float) getWidth() / dw, (float) getHeight() / dh);
            float f = dw * fMin;
            float f2 = dh * fMin;
            canvas.save();
            canvas.translate((getWidth() - f) / 2.0f, (getHeight() - f2) / 2.0f);
            canvas.clipRect(0.0f, 0.0f, f, f2);
            this.fit.paint(canvas, drawableBitmap, f, f2);
            canvas.restore();
        }
    }

    static void edit(final Home home, final int slot) {
        final SharedPreferences p = home.core.p;
        final DisplayFit[] fits = {new DisplayFit(p, slot, false), new DisplayFit(p, slot, true)};
        final int[] tab = {home.isLandscape() ? 1 : 0};
        final boolean[] dirty = {false, false};
        int previewSlot = slot;
        if (slot < 0) {
            previewSlot = home.core.current(tab[0] == 1);
            if (previewSlot < 3) {
                previewSlot = home.core.all().nextSetBit(3);
            }
        }
        final LinearLayout card = Ui.card(home);
        final Preview preview = new Preview(home);
        preview.landscape = tab[0] == 1;
        preview.fit = fits[tab[0]];
        if (previewSlot >= 3) {
            home.add(card, preview, 180);
            home.bind(preview, previewSlot, false);
        }
        home.add(card, home.text("竖屏和横屏分别保存适配参数。预设和批量应用只作用于当前选中的方向。自动适配默认保留全图；缩放超过 100% 可能裁边。", 13, home.skin.textSecondary), -2);
        final LinearLayout tabRow = home.row(card);
        final LinearLayout editor = home.box(false);
        home.add(card, editor, -2);
        final Runnable[] render = new Runnable[2];
        render[0] = new Runnable() {
            @Override
            public void run() {
                tabRow.removeAllViews();
                for (int n = 0; n < 2; n++) {
                    final int k = n;
                    home.button(tabRow, k == 0 ? "竖屏" : "横屏", tab[0] == k, new Runnable() {
                        @Override
                        public void run() {
                            if (tab[0] == k) {
                                return;
                            }
                            tab[0] = k;
                            preview.landscape = k == 1;
                            preview.fit = fits[k];
                            preview.invalidate();
                            render[0].run();
                            render[1].run();
                        }
                    });
                }
            }
        };
        render[1] = new Runnable() {
            @Override
            public void run() {
                editor.removeAllViews();
                final int idx = tab[0];
                final DisplayFit f = fits[idx];
                home.section(editor, "适配方式");
                options(home, editor, modes, f.mode, new Change() {
                    @Override
                    public void set(int value) {
                        f.mode = value;
                        dirty[idx] = true;
                        preview.invalidate();
                    }
                });
                home.section(editor, "背景样式");
                options(home, editor, colors, f.background, new Change() {
                    @Override
                    public void set(int value) {
                        f.background = value;
                        dirty[idx] = true;
                        preview.invalidate();
                    }
                });
                slider(home, editor, "缩放", 50, 250, f.zoom, new Change() {
                    @Override
                    public void set(int value) {
                        f.zoom = value;
                        dirty[idx] = true;
                        preview.invalidate();
                    }
                });
                slider(home, editor, "左右", -100, 100, f.x, new Change() {
                    @Override
                    public void set(int value) {
                        f.x = value;
                        dirty[idx] = true;
                        preview.invalidate();
                    }
                });
                slider(home, editor, "上下", -100, 100, f.y, new Change() {
                    @Override
                    public void set(int value) {
                        f.y = value;
                        dirty[idx] = true;
                        preview.invalidate();
                    }
                });
            }
        };
        render[0].run();
        render[1].run();
        home.section(card, "预设样式");
        final LinearLayout presetRow = home.row(card);
        home.button(presetRow, "选择预设…", false, new Runnable() {
            @Override
            public void run() {
                showPresetPicker(home, p, fits, tab, dirty, preview, render[1]);
            }
        });
        home.button(presetRow, "保存为预设", false, new Runnable() {
            @Override
            public void run() {
                savePreset(home, p, fits[tab[0]]);
            }
        });
        final Sheet[] sheetRef = new Sheet[1];
        home.button(card, slot < 0 ? "恢复当前方向默认" : "恢复当前方向跟随全局", false, new Runnable() {
            @Override
            public void run() {
                int direction = tab[0];
                SharedPreferences.Editor editor = p.edit();
                editor.remove(key(slot, direction == 1));
                String legacy = p.getString(key(slot), null);
                if (legacy != null) {
                    int other = 1 - direction;
                    if (!p.contains(key(slot, other == 1))) {
                        editor.putString(key(slot, other == 1), legacy);
                    }
                    editor.remove(key(slot));
                }
                editor.apply();
                home.core.invalidate();
                if (sheetRef[0] != null) {
                    sheetRef[0].dismiss();
                }
                home.refresh();
            }
        });
        final Target target = targetFor(home, slot);
        if (target != null) {
            home.button(card, "应用到" + target.label + "（" + target.bits.cardinality() + " 张）", false, new Runnable() {
                @Override
                public void run() {
                    new Sheet.Builder(home).setTitle("应用到" + target.label)
                            .setMessage("将把当前「" + (tab[0] == 1 ? "横屏" : "竖屏") + "」的适配参数覆盖到 " + target.bits.cardinality() + " 张壁纸。已有设置会被覆盖。")
                            .setNegativeButton("取消", null)
                            .setPositiveButton("应用", new DialogInterface.OnClickListener() {
                                @Override
                                public void onClick(DialogInterface dialog, int which) {
                                    SharedPreferences.Editor e = p.edit();
                                    boolean landscape = tab[0] == 1;
                                    String encoded = fits[tab[0]].encode();
                                    for (int index = target.bits.nextSetBit(0); index >= 0; index = target.bits.nextSetBit(index + 1)) {
                                        e.putString(key(index, landscape), encoded);
                                    }
                                    e.apply();
                                    home.core.invalidate();
                                    if (sheetRef[0] != null) {
                                        sheetRef[0].dismiss();
                                    }
                                    home.refresh();
                                }
                            }).show();
                }
            });
        }
        Sheet sheet = new Sheet.Builder(home).setTitle(slot < 0 ? "默认壁纸显示" : "调整这张壁纸").setView(card).setNegativeButton("取消", null).setPositiveButton("保存", new DialogInterface.OnClickListener() {
            @Override
            public void onClick(DialogInterface dialog, int which) {
                SharedPreferences.Editor e = p.edit();
                boolean changed = false;
                for (int n = 0; n < 2; n++) {
                    if (dirty[n]) {
                        e.putString(key(slot, n == 1), fits[n].encode());
                        changed = true;
                    }
                }
                if (changed) {
                    e.apply();
                }
                home.core.invalidate();
                home.refresh();
            }
        }).create();
        sheetRef[0] = sheet;
        sheet.show();
    }

    static final class Target {
        final BitSet bits;
        final String label;

        Target(BitSet bits, String label) {
            this.bits = bits;
            this.label = label;
        }
    }

    static Target targetFor(Home home, int slot) {
        if (slot < 3) {
            return null;
        }
        SharedPreferences p = home.core.p;
        BitSet bits = null;
        String label = null;
        String group = home.library.group;
        if (!group.isEmpty() && p.contains(group) && Library.members(p, group).get(slot)) {
            bits = (BitSet) Library.members(p, group).clone();
            label = "画册「" + p.getString(group, "") + "」";
        }
        if (bits == null) {
            String scope = p.getString("scope", "");
            if (!scope.isEmpty() && p.contains(scope) && Library.members(p, scope).get(slot)) {
                bits = (BitSet) Library.members(p, scope).clone();
                label = "画册「" + p.getString(scope, "") + "」";
            }
        }
        if (bits == null) {
            bits = home.core.all();
            label = "全部壁纸";
        }
        bits = (BitSet) bits.clone();
        bits.clear(0, 3);
        if (bits.isEmpty()) {
            return null;
        }
        return new Target(bits, label);
    }

    static void showPresetPicker(final Home home, final SharedPreferences p, final DisplayFit[] fits, final int[] tab, final boolean[] dirty, final Preview preview, final Runnable refreshEditor) {
        final LinearLayout card = Ui.card(home);
        final Sheet[] picker = new Sheet[1];
        for (final FitPresets.Entry entry : FitPresets.all(p)) {
            home.button(card, entry.name, false, new Runnable() {
                @Override
                public void run() {
                    fits[tab[0]].applyEncoded(entry.value);
                    dirty[tab[0]] = true;
                    preview.invalidate();
                    refreshEditor.run();
                    if (picker[0] != null) {
                        picker[0].dismiss();
                    }
                }
            });
        }
        if (!FitPresets.custom(p).isEmpty()) {
            home.button(card, "管理自定义预设…", false, new Runnable() {
                @Override
                public void run() {
                    showManagePresets(home, p, fits, tab, dirty, preview, refreshEditor, picker);
                }
            });
        }
        Sheet sheet = new Sheet.Builder(home).setTitle("预设样式 · " + (tab[0] == 1 ? "横屏" : "竖屏")).setView(card).setPositiveButton("关闭", null).create();
        picker[0] = sheet;
        sheet.show();
    }

    static void showManagePresets(final Home home, final SharedPreferences p, final DisplayFit[] fits, final int[] tab, final boolean[] dirty, final Preview preview, final Runnable refreshEditor, final Sheet[] picker) {
        final LinearLayout card = Ui.card(home);
        final Sheet[] manager = new Sheet[1];
        for (final FitPresets.Entry entry : FitPresets.custom(p)) {
            home.button(card, "删除 · " + entry.name, false, new Runnable() {
                @Override
                public void run() {
                    FitPresets.remove(p, entry.name);
                    if (manager[0] != null) {
                        manager[0].dismiss();
                    }
                    if (picker[0] != null) {
                        picker[0].dismiss();
                    }
                    showPresetPicker(home, p, fits, tab, dirty, preview, refreshEditor);
                }
            });
        }
        home.add(card, home.text("内置预设不能删除；自定义预设删除后不可恢复。", 13, home.skin.textSecondary), -2);
        Sheet sheet = new Sheet.Builder(home).setTitle("管理自定义预设").setView(card).setPositiveButton("关闭", null).create();
        manager[0] = sheet;
        sheet.show();
    }

    static void savePreset(final Home home, final SharedPreferences p, final DisplayFit fit) {
        final LinearLayout box = home.box(false);
        final EditText editText = new EditText(home);
        editText.setSingleLine(true);
        editText.setTextColor(home.skin.textPrimary);
        editText.setHintTextColor(home.skin.textSecondary);
        editText.setHint("预设名称（1-24 字）");
        home.add(box, editText, -2);
        final TextView errorView = home.text("", 13, home.skin.danger);
        errorView.setVisibility(View.GONE);
        home.add(box, errorView, -2);
        final Sheet sheet = new Sheet.Builder(home).setTitle("保存为预设").setView(box).setNegativeButton("取消", null).setPositiveButton("保存", null).create();
        sheet.primary().setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                String raw = editText.getText().toString();
                String error = FitPresets.validationError(p, raw);
                if (error != null) {
                    editText.setError(null);
                    errorView.setText(error);
                    errorView.setVisibility(View.VISIBLE);
                    return;
                }
                String name = raw.trim();
                if (!FitPresets.save(p, name, fit.encode())) {
                    editText.setError(null);
                    errorView.setText("保存失败");
                    errorView.setVisibility(View.VISIBLE);
                    return;
                }
                sheet.dismiss();
                home.message("已保存预设 · " + name);
            }
        });
        sheet.show();
    }

    static void legacyEdit(Home home, int i) {
        int iCurrent;
        SharedPreferences sharedPreferences = home.core.p;
        if (i < 0) {
            iCurrent = home.core.current();
            if (iCurrent < 3) {
                iCurrent = home.core.all().nextSetBit(3);
            }
        } else {
            iCurrent = i;
        }
        DisplayFit displayFit = new DisplayFit(sharedPreferences, i);
        LinearLayout linearLayoutCard = Ui.card(home);
        Preview preview = new Preview(home);
        preview.fit = displayFit;
        if (iCurrent >= 3) {
            home.add(linearLayoutCard, preview, 180);
            home.bind(preview, iCurrent, false);
        }
        home.add(linearLayoutCard, home.text("自动适配默认保留全图。竖屏滑动仅对横图生效。选择完整显示可关闭滑动，缩放超过 100% 可能裁边。", 13, home.skin.textSecondary), -2);
        options(home, linearLayoutCard, modes, displayFit.mode, (arg0) -> DisplayFit.editAction0(displayFit, preview, arg0));
        options(home, linearLayoutCard, colors, displayFit.background, (arg0) -> DisplayFit.editAction1(displayFit, preview, arg0));
        if (i >= 0) {
            slider(home, linearLayoutCard, "缩放", 50, 250, displayFit.zoom, (arg0) -> DisplayFit.editAction2(displayFit, preview, arg0));
            slider(home, linearLayoutCard, "左右", -100, 100, displayFit.x, (arg0) -> DisplayFit.editAction3(displayFit, preview, arg0));
            slider(home, linearLayoutCard, "上下", -100, 100, displayFit.y, (arg0) -> DisplayFit.editAction4(displayFit, preview, arg0));
        }
        Sheet sheetCreate = new Sheet.Builder(home).setTitle(i < 0 ? "默认壁纸显示" : "调整这张壁纸").setView(linearLayoutCard).setNegativeButton("取消", null).setPositiveButton("保存", (clickedDialog, arg1) -> DisplayFit.editAction5(sharedPreferences, i, displayFit, home, clickedDialog, arg1)).create();
        home.button(linearLayoutCard, i < 0 ? "恢复默认适配" : "恢复跟随全局", false, () -> DisplayFit.editAction6(sharedPreferences, i, sheetCreate, home));
        sheetCreate.show();
    }

    static void editAction0(DisplayFit displayFit, Preview preview, int i) {
        displayFit.mode = i;
        preview.invalidate();
    }

    static void editAction1(DisplayFit displayFit, Preview preview, int i) {
        displayFit.background = i;
        preview.invalidate();
    }

    static void editAction2(DisplayFit displayFit, Preview preview, int i) {
        displayFit.zoom = i;
        preview.invalidate();
    }

    static void editAction3(DisplayFit displayFit, Preview preview, int i) {
        displayFit.x = i;
        preview.invalidate();
    }

    static void editAction4(DisplayFit displayFit, Preview preview, int i) {
        displayFit.y = i;
        preview.invalidate();
    }

    static void editAction5(SharedPreferences sharedPreferences, int i, DisplayFit displayFit, Home home, DialogInterface dialogInterface, int i2) {
        sharedPreferences.edit().putString(key(i), displayFit.encode()).apply();
        home.refresh();
    }

    static void editAction6(SharedPreferences sharedPreferences, int i, Sheet sheet, Home home) {
        sharedPreferences.edit().remove(key(i)).apply();
        sheet.dismiss();
        home.refresh();
    }

    static void options(Home home, LinearLayout linearLayout, String[] strArr, int i, Change change) {
        LinearLayout linearLayoutRow = home.row(linearLayout);
        Runnable[] runnableArr = new Runnable[1];
        final int[] selection = new int[]{i};
        runnableArr[0] = () -> DisplayFit.optionsAction8(linearLayoutRow, strArr, home, selection, change, runnableArr);
        runnableArr[0].run();
    }

    static void optionsAction8(LinearLayout linearLayout, String[] strArr, Home home, int[] iArr, Change change, Runnable[] runnableArr) {
        linearLayout.removeAllViews();
        int i = 0;
        while (i < strArr.length) {
            final int optionIndex = i;
            home.button(linearLayout, strArr[i], iArr[0] == i, () -> DisplayFit.optionsAction7(iArr, optionIndex, change, runnableArr));
            i++;
        }
    }

    static void optionsAction7(int[] iArr, int i, Change change, Runnable[] runnableArr) {
        iArr[0] = i;
        change.set(i);
        runnableArr[0].run();
    }

    static void slider(Home home, LinearLayout linearLayout, String str, int i, int i2, int i3, Change change) {
        LinearLayout linearLayoutRow = home.row(linearLayout);
        TextView textViewText = home.text(str + " " + i3 + "%", 13, home.skin.textPrimary);
        linearLayoutRow.addView(textViewText, home.dp(108), home.dp(42));
        SeekBar seekBar = new SeekBar(home);
        seekBar.setMax(i2 - i);
        seekBar.setProgress(i3 - i);
        seekBar.setContentDescription(str);
        seekBar.setOnSeekBarChangeListener(new SliderListener(textViewText, str, i, change));
        home.add(linearLayoutRow, seekBar, 42);
    }

    static class SliderListener implements SeekBar.OnSeekBarChangeListener {
        final Change change;
        final TextView label;
        final int min;
        final String name;

        SliderListener(TextView textView, String str, int i, Change change) {
            this.label = textView;
            this.name = str;
            this.min = i;
            this.change = change;
        }

        @Override
        public void onProgressChanged(SeekBar seekBar, int i, boolean z) {
            this.label.setText(this.name + " " + (this.min + i) + "%");
            this.change.set(this.min + i);
        }

        @Override
        public void onStartTrackingTouch(SeekBar seekBar) {
        }

        @Override
        public void onStopTrackingTouch(SeekBar seekBar) {
        }
    }
}
