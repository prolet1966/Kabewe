package app.kabewe.engine;

import android.content.DialogInterface;
import android.content.SharedPreferences;
import android.graphics.BitmapFactory;
import android.text.TextUtils;
import android.util.Base64;
import android.view.View;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import java.util.ArrayList;
import java.util.BitSet;
import java.util.Collections;
import java.util.Comparator;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.UUID;

final class Library {
    final Home a;
    boolean adding;
    final Core c;
    boolean editing;
    final SharedPreferences p;
    String group = "";
    final BitSet selected = new BitSet();
    String query = "";

    Library(Home home) {
        this.a = home;
        this.c = this.a.core;
        this.p = this.c.p;
    }

    static List<String> keys(SharedPreferences sharedPreferences) {
        ArrayList arrayList = new ArrayList(sharedPreferences.getStringSet("groups", Collections.emptySet()));
        Collections.sort(arrayList, Comparator.comparing((entryValue) -> Library.keysAction0(sharedPreferences, (String) entryValue)));
        return arrayList;
    }

    static String keysAction0(SharedPreferences sharedPreferences, String str) {
        return str.substring(0, 1) + sharedPreferences.getString(str, "");
    }

    static BitSet members(SharedPreferences sharedPreferences, String str) {
        return BitSet.valueOf(Base64.decode(sharedPreferences.getString("items:" + str, ""), 2));
    }

    static void change(Core core, String str, BitSet bitSet, boolean z) {
        synchronized (Core.class) {
            if (!str.isEmpty() && core.p.contains(str)) {
                BitSet bitSetMembers = Policy.membership(core.all(),members(core.p,str),bitSet,z);
                SharedPreferences.Editor editorPutString = core.p.edit().putString("items:" + str, Core.encode(bitSetMembers));
                if (bitSetMembers.isEmpty() && str.equals(core.p.getString("scope", ""))) {
                    editorPutString.remove("scope");
                }
                editorPutString.apply();
                core.invalidate();
            }
        }
    }

    String label(String str) {
        return "画册 · " + this.p.getString(str, "");
    }

    void exit() {
        this.editing = false;
        this.adding = false;
        this.selected.clear();
    }

    void finish(String str) {
        exit();
        this.a.notice = str;
        this.a.refresh();
    }

    void toggle(int i) {
        this.selected.flip(i);
        if (this.selected.isEmpty() && !this.adding) {
            exit();
        }
        this.a.refresh();
    }

    void open(String str) {
        this.group = str;
        this.query = "";
        exit();
        this.a.pageNo = 0;
        this.a.filterStars = false;
        this.a.go(0);
    }

    BitSet filter() {
        return filter(this.a.filterStars);
    }

    BitSet filter(boolean favoritesOnly) {
        BitSet album = !group.isEmpty() && p.contains(group) ? members(p,group) : null;
        BitSet bitSetStars = Policy.visible(c.all(),favoritesOnly ? c.stars() : null,album,adding);
        if (!this.query.isEmpty()) {
            int i = 0;
            while (true) {
                int iNextSetBit = bitSetStars.nextSetBit(i);
                if (iNextSetBit < 0) {
                    break;
                }
                if (!(this.c.name(iNextSetBit) + " " + this.p.getString("source" + iNextSetBit, iNextSetBit < 3 ? "内置" : "本地")).toLowerCase(Locale.ROOT).contains(this.query.toLowerCase(Locale.ROOT))) {
                    bitSetStars.clear(iNextSetBit);
                }
                i = iNextSetBit + 1;
            }
        }
        return bitSetStars;
    }

    ArrayList<Integer> sorted(BitSet bitSet) {
        ArrayList<Integer> arrayList = new ArrayList<>();
        int iNextSetBit = bitSet.nextSetBit(0);
        while (iNextSetBit >= 0) {
            arrayList.add(Integer.valueOf(iNextSetBit));
            iNextSetBit = bitSet.nextSetBit(iNextSetBit + 1);
        }
        if (this.p.getInt("sort", 0) == 1) {
            arrayList.sort(Comparator.comparing((entryValue) -> this.itemName((Integer) entryValue), String.CASE_INSENSITIVE_ORDER));
        }
        if (this.p.getInt("sort", 0) == 2) {
            arrayList.sort(Comparator.comparingLong((entryValue) -> this.modifiedAt((Integer) entryValue)).reversed());
        }
        return arrayList;
    }

    String itemName(Integer num) {
        return this.c.name(num.intValue());
    }

    long modifiedAt(Integer num) {
        return this.c.file(num.intValue()).lastModified();
    }

    void input(int i) {
        EditText editText = new EditText(this.a);
        editText.setSingleLine();
        editText.setTextColor(this.a.skin.textPrimary);
        editText.setHintTextColor(this.a.skin.textSecondary);
        editText.setHint(i < 0 ? "输入图片名或来源" : "图片名称");
        editText.setText(i < 0 ? this.query : this.c.name(i));
        editText.selectAll();
        Sheet sheetCreate = new Sheet.Builder(this.a).setTitle(i < 0 ? "搜索当前范围" : "修改图片名称").setView(editText).setNegativeButton("取消", null).setPositiveButton(i < 0 ? "搜索" : "保存", null).create();
        sheetCreate.show();
        sheetCreate.primary().setOnClickListener((clickedView) -> this.submitInput(editText, i, sheetCreate, clickedView));
    }

    void submitInput(EditText editText, int i, Sheet sheet, View view) {
        String strTrim = editText.getText().toString().trim();
        if (i >= 0 && (strTrim.isEmpty() || strTrim.length() > 160)) {
            editText.setError("输入 1 到 160 个字符");
            return;
        }
        if (i < 0) {
            this.query = strTrim;
            this.a.pageNo = 0;
        } else {
            this.p.edit().putString("name" + i, strTrim).apply();
        }
        sheet.dismiss();
        this.a.refresh();
    }

    void tools(LinearLayout linearLayout) {
        LinearLayout linearLayoutRow = this.a.row(linearLayout);
        if (this.editing) {
            this.a.button(linearLayoutRow, "退出多选", false, this::leaveSelection);
            this.a.button(linearLayoutRow, "全选当前结果", false, this::selectVisible);
            this.a.button(linearLayoutRow, "反选", false, this::invertVisible);
            if (this.adding) {
                this.a.button(linearLayout, "加入「" + this.p.getString(this.group, "") + "」 · " + this.selected.cardinality(), true, this::addToCurrentAlbum);
                return;
            }
            LinearLayout linearLayoutRow2 = this.a.row(linearLayout);
            this.a.button(linearLayoutRow2, "整理画册 · " + this.selected.cardinality(), true, this::organizeSelection);
            this.a.button(linearLayoutRow2, "批量操作", false, this::batchSelection);
            if (!this.group.isEmpty()) {
                this.a.button(linearLayoutRow2, "移出画册", false, this::detachSelection);
                return;
            }
            return;
        }
        this.a.button(linearLayoutRow, this.group.isEmpty() ? "我的画册" : label(this.group), !this.group.isEmpty(), this::showAlbums);
        this.a.button(linearLayoutRow, "多选整理", false, this::startSelection);
        this.a.button(linearLayoutRow, "定时收集", false, this::showSchedules);
        if (!this.group.isEmpty()) {
            LinearLayout linearLayoutRow3 = this.a.row(linearLayout);
            this.a.button(linearLayoutRow3, "返回全库", false, this::returnToLibrary);
            this.a.button(linearLayoutRow3, "从图库添加", true, this::chooseAlbumItems);
            this.a.button(linearLayoutRow3, "轮播此画册", false, this::playCurrentAlbum);
        }
        LinearLayout linearLayoutRow4 = this.a.row(linearLayout);
        this.a.button(linearLayoutRow4, this.query.isEmpty() ? "搜索图片" : this.query, true ^ this.query.isEmpty(), this::showSearch);
        if (!this.query.isEmpty()) {
            this.a.button(linearLayoutRow4, "清除搜索", false, this::clearSearch);
        }
        int i = this.p.getInt("sort", 0);
        this.a.button(linearLayoutRow4, new String[]{"默认排序", "按名称", "最近添加"}[i] + " ↕", false, () -> this.cycleSort(i));
        this.a.button(linearLayoutRow4, "＋ 新建画册", false, this::createAlbum);
    }

    void leaveSelection() {
        finish("");
    }

    void selectVisible() {
        this.selected.or(filter());
        this.a.refresh();
    }

    void invertVisible() {
        this.selected.xor(filter());
        this.a.refresh();
    }

    void addToCurrentAlbum() {
        if (ready()) {
            change(this.c, this.group, this.selected, true);
            finish("已加入 " + label(this.group));
        }
    }

    void organizeSelection() {
        if (ready()) {
            manage(true);
        }
    }

    void batchSelection() {
        if (ready()) {
            batch();
        }
    }

    void detachSelection() {
        if (ready()) {
            detachSelected(this.selected);
        }
    }

    void showAlbums() {
        manage(false);
    }

    void startSelection() {
        exit();
        this.editing = true;
        this.a.refresh();
    }

    void showSchedules() {
        Collector.tasks(this.a);
    }

    void returnToLibrary() {
        open("");
    }

    void chooseAlbumItems() {
        exit();
        this.editing = true;
        this.adding = true;
        this.query = "";
        this.a.filterStars = false;
        this.a.pageNo = 0;
        this.a.refresh();
    }

    void playCurrentAlbum() {
        play(this.group);
    }

    void showSearch() {
        input(-1);
    }

    void clearSearch() {
        this.query = "";
        this.a.pageNo = 0;
        this.a.refresh();
    }

    void cycleSort(int i) {
        this.p.edit().putInt("sort", (i + 1) % 3).apply();
        this.a.pageNo = 0;
        this.a.refresh();
    }

    void createAlbum() {
        name("", false);
    }

    boolean ready() {
        if (this.selected.isEmpty()) {
            this.a.message("请先选择图片。");
        }
        return !this.selected.isEmpty();
    }

    void detachSelected(BitSet bitSet) {
        BitSet bitSet2 = (BitSet) bitSet.clone();
        new Sheet.Builder(this.a).setTitle("移出当前画册？").setMessage("将移出 " + bitSet2.cardinality() + " 张，保留图库和其他画册里的图片。").setNegativeButton("取消", null).setPositiveButton("移出", (clickedDialog, arg1) -> this.detachConfirmed(bitSet2, clickedDialog, arg1)).show();
    }

    void detachConfirmed(BitSet bitSet, DialogInterface dialogInterface, int i) {
        change(this.c, this.group, bitSet, false);
        finish("已移出画册");
    }

    void remove(BitSet bitSet) {
        BitSet bitSet2 = (BitSet) bitSet.clone();
        bitSet2.clear(0, 3);
        if (bitSet2.isEmpty()) {
            this.a.message("内置场景无法删除。");
        } else {
            new Sheet.Builder(this.a).setTitle("从图库删除 " + bitSet2.cardinality() + " 张？").setMessage("删除应用内副本，同时从所有画册、收藏和播放列表移除。设备原图和内置场景会保留。").setNegativeButton("取消", null).setPositiveButton("删除", (clickedDialog, arg1) -> this.confirmRemoval(bitSet2, clickedDialog, arg1)).show();
        }
    }

    void confirmRemoval(BitSet bitSet, DialogInterface dialogInterface, int i) {
        if (this.a.busy || this.a.discover.working) {
            this.a.message("请等待图片添加完成。");
            return;
        }
        this.a.busy = true;
        exit();
        this.a.refresh();
        Core.NET.execute(() -> this.removeInBackground(bitSet));
    }

    void finishRemoval(int i, BitSet bitSet) {
        this.a.busy = false;
        if (this.a.closed) {
            return;
        }
        finish("已删除 " + i + " 张，失败 " + (bitSet.cardinality() - i) + " 张");
    }

    void removeInBackground(BitSet bitSet) {
        final int removedCount = this.c.remove(bitSet);
        this.a.runOnUiThread(() -> this.finishRemoval(removedCount, bitSet));
    }

    void enqueue(BitSet bitSet) {
        ArrayList<Integer> arrayListCustom = this.c.custom();
        Iterator<Integer> it = sorted(bitSet).iterator();
        while (it.hasNext()) {
            int iIntValue = it.next().intValue();
            if (!arrayListCustom.contains(Integer.valueOf(iIntValue))) {
                arrayListCustom.add(Integer.valueOf(iIntValue));
            }
        }
        this.p.edit().putString("list", TextUtils.join(",", arrayListCustom)).apply();
        finish("播放列表共 " + arrayListCustom.size() + " 张");
    }

    void batch() {
        LinearLayout linearLayoutCard = Ui.card(this.a);
        Sheet sheetCreate = new Sheet.Builder(this.a).setTitle("已选 " + this.selected.cardinality() + " 张").setView(linearLayoutCard).setPositiveButton("返回", null).create();
        boolean[] zArr = {true, false};
        for (int i = 0; i < 2; i++) {
            boolean z = zArr[i];
            this.a.button(linearLayoutCard, z ? "全部收藏" : "取消收藏", false, () -> this.batchAction25(z, sheetCreate));
        }
        this.a.button(linearLayoutCard, "追加到播放列表", false, () -> this.batchAction26(sheetCreate));
        this.a.button(linearLayoutCard, "从图库删除", false, () -> this.batchAction27(sheetCreate));
        sheetCreate.show();
    }

    void batchAction25(boolean z, Sheet sheet) {
        BitSet bitSetStars = this.c.stars();
        if (z) {
            bitSetStars.or(this.selected);
        } else {
            bitSetStars.andNot(this.selected);
        }
        Core core = this.c;
        int iCurrent = this.c.current(this.a.isLandscape());
        SharedPreferences.Editor editorPutString = this.p.edit().putString("starsV2", Core.encode(bitSetStars));
        boolean z2 = false;
        if (this.p.getBoolean("only", false) && !bitSetStars.isEmpty()) {
            z2 = true;
        }
        core.set(iCurrent, editorPutString.putBoolean("only", z2));
        sheet.dismiss();
        finish("收藏已更新");
    }

    void batchAction26(Sheet sheet) {
        sheet.dismiss();
        enqueue(this.selected);
    }

    void batchAction27(Sheet sheet) {
        sheet.dismiss();
        remove(this.selected);
    }

    void details(int i) {
        BitSet bitSet = new BitSet();
        bitSet.set(i);
        LinearLayout linearLayoutCard = Ui.card(this.a);
        ImageView imageView = new ImageView(this.a);
        this.a.add(linearLayoutCard, imageView, 210);
        this.a.bind(imageView, i, false);
        imageView.setScaleType(ImageView.ScaleType.FIT_CENTER);
        String string = this.p.getString("source" + i, i < 3 ? "内置场景" : "图库图片");
        if (i >= 3) {
            BitmapFactory.Options options = new BitmapFactory.Options();
            options.inJustDecodeBounds = true;
            BitmapFactory.decodeFile(this.c.file(i).getPath(), options);
            string = string + " · " + options.outWidth + " × " + options.outHeight + " · " + (this.c.file(i).length() / 1024) + " KiB";
            int orient = this.c.orientation(i);
            String orientName = orient == Core.ORIENT_PORTRAIT ? "竖屏" : (orient == Core.ORIENT_LANDSCAPE ? "横屏" : "通用");
            String manual = this.p.getString("orient:" + i, "");
            string = string + " · 适配" + orientName + (manual.isEmpty() ? "（自动）" : "（手动）");
        }
        ArrayList arrayList = new ArrayList();
        for (String str : keys(this.p)) {
            if (members(this.p, str).get(i)) {
                arrayList.add(this.p.getString(str, ""));
            }
        }
        this.a.add(linearLayoutCard, this.a.text(this.c.name(i) + "\n" + string + "\n" + (arrayList.isEmpty() ? "尚未加入画册" : TextUtils.join(" · ", arrayList)), 14, this.a.skin.textSecondary), -2);
        Sheet sheetCreate = new Sheet.Builder(this.a).setTitle("图片详情").setView(linearLayoutCard).setPositiveButton("完成", null).create();
        if (i >= 3) {
            this.a.section(linearLayoutCard, "适配方向");
            LinearLayout orientRow = this.a.row(linearLayoutCard);
            String[] labels = {"自动", "竖屏", "横屏", "通用"};
            String[] values = {"", "p", "l", "b"};
            final String manual = this.p.getString("orient:" + i, "");
            for (int k = 0; k < labels.length; k++) {
                final String value = values[k];
                this.a.button(orientRow, labels[k], (manual == null ? "" : manual).equals(value), new Runnable() {
                    @Override
                    public void run() {
                        SharedPreferences.Editor editor = p.edit();
                        if (value.isEmpty()) {
                            editor.remove("orient:" + i);
                        } else {
                            editor.putString("orient:" + i, value);
                        }
                        editor.apply();
                        c.invalidate();
                        sheetCreate.dismiss();
                        a.refresh();
                        details(i);
                    }
                });
            }
            this.a.add(linearLayoutCard, this.a.text("自动按宽高比分类；手动覆盖只影响按方向筛选的轮播，不改图片本身。", 12, this.a.skin.textSecondary), -2);
        }
        LinearLayout linearLayoutRow = this.a.row(linearLayoutCard);
        if (i >= 3) {
            this.a.button(linearLayoutCard, "调整大小与显示", true, () -> this.editFraming(sheetCreate, i));
        }
        this.a.button(linearLayoutRow, "改名", false, () -> this.editName(sheetCreate, i));
        this.a.button(linearLayoutRow, "整理画册", false, () -> this.organizeItem(sheetCreate, i));
        this.a.button(linearLayoutCard, "追加到播放列表", false, () -> this.enqueueItem(sheetCreate, bitSet));
        if (!this.group.isEmpty()) {
            this.a.button(linearLayoutCard, "移出当前画册", false, () -> this.detachItem(sheetCreate, bitSet));
        }
        if (i >= 3) {
            this.a.button(linearLayoutCard, "从图库删除", false, () -> this.removeItem(sheetCreate, bitSet));
        }
        sheetCreate.show();
    }

    void editFraming(Sheet sheet, int i) {
        sheet.dismiss();
        DisplayFit.edit(this.a, i);
    }

    void editName(Sheet sheet, int i) {
        sheet.dismiss();
        input(i);
    }

    void organizeItem(Sheet sheet, int i) {
        sheet.dismiss();
        this.selected.clear();
        this.selected.set(i);
        manage(true);
    }

    void enqueueItem(Sheet sheet, BitSet bitSet) {
        sheet.dismiss();
        enqueue(bitSet);
    }

    void detachItem(Sheet sheet, BitSet bitSet) {
        sheet.dismiss();
        detachSelected(bitSet);
    }

    void removeItem(Sheet sheet, BitSet bitSet) {
        sheet.dismiss();
        remove(bitSet);
    }

    void play(String str) {
        BitSet bitSetMembers = members(this.p, str);
        if (bitSetMembers.isEmpty()) {
            this.a.message("请先在图库多选壁纸加入此组。");
        } else {
            this.c.set(bitSetMembers.nextSetBit(0), this.p.edit().putString("scope", str).putBoolean("only", false).putBoolean("custom", false));
            this.a.go(1);
        }
    }

    void name(String str, boolean z) {
        EditText editText = new EditText(this.a);
        editText.setSingleLine();
        editText.setHint("最多 24 个字符");
        editText.setHintTextColor(this.a.skin.textSecondary);
        editText.setTextColor(this.a.skin.textPrimary);
        editText.setText(this.p.getString(str, ""));
        editText.setPadding(this.a.dp(20), this.a.dp(12), this.a.dp(20), this.a.dp(12));
        new Sheet.Builder(this.a).setTitle((str.isEmpty() ? "新建" : "重命名") + "画册").setView(editText).setNegativeButton("取消", null).setPositiveButton(z ? "保存并加入" : "保存", (clickedDialog, arg1) -> this.saveAlbumName(editText, "a:", str, z, clickedDialog, arg1)).show();
    }

    void saveAlbumName(EditText editText, String str, String str2, boolean z, DialogInterface dialogInterface, int i) {
        String strTrim = editText.getText().toString().trim();
        if (strTrim.isEmpty() || strTrim.length() > 24) {
            this.a.message("名称需要 1 到 24 个字符。");
            return;
        }
        List<String> listKeys = keys(this.p);
        for (String str3 : listKeys) {
            if (str3.startsWith(str) && !str3.equals(str2) && strTrim.equalsIgnoreCase(this.p.getString(str3, ""))) {
                this.a.message("名称已存在。");
                return;
            }
        }
        String str4 = str2.isEmpty() ? str + UUID.randomUUID() : str2;
        if (str2.isEmpty()) {
            listKeys.add(str4);
        }
        this.p.edit().putString(str4, strTrim).putStringSet("groups", new HashSet(listKeys)).apply();
        if (z) {
            change(this.c, str4, this.selected, true);
        }
        if (!str2.isEmpty() || z) {
            finish("已保存 " + label(str4));
        } else {
            open(str4);
        }
    }

    void delete(String str) {
        new Sheet.Builder(this.a).setTitle("删除" + label(str) + "？").setMessage("图库文件会保留。使用此画册的定时收集将停止，正在轮播此画册时将切回全库。").setNegativeButton("取消", null).setPositiveButton("删除", (clickedDialog, arg1) -> this.deleteAlbumConfirmed(str, clickedDialog, arg1)).show();
    }

    void deleteAlbumConfirmed(String str, DialogInterface dialogInterface, int i) {
        synchronized (Core.class) {
            Collector.stopFor(this.a, str);
            List<String> listKeys = keys(this.p);
            listKeys.remove(str);
            SharedPreferences.Editor editorPutStringSet = this.p.edit().remove(str).remove("tree:" + str).remove("items:" + str).putStringSet("groups", new HashSet(listKeys));
            if (str.equals(this.p.getString("scope", ""))) {
                editorPutStringSet.remove("scope");
            }
            editorPutStringSet.apply();
        }
        if (this.group.equals(str)) {
            this.group = "";
            this.query = "";
            this.a.pageNo = 0;
        }
        finish("画册已删除，图库图片已保留");
    }

    void manage(boolean z) {
        LinearLayout linearLayoutCard = Ui.card(this.a);
        Sheet sheetCreate = new Sheet.Builder(this.a).tag("01  /  LIBRARY").setTitle(z ? "整理 " + this.selected.cardinality() + " 张壁纸" : "我的画册").setView(linearLayoutCard).setPositiveButton("完成", null).create();
        this.a.button(this.a.row(linearLayoutCard), "＋ 新建画册", false, () -> this.manageAction36(sheetCreate, z));
        if (!z) {
            this.a.button(linearLayoutCard, "全部壁纸", this.group.isEmpty(), () -> this.manageAction37(sheetCreate));
        }
        for (String str : keys(this.p)) {
            LinearLayout linearLayoutRow = this.a.row(linearLayoutCard);
            BitSet bitSetMembers = members(this.p, str);
            String str2 = label(str) + "  " + bitSetMembers.cardinality();
            if (z) {
                BitSet bitSet = (BitSet) bitSetMembers.clone();
                bitSet.and(this.selected);
                this.a.add(linearLayoutRow, this.a.text(str2 + " · 已含 " + bitSet.cardinality(), 13, this.a.skin.textPrimary), 48);
                boolean[] zArr = {true, false};
                for (int i = 0; i < 2; i++) {
                    boolean z2 = zArr[i];
                    this.a.button(linearLayoutRow, z2 ? "加入" : "移出", z2, () -> this.updateMembership(str, z2, sheetCreate));
                }
            } else {
                this.a.button(linearLayoutRow, str2, this.group.equals(str), () -> this.openAlbum(sheetCreate, str));
                this.a.button(linearLayoutRow, "改名", false, () -> this.renameAlbum(sheetCreate, str));
                this.a.button(linearLayoutRow, "删除", false, () -> this.confirmDeleteAlbum(sheetCreate, str));
            }
        }
        this.a.add(linearLayoutCard, this.a.text("图片可属于多个画册。长按图库图片可快速整理。", 13, this.a.skin.textSecondary), -2);
        sheetCreate.show();
    }

    void manageAction36(Sheet sheet, boolean z) {
        sheet.dismiss();
        name("", z);
    }

    void manageAction37(Sheet sheet) {
        sheet.dismiss();
        open("");
    }

    void updateMembership(String str, boolean z, Sheet sheet) {
        change(this.c, str, this.selected, z);
        sheet.dismiss();
        finish("已更新 " + label(str));
    }

    void openAlbum(Sheet sheet, String str) {
        sheet.dismiss();
        open(str);
    }

    void renameAlbum(Sheet sheet, String str) {
        sheet.dismiss();
        name(str, false);
    }

    void confirmDeleteAlbum(Sheet sheet, String str) {
        sheet.dismiss();
        delete(str);
    }
}
