package app.kabewe.engine;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.os.SystemClock;
import android.text.TextUtils;
import android.util.Base64;
import android.util.LruCache;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.SocketException;
import java.net.URL;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.BitSet;
import java.util.Random;
import java.util.TimeZone;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;
import javax.net.ssl.HttpsURLConnection;
import org.json.JSONArray;
import org.json.JSONObject;

final class Core {
    static final ExecutorService IO;
    static final int LIMIT = 2051;
    static final ExecutorService NET;
    static final ExecutorService META;
    static final AtomicBoolean ORIENT_SCANNING = new AtomicBoolean(false);
    static final int ORIENT_BOTH = 0;
    static final int ORIENT_PORTRAIT = 1;
    static final int ORIENT_LANDSCAPE = 2;
    static final LruCache<String, Bitmap> cache;
    static final String[] modes;
    static final String[] scenes;
    static final String[] sources;
    ArrayList<Integer> cached;
    ArrayList<Integer> cachedPortrait;
    ArrayList<Integer> cachedLandscape;
    final int[] orientCache = new int[LIMIT];
    final File dir;
    final SharedPreferences p;

    static native long day(long j, int i);

    static native long delay(long j, int i, long j2);

    static native int pick(long j, int i, long j2, int i2, long j3, int i3, long j4, long j5);

    static native int ridge(int i, int i2, long j);

    static native int sample(int i, int i2, long j, int i3);

    static {
        System.loadLibrary("kabewe");
        IO = Executors.newSingleThreadExecutor();
        modes = new String[]{"固定", "10 秒", "1 分钟", "15 分钟", "1 小时", "每天", "按时段"};
        scenes = new String[]{"暮色山海", "青蓝极夜", "琥珀日出"};
        NET = Executors.newSingleThreadExecutor();
        META = Executors.newSingleThreadExecutor();
        cache = new BitmapCache(14680064);
        sources = new String[]{"必应每日", "Wallhaven", "NASA 星空", "维基共享资源", "Picsum 摄影"};
    }

    Core(Context context) {
        this.p = context.getSharedPreferences("deck", 0);
        this.dir = context.getFilesDir();
        Transport.prefs = this.p;
        cache.resize(this.p.getInt("memory", 14) * 1048576);
        Arrays.fill(this.orientCache, -1);
        ensureOrientations();
    }

    static String encode(BitSet bitSet) {
        return Base64.encodeToString(bitSet.toByteArray(), 2);
    }

    BitSet bits(String str) {
        String string = this.p.getString(str + "V2", null);
        if (string == null) {
            return BitSet.valueOf(new long[]{this.p.getLong(str, str.equals("all") ? 7L : 0L)});
        }
        return BitSet.valueOf(Base64.decode(string, 2));
    }

    BitSet all() {
        return bits("all");
    }

    BitSet stars() {
        return bits("stars");
    }

    int mode() {
        return this.p.getInt("mode", 0);
    }

    ArrayList<Integer> custom() {
        return Policy.queue(all(),null,null,p.getString("list",""),false,true);
    }

    void invalidate() {
        this.cached = null;
        this.cachedPortrait = null;
        this.cachedLandscape = null;
        Arrays.fill(this.orientCache, -1);
    }

    ArrayList<Integer> order() {
        if (this.cached == null) {
            this.cached = computeOrder();
        }
        return this.cached;
    }

    ArrayList<Integer> computeOrder() {
        String scope=p.getString("scope","");
        return Policy.queue(all(), stars(), scope.isEmpty()?null:Library.members(p,scope),
                p.getBoolean("custom",false)?p.getString("list",""):null,p.getBoolean("only",false),false);
    }

    int orientation(int slot) {
        if (slot < 3 || slot >= LIMIT) {
            return ORIENT_BOTH;
        }
        if (this.orientCache[slot] != -1) {
            return this.orientCache[slot];
        }
        int result;
        String manual = this.p.getString("orient:" + slot, "");
        if ("p".equals(manual)) {
            result = ORIENT_PORTRAIT;
        } else if ("l".equals(manual)) {
            result = ORIENT_LANDSCAPE;
        } else if ("b".equals(manual)) {
            result = ORIENT_BOTH;
        } else {
            String auto = this.p.getString("autoOrient:" + slot, "");
            result = "p".equals(auto) ? ORIENT_PORTRAIT : ("l".equals(auto) ? ORIENT_LANDSCAPE : ORIENT_BOTH);
        }
        this.orientCache[slot] = result;
        return result;
    }

    boolean suits(int slot, boolean landscape) {
        int orient = orientation(slot);
        return orient == ORIENT_BOTH || (orient == ORIENT_LANDSCAPE) == landscape;
    }

    static int classify(int width,int height) {
        return Policy.classify(width,height);
    }

    void ensureOrientations() {
        if (!ORIENT_SCANNING.compareAndSet(false, true)) {
            return;
        }
        try {
            BitSet bits = all();
            boolean missing = false;
            for (int slot = bits.nextSetBit(3); slot >= 0; slot = bits.nextSetBit(slot + 1)) {
                if (!this.p.contains("autoOrient:" + slot)) {
                    missing = true;
                    break;
                }
            }
            if (!missing) {
                ORIENT_SCANNING.set(false);
                return;
            }
            META.execute(new Runnable() {
                @Override
                public void run() {
                    try {
                        SharedPreferences.Editor editor = p.edit();
                        boolean changed = false;
                        BitSet bits = all();
                        for (int slot = bits.nextSetBit(3); slot >= 0; slot = bits.nextSetBit(slot + 1)) {
                            if (p.contains("autoOrient:" + slot)) {
                                continue;
                            }
                            BitmapFactory.Options options = new BitmapFactory.Options();
                            options.inJustDecodeBounds = true;
                            BitmapFactory.decodeFile(file(slot).getPath(), options);
                            int orient = classify(options.outWidth, options.outHeight);
                            editor.putString("autoOrient:" + slot, orient == ORIENT_PORTRAIT ? "p" : (orient == ORIENT_LANDSCAPE ? "l" : "b"));
                            changed = true;
                        }
                        if (changed) {
                            editor.apply();
                        }
                        invalidate();
                    } finally {
                        ORIENT_SCANNING.set(false);
                    }
                }
            });
        } catch (RuntimeException e) {
            ORIENT_SCANNING.set(false);
        }
    }

    ArrayList<Integer> order(boolean landscape) {
        if (landscape && this.cachedLandscape != null) {
            return this.cachedLandscape;
        }
        if (!landscape && this.cachedPortrait != null) {
            return this.cachedPortrait;
        }
        ArrayList<Integer> base = order();
        ArrayList<Integer> result = p.getBoolean("orientFilter", true)
                ? Policy.oriented(base, this::orientation, landscape, p.getInt("anchor",0)) : base;
        if (landscape) {
            this.cachedLandscape = result;
        } else {
            this.cachedPortrait = result;
        }
        return result;
    }

    // Use one time sample for both the slot and its deadline. A draw crossing
    // the deadline must request a new frame immediately, not wait a full period.
    long schedule(boolean landscape, long now) {
        ArrayList<Integer> ids = order(landscape);
        if (ids.isEmpty()) return 0;
        int mode = mode();
        long start = p.getLong("start", 0L);
        long local = mode == 6 ? now + TimeZone.getDefault().getOffset(now) : now;
        int anchor = Math.max(0, ids.indexOf(p.getInt("anchor", 0)));
        long plan = Policy.schedule(ids.size(), anchor, now-start, local, mode, customMs(),
                sequence(), p.getLong("seed", start), p.getLong("pos", 0L));
        return ((long)ids.get((int)(plan >>> 32)) << 32) | (plan & 0xffffffffL);
    }

    long customMs() {
        return this.p.getLong("customMs", 300000L);
    }

    int sequence() {
        if (this.p.getBoolean("random", false)) {
            return 2;
        }
        return this.p.getBoolean("mix", false) ? 1 : 0;
    }

    String duration() {
        StringBuilder sbAppend;
        String str;
        long jCustomMs = customMs() / 1000;
        if (jCustomMs % 3600 == 0) {
            sbAppend = new StringBuilder().append(jCustomMs / 3600);
            str = " 小时";
        } else if (jCustomMs % 60 == 0) {
            sbAppend = new StringBuilder().append(jCustomMs / 60);
            str = " 分钟";
        } else {
            sbAppend = new StringBuilder().append(jCustomMs);
            str = " 秒";
        }
        return sbAppend.append(str).toString();
    }

    int current() {
        return current(false);
    }

    int current(boolean landscape) {
        return (int)(schedule(landscape, System.currentTimeMillis()) >>> 32);
    }

    void step(int i) {
        step(i, false);
    }

    void step(int i, boolean landscape) {
        if (order(landscape).size() <= 1 || mode() == 6) {
            return;
        }
        long jCurrentTimeMillis = System.currentTimeMillis();
        long j = this.p.getLong("start", jCurrentTimeMillis);
        long pos = Policy.step(p.getLong("pos",0L),jCurrentTimeMillis-j,mode(),customMs(),i);
        p.edit().putLong("seed",p.getLong("seed",j)).putLong("pos",pos).putLong("start",jCurrentTimeMillis).apply();
    }

    void set(int i, SharedPreferences.Editor editor) {
        invalidate();
        editor.remove("seed").remove("pos").putInt("anchor", i).putLong("start", System.currentTimeMillis()).apply();
    }

    void select(int i) {
        SharedPreferences.Editor editorEdit = this.p.edit();
        if (!order().contains(Integer.valueOf(i))) {
            editorEdit.remove("scope").putBoolean("only", false).putBoolean("custom", false);
        }
        if (mode() == 6) {
            editorEdit.putInt("mode", 0);
        }
        set(i, editorEdit);
    }

    String name(int i) {
        return this.p.getString("name" + i, i < 3 ? scenes[i] : "本地图片");
    }

    static class BitmapCache extends LruCache<String, Bitmap> {
        BitmapCache(int i) {
            super(i);
        }

        @Override
        public int sizeOf(String str, Bitmap bitmap) {
            return bitmap.getAllocationByteCount();
        }
    }

    File file(int i) {
        return new File(this.dir, "wall-" + i);
    }

    Bitmap read(int i, int i2) {
        String str = this.p.getString("hash" + i, "") + ":" + i2;
        Bitmap bitmap = cache.get(str);
        if (bitmap != null) {
            return bitmap;
        }
        File file = file(i);
        BitmapFactory.Options options = new BitmapFactory.Options();
        options.inJustDecodeBounds = true;
        BitmapFactory.decodeFile(file.getPath(), options);
        options.inSampleSize = sample(options.outWidth, options.outHeight, file.length(), i2);
        if (options.inSampleSize == 0) {
            return null;
        }
        options.inJustDecodeBounds = false;
        Bitmap bitmapDecodeFile = BitmapFactory.decodeFile(file.getPath(), options);
        if (bitmapDecodeFile != null && bitmapDecodeFile.getAllocationByteCount() <= cache.maxSize()) {
            cache.put(str, bitmapDecodeFile);
        }
        return bitmapDecodeFile;
    }

    static InputStream get(String str) throws IOException {
        try {
            return openOnce(str);
        } catch (SocketException e) {
            if (!Policy.matches(str,Policy.RECONNECT) || Transport.usb()) throw e;
            return direct(str);
        }
    }

    static InputStream openOnce(String str) throws IOException {
        if (Transport.usb() && Transport.routed(new URL(str).getHost())) {
            return Transport.fetch(str);
        }
        return direct(str);
    }

    static InputStream direct(String str) throws IOException {
        HttpsURLConnection httpsURLConnection = (HttpsURLConnection) new URL(str).openConnection();
        if (Policy.matches(str,Policy.REFERER)) {
            httpsURLConnection.setRequestProperty("Referer", "https://www.pixiv.net/");
        }
        httpsURLConnection.setInstanceFollowRedirects(false);
        httpsURLConnection.setConnectTimeout(12000);
        httpsURLConnection.setReadTimeout(20000);
        httpsURLConnection.setRequestProperty("User-Agent", "KabeweEngine/3.0 Android");
        try {
            if (Policy.matches(str,Policy.REDIRECT) && httpsURLConnection.getResponseCode() == 302) {
                String headerField = httpsURLConnection.getHeaderField("Location");
                httpsURLConnection.disconnect();
                if (headerField == null || !Policy.matches(headerField,Policy.DESTINATION)) {
                    throw new IOException();
                }
                return get(headerField);
            }
            if (httpsURLConnection.getResponseCode() != 200) {
                throw new IOException("HTTP " + httpsURLConnection.getResponseCode());
            }
            return new HttpBody(httpsURLConnection);
        } catch (IOException e) {
            httpsURLConnection.disconnect();
            throw e;
        }
    }

    static JSONObject json(String str) throws Exception {
        InputStream inputStream = get(str);
        try {
            ByteArrayOutputStream byteArrayOutputStream = new ByteArrayOutputStream();
            transfer(inputStream, byteArrayOutputStream, 1048576);
            JSONObject jSONObject = new JSONObject(byteArrayOutputStream.toString("UTF-8"));
            if (inputStream != null) {
                inputStream.close();
            }
            return jSONObject;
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
    }

    static void transfer(InputStream inputStream, OutputStream outputStream, int i) throws IOException {
        byte[] bArr = new byte[32768];
        long jElapsedRealtime = SystemClock.elapsedRealtime() + 30000;
        while (true) {
            int i2 = inputStream.read(bArr);
            if (i2 != -1) {
                i -= i2;
                if (i < 0 || SystemClock.elapsedRealtime() > jElapsedRealtime) {
                    throw new IOException("limit");
                }
                outputStream.write(bArr, 0, i2);
            } else {
                return;
            }
        }
    }

    int fetch(int i) throws Exception {
        String string;
        String str;
        Random random = new Random();
        if (i == 0) {
            JSONObject jSONObject = json("https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=1&mkt=zh-CN").getJSONArray("images").getJSONObject(0);
            String string2 = jSONObject.getString("url");
            if (!string2.startsWith("/th?id=OHR.")) {
                throw new IOException();
            }
            string = "https://www.bing.com" + string2;
            str = "必应 · " + jSONObject.optString("title", jSONObject.getString("startdate"));
        } else if (i == 1) {
            JSONObject jSONObject2 = json("https://wallhaven.cc/api/v1/search?q=landscape&categories=100&purity=100&sorting=random").getJSONArray("data").getJSONObject(0);
            string = jSONObject2.getString("path");
            if (!"sfw".equals(jSONObject2.getString("purity")) || !string.startsWith("https://w.wallhaven.cc/full/")) {
                throw new IOException();
            }
            str = "Wallhaven · " + jSONObject2.getString("id");
        } else if (i == 2) {
            JSONArray jSONArray = json("https://images-api.nasa.gov/search?q=nebula&media_type=image&page_size=30").getJSONObject("collection").getJSONArray("items");
            String string3 = jSONArray.getJSONObject(random.nextInt(jSONArray.length())).getJSONArray("data").getJSONObject(0).getString("nasa_id");
            if (!string3.matches("[a-zA-Z0-9_-]{1,100}")) {
                throw new IOException();
            }
            String str2 = "NASA · " + string3;
            String str3 = "https://images-assets.nasa.gov/image/" + string3 + "/" + string3 + "~large.jpg";
            try {
                InputStream inputStream = get(str3);
                try {
                    int iStore = store(inputStream, str2);
                    if (inputStream != null) {
                        inputStream.close();
                    }
                    return iStore;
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
            } catch (IOException e) {
                if (!"HTTP 404".equals(e.getMessage())) {
                    throw e;
                }
                string = str3.replace("~large.jpg", "~medium.jpg");
                str = str2;
            }
        } else if (i == 3) {
            JSONObject jSONObject3 = json("https://commons.wikimedia.org/w/api.php?action=query&format=json&generator=categorymembers&gcmtitle=Category:Featured_pictures_of_landscapes&gcmtype=file&gcmlimit=10&prop=imageinfo&iiprop=url&iiurlwidth=1920").getJSONObject("query").getJSONObject("pages");
            JSONObject jSONObject4 = jSONObject3.getJSONObject(jSONObject3.names().getString(random.nextInt(jSONObject3.length())));
            string = jSONObject4.getJSONArray("imageinfo").getJSONObject(0).getString("thumburl");
            if (string.startsWith("https://upload.wikimedia.org/")) {
                str = "Commons · " + jSONObject4.getString("title").substring(5);
            } else {
                throw new IOException();
            }
        } else if (i == 4) {
            int i2 = new int[]{10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 28, 29, 37, 39, 62, 1015, 1016, 1018}[random.nextInt(18)];
            string = "https://picsum.photos/id/" + i2 + "/2560/1600";
            str = "Picsum · " + i2;
        } else {
            throw new IOException();
        }
        InputStream inputStream2 = get(string);
        try {
            int iStore2 = store(inputStream2, str);
            if (inputStream2 != null) {
                inputStream2.close();
            }
            return iStore2;
        } catch (Throwable th3) {
            if (inputStream2 != null) {
                try {
                    inputStream2.close();
                } catch (Throwable th4) {
                    th3.addSuppressed(th4);
                }
            }
            throw th3;
        }
    }

    int store(InputStream inputStream, String str) throws Exception {
        return store(inputStream, str, false);
    }

    int store(InputStream inputStream, String str, boolean z) throws Exception {
        try (StagedImage image = StagedImage.local(dir, inputStream)) {
            return commitImage(image, str, z);
        }
    }

    int commitImage(StagedImage image, String str, boolean z) throws Exception {
        File fileCreateTempFile = image.file;
        String strEncodeToString = Base64.encodeToString(image.digest(), Base64.NO_WRAP);
        BitmapFactory.Options options = new BitmapFactory.Options();
        options.inJustDecodeBounds = true;
        BitmapFactory.decodeFile(fileCreateTempFile.getPath(), options);
        int sourceWidth = options.outWidth;
        int sourceHeight = options.outHeight;
        options.inSampleSize = sample(options.outWidth, options.outHeight, fileCreateTempFile.length(), 1);
        if (options.inSampleSize == 0 || !Arrays.asList("image/jpeg", "image/webp", "image/png").contains(options.outMimeType)) {
            throw new IOException("format");
        }
        options.inJustDecodeBounds = false;
        Bitmap bitmapDecodeFile = BitmapFactory.decodeFile(fileCreateTempFile.getPath(), options);
        if (bitmapDecodeFile == null) {
            throw new IOException("decode");
        }
        bitmapDecodeFile.recycle();
        synchronized (Core.class) {
            BitSet bitSetAll = all();
            long length = fileCreateTempFile.length();
            for (int iNextSetBit = bitSetAll.nextSetBit(3); iNextSetBit >= 0; iNextSetBit = bitSetAll.nextSetBit(iNextSetBit + 1)) {
                if (!strEncodeToString.equals(this.p.getString("hash" + iNextSetBit, "")) || (z && !str.equals(name(iNextSetBit)))) {
                    length += file(iNextSetBit).length();
                } else {
                    return iNextSetBit;
                }
            }
            int iNextClearBit = bitSetAll.nextClearBit(3);
            bitSetAll.set(iNextClearBit);
            if (!Policy.accept(iNextClearBit,length,this.dir.getUsableSpace())) {
                throw new IOException("full");
            }
            if (!fileCreateTempFile.renameTo(file(iNextClearBit))) {
                throw new IOException("rename");
            }
            this.p.edit().putString("name" + iNextClearBit, str).putString("hash" + iNextClearBit, strEncodeToString).putString("allV2", encode(bitSetAll)).putString("autoOrient:" + iNextClearBit, classify(sourceWidth, sourceHeight) == ORIENT_PORTRAIT ? "p" : (classify(sourceWidth, sourceHeight) == ORIENT_LANDSCAPE ? "l" : "b")).apply();
            return iNextClearBit;
        }
    }

    int remove(BitSet bitSet) {
        int iCardinality;
        synchronized (Core.class) {
            
            BitSet bitSetAll = all();
            BitSet bitSetStars = stars();
            BitSet bitSet2 = Policy.membership(bitSetAll,null,bitSet,false);
            for (int iNextSetBit = bitSet2.nextSetBit(3); iNextSetBit >= 0; iNextSetBit = bitSet2.nextSetBit(iNextSetBit + 1)) {
                if (file(iNextSetBit).exists() && !file(iNextSetBit).delete()) {
                    bitSet2.clear(iNextSetBit);
                }
            }
            ArrayList<Integer> arrayListCustom = custom();
            arrayListCustom.removeIf((entryValue) -> bitSet2.get(((Integer) entryValue).intValue()));
            bitSetAll.andNot(bitSet2);
            bitSetStars.andNot(bitSet2);
            SharedPreferences.Editor editorPutString = this.p.edit().putString("allV2", encode(bitSetAll)).putString("starsV2", encode(bitSetStars)).putString("list", TextUtils.join(",", arrayListCustom));
            for (int iNextSetBit2 = bitSet2.nextSetBit(3); iNextSetBit2 >= 0; iNextSetBit2 = bitSet2.nextSetBit(iNextSetBit2 + 1)) {
                editorPutString.remove(DisplayFit.key(iNextSetBit2)).remove(DisplayFit.key(iNextSetBit2, false)).remove(DisplayFit.key(iNextSetBit2, true)).remove("autoOrient:" + iNextSetBit2).remove("orient:" + iNextSetBit2).remove("name" + iNextSetBit2).remove("source" + iNextSetBit2).remove("hash" + iNextSetBit2);
            }
            for (String str : Library.keys(this.p)) {
                BitSet bitSetMembers = Library.members(this.p, str);
                bitSetMembers.andNot(bitSet2);
                editorPutString.putString("items:" + str, encode(bitSetMembers));
                if (bitSetMembers.isEmpty() && str.equals(this.p.getString("scope", ""))) {
                    editorPutString.remove("scope");
                }
            }
            if (arrayListCustom.isEmpty()) {
                editorPutString.putBoolean("custom", false);
            }
            if (bitSetStars.isEmpty()) {
                editorPutString.putBoolean("only", false);
            }
            if (bitSet2.get(this.p.getInt("anchor", 0))) {
                editorPutString.remove("anchor").remove("pos").remove("seed").putLong("start", System.currentTimeMillis());
            }
            editorPutString.apply();
            invalidate();
            cache.evictAll();
            iCardinality = bitSet2.cardinality();
        }
        return iCardinality;
    }
}
