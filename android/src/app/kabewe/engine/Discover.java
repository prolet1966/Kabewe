package app.kabewe.engine;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.text.TextUtils;
import android.view.View;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.URLEncoder;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONObject;

final class Discover {
    static final String[] PERIOD;
    static final ExecutorService thumbs;
    final Home a;
    final Core core;
    int page;
    int period;
    boolean phone;
    String query;
    int source;
    volatile int token;
    boolean working;
    static final String[] BASE = {"AniHonET", "Konachan", "Wallhaven 动漫", "Pixiv", "哲风壁纸"};
    static final String[] SOURCES = (String[]) Arrays.copyOf(BASE, BASE.length + Catalog.names.length);
    final ArrayList<Item> results = new ArrayList<>();
    final LinkedHashSet<Item> selected = new LinkedHashSet<>();
    String note = "先浏览缩略图，再选择想要收藏的作品。";
    final HashMap<Item, ImageView> views = new HashMap<>();

    static {
        System.arraycopy(Catalog.names, 0, SOURCES, BASE.length, Catalog.names.length);
        PERIOD = new String[]{"daily", "weekly", "monthly", "annual"};
        thumbs = Executors.newFixedThreadPool(3);
    }

    static final class Item {
        String alternate;
        boolean failed;
        Bitmap preview;
        final String thumb;
        final String title;
        final String url;

        Item(String str, String str2, String str3) {
            this.title = str;
            this.thumb = str2;
            this.url = str3;
        }
    }

    Discover(Home home) {
        this.query = "";
        this.a = home;
        this.core = home.core;
        this.source = Policy.source(core.p.getInt("provider", 0), SOURCES.length);
        this.period = Policy.periodIndex(source,core.p.getInt("period", 0));
        this.phone = this.core.p.getBoolean("portrait", false);
        this.query = this.core.p.getString("query", "");
    }

    static byte[] read(String str) throws IOException {
        InputStream inputStream = Core.get(str);
        try {
            ByteArrayOutputStream byteArrayOutputStream = new ByteArrayOutputStream();
            try {
                Core.transfer(inputStream, byteArrayOutputStream, 2097152);
                byte[] byteArray = byteArrayOutputStream.toByteArray();
                byteArrayOutputStream.close();
                if (inputStream != null) {
                    inputStream.close();
                }
                return byteArray;
            } catch (Throwable th) {
                try {
                    byteArrayOutputStream.close();
                } catch (Throwable th2) {
                    th.addSuppressed(th2);
                }
                throw th;
            }
        } catch (Throwable th3) {
            if (inputStream != null) {
                try {
                    inputStream.close();
                } catch (Throwable th4) {
                    th3.addSuppressed(th4);
                }
            }
            throw th3;
        }
    }

    public static boolean excluded(String str) {
        return str.matches("(?s).*(【(神代類|天馬司|東雲彰人|青柳冬弥|鏡音レン|KAITO|輝矢宗氏)】|\\b(male_focus|1boy solo|solo 1boy)\\b).*");
    }

    static ArrayList<Item> search(int i, int i2, boolean z, String str, int i3) throws Exception {
        if (Policy.source(i,SOURCES.length)!=i) throw new IOException("Unknown provider");
        ArrayList<Item> arrayListRawSearch = rawSearch(i, Policy.periodIndex(i,i2), z, str, i3);
        if (Transport.prefs != null && Transport.prefs.getBoolean("skipMale", true)) {
            arrayListRawSearch.removeIf((entryValue) -> Discover.excluded(((Discover.Item) entryValue).title));
        }
        return arrayListRawSearch;
    }

    static ArrayList<Item> rawSearch(int i, int i2, boolean z, String str, int i3) throws Exception {
        JSONArray jSONArrayOptJSONArray;
        int iLastIndexOf;
        ArrayList<Item> arrayList = new ArrayList<>();
        if (i >= 5) {
            return Catalog.browse(i, str, i3);
        }
        if (i != 0) {
            if (i != 1) {
                if (i != 3) {
                    if (i == 4) {
                        String str2 = new String(read("https://haowallpaper.com/" + (i3 == 0 ? "" : "?page=" + (i3 + 1))), "UTF-8");
                        Matcher matcher = Pattern.compile("<script type=\"application/ld[+]json\">(.*?)</script>", 32).matcher(str2);
                        while (matcher.find()) {
                            JSONObject jSONObjectOptJSONObject = new JSONObject(matcher.group(1)).optJSONObject("mainEntity");
                            if (jSONObjectOptJSONObject != null && (jSONArrayOptJSONArray = jSONObjectOptJSONObject.optJSONArray("itemListElement")) != null) {
                                for (int i4 = 0; i4 < jSONArrayOptJSONArray.length() && arrayList.size() < 12; i4++) {
                                    JSONObject jSONObject = jSONArrayOptJSONArray.getJSONObject(i4);
                                    String strOptString = jSONObject.optString("image");
                                    String strReplace = jSONObject.optString("name").replace("「哲风壁纸」", "");
                                    if (strOptString.startsWith("https://img.haowallpaper.com/cache_file/") && strReplace.toLowerCase(Locale.ROOT).contains(str.toLowerCase(Locale.ROOT)) && (iLastIndexOf = strOptString.lastIndexOf(46)) > strOptString.lastIndexOf(47)) {
                                        String strSubstring = strOptString.substring(0, iLastIndexOf);
                                        String str3 = strSubstring + "_s240q80.webp";
                                        String str4 = strSubstring + "_s320q80.webp";
                                        boolean zContains = str2.contains(str4);
                                        boolean zContains2 = str2.contains(str3);
                                        if (zContains || zContains2) {
                                            if (!zContains) {
                                                str4 = str3;
                                            }
                                            Item item = new Item(strReplace, str4, strOptString);
                                            if (zContains && zContains2) {
                                                item.alternate = str3;
                                            }
                                            arrayList.add(item);
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        JSONArray jSONArray = Core.json("https://wallhaven.cc/api/v1/search?categories=010&purity=100&sorting=toplist&page=" + (i3 + 1) + (str.isEmpty() ? "" : "&q=" + URLEncoder.encode(str, "UTF-8"))).getJSONArray("data");
                        for (int i5 = 0; i5 < jSONArray.length() && arrayList.size() < 12; i5++) {
                            JSONObject jSONObject2 = jSONArray.getJSONObject(i5);
                            String string = jSONObject2.getJSONObject("thumbs").getString("small");
                            String string2 = jSONObject2.getString("path");
                            if ("sfw".equals(jSONObject2.getString("purity")) && string.startsWith("https://th.wallhaven.cc/") && string2.startsWith("https://w.wallhaven.cc/full/")) {
                                arrayList.add(new Item(jSONObject2.getString("resolution") + " · " + jSONObject2.getString("id"), string, string2));
                            }
                        }
                    }
                } else {
                    JSONArray jSONArray2 = Core.json("https://www.pixiv.net/ranking.php?mode=" + new String[]{"daily", "weekly", "monthly"}[Math.min(2, i2)] + "&content=illust&format=json" + (i3 != 0 ? "&p=" + (i3 + 1) : "")).getJSONArray("contents");
                    for (int i6 = 0; i6 < jSONArray2.length() && arrayList.size() < 12; i6++) {
                        JSONObject jSONObject3 = jSONArray2.getJSONObject(i6);
                        JSONObject jSONObjectOptJSONObject2 = jSONObject3.optJSONObject("illust_content_type");
                        if (!jSONObject3.optBoolean("is_masked") && jSONObjectOptJSONObject2 != null && jSONObjectOptJSONObject2.optInt("sexual", 1) == 0 && !jSONObjectOptJSONObject2.optBoolean("grotesque") && !jSONObjectOptJSONObject2.optBoolean("violent") && !jSONObjectOptJSONObject2.optBoolean("lo")) {
                            String strOptString2 = jSONObject3.optString("url");
                            String str5 = jSONObject3.optString("title") + " · " + jSONObject3.optString("user_name");
                            if (strOptString2.startsWith("https://i.pximg.net/") && (str5 + jSONObject3.optString("tags")).toLowerCase(Locale.ROOT).contains(str.toLowerCase(Locale.ROOT))) {
                                arrayList.add(new Item(str5, strOptString2, strOptString2.replaceFirst("/c/[0-9]+x[0-9]+/", "/")));
                            }
                        }
                    }
                }
            } else {
                JSONArray jSONArray3 = new JSONArray(new String(read("https://konachan.net/post.json?limit=12&page=" + (i3 + 1) + "&tags=" + URLEncoder.encode("rating:safe" + (str.trim().isEmpty() ? "" : " " + str.trim().replace(' ', '_')), "UTF-8")), "UTF-8"));
                for (int i7 = 0; i7 < jSONArray3.length(); i7++) {
                    JSONObject jSONObject4 = jSONArray3.getJSONObject(i7);
                    String strOptString3 = jSONObject4.optString("preview_url");
                    String strOptString4 = jSONObject4.optString("jpeg_url");
                    if ("s".equals(jSONObject4.optString("rating")) && strOptString3.startsWith("https://konachan.net/data/preview/") && strOptString4.startsWith("https://konachan.net/image/")) {
                        arrayList.add(new Item("Konachan #" + jSONObject4.getInt("id") + " · " + jSONObject4.optString("tags"), strOptString3, strOptString4));
                    }
                }
            }
        } else {
            Matcher matcher2 = Pattern.compile("data-src=\"(https://i[0-9]\\.wp\\.com/(anihonetwallpaper\\.com/image/[a-zA-Z0-9_./%+-]+)-[0-9]+x[0-9]+(\\.jpg))\"[^\\n]{0,600}?title=\"([^\"]+)\"").matcher(new String(read("https://anihonetwallpaper.com/ranking-" + PERIOD[i2] + (z ? "-sp" : "-imgpc")), "UTF-8"));
            int i8 = 0;
            while (matcher2.find() && arrayList.size() < 12) {
                if (str.isEmpty() || matcher2.group(4).toLowerCase(Locale.ROOT).contains(str.toLowerCase(Locale.ROOT))) {
                    int i9 = i8 + 1;
                    if (i8 >= i3 * 12) {
                        arrayList.add(new Item(matcher2.group(4), matcher2.group(1).replaceFirst("https://i[0-9][.]wp[.]com/", "https://"), "https://" + matcher2.group(2) + matcher2.group(3)));
                    }
                    i8 = i9;
                }
            }
        }
        return arrayList;
    }

    void update() {
        if (this.a.closed || this.a.tab != 3) {
            return;
        }
        this.a.refresh();
    }

    private void resetResults() {
        token++;
        selected.clear();
        results.clear();
        views.clear();
        page=0;
    }

    void clear() {
        resetResults();
        this.note = "选择条件后点「浏览」加载作品。";
        update();
    }

    void request(int i, String str) {
        if (this.working || this.a.busy) {
            return;
        }
        if (str.length() > 60 || str.contains(":")) {
            this.a.message("请输入不超过 60 字的作品名或单个关键词。");
            return;
        }
        if (i==0 && !str.equals(query)) resetResults();
        this.working = true;
        this.query = str;
        this.core.p.edit().putString("query", str).putInt("provider", this.source).putInt("period", this.period).putBoolean("portrait", this.phone).apply();
        this.note = "正在读取 " + SOURCES[this.source] + "…";
        update();
        final int requestedPage = i;
        Core.NET.execute(() -> this.searchInBackground(str, requestedPage));
    }

    void searchInBackground(String str, int i) {
        try {
            final ArrayList searchResults = search(this.source, this.period, this.phone, str, i);
            final int completedPage = i;
            this.a.runOnUiThread(() -> this.showResults(searchResults, completedPage));
        } catch (Exception e) {
            this.a.runOnUiThread(() -> this.showRequestError(e));
        }
    }

    void showResults(ArrayList arrayList, int i) {
        this.working = false;
        if (this.a.closed) {
            return;
        }
        if (Policy.replaceResults(i,arrayList.size())) {
            resetResults();
            page=i;
            results.addAll(arrayList);
        }
        this.note = arrayList.isEmpty() ? (i==0 ? "本页没有符合条件的作品，试试其他关键词或榜单。" : "没有更多结果，已保留当前页。") : "第 " + (i + 1) + " 页  ·  " + arrayList.size() + " 项，点按图片多选";
        update();
        Iterator it = arrayList.iterator();
        while (it.hasNext()) {
            preload((Item) it.next());
        }
    }

    void showRequestError(Exception exc) {
        this.working = false;
        this.note = SOURCES[this.source] + " · " + Transport.error(exc);
        update();
    }

    void preload(Item item) {
        final int requestToken = this.token;
        thumbs.execute(() -> this.loadPreview(requestToken, item));
    }

    void loadPreview(int i, Item item) {
        Bitmap bitmapDecode;
        try {
            if (i != this.token) {
                return;
            }
            try {
                bitmapDecode = decode(item.thumb);
            } catch (IOException e) {
                if (item.alternate == null) {
                    throw e;
                }
                bitmapDecode = decode(item.alternate);
            }
            final Bitmap decodedPreview = bitmapDecode;
            this.a.runOnUiThread(() -> this.showPreview(item, decodedPreview));
        } catch (Exception e2) {
            this.a.runOnUiThread(() -> this.previewFailed(item));
        }
    }

    void showPreview(Item item, Bitmap bitmap) {
        if (this.a.closed || !this.results.contains(item)) {
            return;
        }
        item.preview = bitmap;
        ImageView imageView = this.views.get(item);
        if (imageView != null) {
            imageView.setImageBitmap(bitmap);
        }
    }

    void previewFailed(Item item) {
        if (this.a.closed || !this.results.contains(item)) {
            return;
        }
        item.failed = true;
        ImageView imageView = this.views.get(item);
        if (imageView != null) {
            showError(imageView);
        }
    }

    static Bitmap decode(String str) throws IOException {
        byte[] bArr = read(str);
        BitmapFactory.Options options = new BitmapFactory.Options();
        options.inJustDecodeBounds = true;
        BitmapFactory.decodeByteArray(bArr, 0, bArr.length, options);
        options.inSampleSize = Core.sample(options.outWidth, options.outHeight, bArr.length, 1);
        if (options.inSampleSize <= 0) {
            throw new IOException();
        }
        options.inJustDecodeBounds = false;
        Bitmap bitmapDecodeByteArray = BitmapFactory.decodeByteArray(bArr, 0, bArr.length, options);
        if (bitmapDecodeByteArray == null) {
            throw new IOException();
        }
        return bitmapDecodeByteArray;
    }

    void showError(ImageView imageView) {
        imageView.setScaleType(ImageView.ScaleType.CENTER);
        imageView.setImageResource(android.R.drawable.ic_menu_report_image);
        imageView.setContentDescription("缩略图加载失败");
    }

    void collect(boolean z) {
        if (this.selected.isEmpty() || this.working || this.a.busy) {
            return;
        }
        this.working = true;
        ArrayList arrayList = new ArrayList(this.selected);
        this.note = "正在收集 " + arrayList.size() + " 张…";
        update();
        Core.NET.execute(() -> this.collectInBackground(arrayList, z));
    }

    void collectInBackground(ArrayList arrayList, boolean z) {
        LinkedHashMap linkedHashMap = new LinkedHashMap();
        int iCardinality = this.core.all().cardinality();
        Iterator it = arrayList.iterator();
        while (it.hasNext()) {
            Item item = (Item) it.next();
            try {
                InputStream inputStream = Core.get(item.url);
                try {
                    int iStore = this.core.store(inputStream, item.title);
                    linkedHashMap.put(item, Integer.valueOf(iStore));
                    this.core.p.edit().putString("source" + iStore, SOURCES[this.source]).apply();
                    if (inputStream != null) {
                        inputStream.close();
                    }
                } catch (Throwable th) {
                    if (inputStream != null) {
                        try {
                            inputStream.close();
                        } catch (Throwable th2) {
                            th.addSuppressed(th2);
                        }
                    }
                    throw th;
                }
            } catch (Exception e) {
            }
        }
        this.a.runOnUiThread(() -> this.finishCollection(z, linkedHashMap, iCardinality));
    }

    void finishCollection(boolean z, LinkedHashMap linkedHashMap, int i) {
        this.working = false;
        this.core.invalidate();
        if (z && !linkedHashMap.isEmpty()) {
            ArrayList<Integer> arrayListCustom = this.core.custom();
            Iterator it = linkedHashMap.values().iterator();
            while (it.hasNext()) {
                int iIntValue = ((Integer) it.next()).intValue();
                if (!arrayListCustom.contains(Integer.valueOf(iIntValue))) {
                    arrayListCustom.add(Integer.valueOf(iIntValue));
                }
            }
            this.core.p.edit().putString("list", TextUtils.join(",", arrayListCustom)).apply();
            this.core.invalidate();
        }
        this.selected.removeAll(linkedHashMap.keySet());
        int iCardinality = this.core.all().cardinality() - i;
        this.note = "新增 " + iCardinality + " 张，复用 " + (linkedHashMap.size() - iCardinality) + " 张，失败 " + this.selected.size() + " 张" + (z ? " · 成功项已追加到自定义列表" : "");
        if (this.a.closed) {
            return;
        }
        this.a.notice = this.note;
        if (this.a.tab == 0 || this.a.tab == 3 || this.a.tab == 1) {
            this.a.refresh();
        }
    }

    void render() {
        String str;
        this.views.clear();
        LinearLayout linearLayoutRow = this.a.row(this.a.page);
        boolean z = false;
        int i = 0;
        while (true) {
            boolean z2 = true;
            if (i >= SOURCES.length) {
                break;
            }
            if (i > 0) {
                if (i % (this.a.wide ? 5 : 3) == 0) {
                    linearLayoutRow = this.a.row(this.a.page);
                }
            }
            Home home = this.a;
            String str2 = SOURCES[i];
            if (i != this.source) {
                z2 = false;
            }
            final int sourceIndex = i;
            home.button(linearLayoutRow, str2, z2, () -> this.chooseSource(sourceIndex));
            i++;
        }
        if (this.source == 0 || this.source == 3) {
            LinearLayout linearLayoutRow2 = this.a.row(this.a.page);
            int i2 = 0;
            while (true) {
                if (i2 >= (this.source == 3 ? 3 : 4)) {
                    break;
                }
                final int periodIndex = i2;
                this.a.button(linearLayoutRow2, new String[]{"日榜", "周榜", "月榜", "年榜"}[i2], this.period == i2, () -> this.choosePeriod(periodIndex));
                i2++;
            }
            if (this.source == 0) {
                this.a.button(linearLayoutRow2, this.phone ? "手机榜 ↔" : "电脑榜 ↔", false, this::togglePhone);
            }
        }
        LinearLayout linearLayoutRow3 = this.a.row(this.a.page);
        EditText editText = new EditText(this.a);
        editText.setText(this.query);
        editText.setTextColor(this.a.skin.textPrimary);
        editText.setHintTextColor(this.a.skin.textSecondary);
        if (this.source < 5 || this.source > 8) {
            str = (this.source == 0 || this.source >= 3) ? "榜内作品或角色名（可留空）" : "关键词（可留空）";
        } else {
            str = "英文关键词（可留空）";
        }
        editText.setHint(str);
        editText.setSingleLine();
        editText.setTextSize(14.0f);
        editText.setBackground(Ui.surface(this.a, false));
        editText.setPadding(this.a.dp(14), 0, this.a.dp(8), 0);
        linearLayoutRow3.addView(editText, new LinearLayout.LayoutParams(0, this.a.dp(46), 2.0f));
        this.a.button(linearLayoutRow3, this.working ? "处理中…" : "浏览", true, () -> this.submitSearch(editText));
        this.a.button(linearLayoutRow3, "定时", false, () -> this.configureSchedule(editText));
        if (!this.results.isEmpty()) {
            this.a.button(linearLayoutRow3, "上一页", false, this::previousPage);
            this.a.button(linearLayoutRow3, "下一页", false, this::nextPage);
        }
        int i3 = -2;
        this.a.add(this.a.page, this.a.text(this.note, 13, this.a.skin.textSecondary), -2);
        if (!this.results.isEmpty()) {
            LinearLayout linearLayoutRow4 = this.a.row(this.a.page);
            TextView textViewButton = this.a.button(linearLayoutRow4, selectionLabel(), false, this::toggleAll);
            this.a.button(linearLayoutRow4, "加入图库", false, this::collectSelected);
            this.a.button(linearLayoutRow4, "图库 ＋ 播放列表", true, this::collectAndApply);
            int i4 = this.a.wide ? 4 : 2;
            LinearLayout linearLayoutRow5 = null;
            int i5 = 0;
            for (Item item : this.results) {
                int i6 = i5 + 1;
                if (i5 % i4 == 0) {
                    linearLayoutRow5 = this.a.row(this.a.page);
                }
                LinearLayout linearLayout = linearLayoutRow5;
                LinearLayout linearLayoutBox = this.a.box(z);
                linearLayoutBox.setBackground(Ui.surface(this.a, this.selected.contains(item)));
                this.a.add(linearLayout, linearLayoutBox, i3);
                ImageView imageView = new ImageView(this.a);
                this.views.put(item, imageView);
                this.a.roundImage(imageView);
                imageView.setScaleType(this.core.p.getBoolean("fitThumb", true) ? ImageView.ScaleType.FIT_CENTER : ImageView.ScaleType.CENTER_CROP);
                imageView.setImageBitmap(item.preview);
                if (item.failed) {
                    showError(imageView);
                }
                this.a.add(linearLayoutBox, imageView, this.a.wide ? 132 : 100);
                TextView textViewText = this.a.text(item.title, 12, this.a.skin.textPrimary);
                textViewText.setMaxLines(2);
                textViewText.setEllipsize(TextUtils.TruncateAt.END);
                this.a.add(linearLayoutBox, textViewText, 44);
                linearLayoutBox.setOnClickListener((clickedView) -> this.toggleItem(item, imageView, linearLayoutBox, textViewButton, clickedView));
                i5 = i6;
                linearLayoutRow5 = linearLayout;
                z = false;
                i3 = -2;
            }
            while (true) {
                int i7 = i5 + 1;
                if (i5 % i4 != 0) {
                    this.a.add(linearLayoutRow5, new View(this.a), 1);
                    i5 = i7;
                } else {
                    return;
                }
            }
        } else {
            LinearLayout linearLayoutCard = Ui.card(this.a);
            this.a.add(this.a.page, linearLayoutCard, -2);
            if (this.source >= 5) {
                this.a.section(linearLayoutCard, SOURCES[this.source]);
                this.a.add(linearLayoutCard, this.a.text(Catalog.tips[this.source - 5], 14, this.a.skin.textSecondary), -2);
            } else {
                this.a.section(linearLayoutCard, new String[]{"动画作品榜单", "全年龄插画", "动漫壁纸榜", "Pixiv 插画榜", "哲风桌面壁纸"}[this.source]);
                this.a.add(linearLayoutCard, this.a.text(new String[]{"按日、周、月、年浏览。点击电脑榜可切换手机榜，搜索使用榜单中的原文。", "可用英文关键词查找作品，例如 arknights、landscape 或 genshin_impact。", "按热门度浏览，支持作品名和角色名。仅请求 SFW 分类。", "浏览公开插画榜，按当前页标题、作者或关键词过滤。保存首张公开预览图。", "浏览公开桌面推荐，按当前页标题过滤。"}[this.source], 14, this.a.skin.textSecondary), -2);
            }
        }
    }

    void chooseSource(int i) {
        if (this.working || this.source == i) {
            return;
        }
        this.source = Policy.source(i,SOURCES.length);
        this.period = Policy.periodIndex(source,period);
        this.query = "";
        clear();
    }

    void choosePeriod(int i) {
        if (this.working) {
            return;
        }
        this.period = Policy.periodIndex(source,i);
        clear();
    }

    void togglePhone() {
        if (this.working) {
            return;
        }
        this.phone = !this.phone;
        clear();
    }

    void submitSearch(EditText editText) {
        request(0, editText.getText().toString().trim());
    }

    void configureSchedule(EditText editText) {
        Collector.setup(this.a, editText.getText().toString().trim());
    }

    void previousPage() {
        if (this.page > 0) {
            request(this.page - 1, this.query);
        }
    }

    void nextPage() {
        request(this.page + 1, this.query);
    }

    String selectionLabel() {
        return "已选 " + selected.size() + " · " +
                (Policy.allSelected(selected.size(),results.size()) ? "清空" : "全选");
    }

    void toggleAll() {
        if (this.working) {
            return;
        }
        if (Policy.allSelected(selected.size(),results.size())) {
            this.selected.clear();
        } else {
            this.selected.addAll(this.results);
        }
        update();
    }

    void collectSelected() {
        collect(false);
    }

    void collectAndApply() {
        collect(true);
    }

    void toggleItem(Item item, ImageView imageView, LinearLayout linearLayout, TextView textView, View view) {
        if (this.working) {
            return;
        }
        if (item.failed) {
            item.failed = false;
            imageView.setImageDrawable(null);
            preload(item);
        } else {
            if (!this.selected.remove(item)) {
                this.selected.add(item);
            }
            linearLayout.setBackground(Ui.surface(this.a, this.selected.contains(item)));
            textView.setText(selectionLabel());
        }
    }
}
