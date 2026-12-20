package app.kabewe.engine;

import java.io.IOException;
import java.net.URLEncoder;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONObject;

final class Catalog {
    static final String[] names = {"Safebooru", "Danbooru", "AIBooru", "Yande.re", "WallpapersCraft", "Wallspic", "E-Shuushuu", "ManyACG", "TheAnimeGallery"};
    static final String[] tips = {"全年龄插画，默认 landscape", "普通分级插画，默认 scenery", "AI 插画 · 普通分级，默认 scenery", "安全分级插画，默认 landscape", "动漫壁纸 · 1920 × 1080", "动漫壁纸 · 含竖屏", "近期插画 · 可按编号筛选", "首页插画 · 保存 WebP 预览，优先加载 AVIF 缩略图", "首页精选 · 保存公开 WebP 图片"};

    Catalog() {
    }

    static ArrayList<Discover.Item> browse(int i, String str, int i2) throws Exception {
        String str2;
        String str3;
        String strGroup;
        String strReplace;
        String str4;
        String string;
        String str5;
        String str6;
        String str7;
        ArrayList<Discover.Item> arrayList = new ArrayList<>();
        int i3 = 0;
        if (i <= 8) {
            boolean z = i == 5;
            boolean z2 = i == 8;
            if (str.isEmpty()) {
                strReplace = (z || z2) ? "landscape" : "scenery";
            } else {
                strReplace = str.replace(' ', '_');
            }
            if (!Policy.matches(strReplace,Policy.TAG)) {
                throw new IOException();
            }
            if (z) {
                string = "https://safebooru.org/index.php?page=dapi&s=post&q=index&json=1&limit=12&pid=" + i2 + "&tags=";
            } else {
                StringBuilder sb = new StringBuilder();
                if (z2) {
                    str4 = "https://yande.re/post.json";
                } else {
                    str4 = i == 6 ? "https://danbooru.donmai.us/posts.json" : "https://aibooru.online/posts.json";
                }
                string = sb.append(str4).append("?limit=12&page=").append(i2 + 1).append("&tags=").append(z2 ? "rating%3As+" : "rating%3Ag+").toString();
            }
            JSONArray jSONArray = new JSONArray(new String(Discover.read(string + URLEncoder.encode(strReplace, "UTF-8")), "UTF-8"));
            while (i3 < jSONArray.length() && arrayList.size() < 12) {
                JSONObject jSONObject = jSONArray.getJSONObject(i3);
                if (z) {
                    str5 = "general";
                } else {
                    str5 = z2 ? "s" : "g";
                }
                if (str5.equals(jSONObject.optString("rating"))) {
                    String strOptString = jSONObject.optString((z || z2) ? "preview_url" : "preview_file_url");
                    if (z) {
                        str6 = "file_url";
                    } else {
                        str6 = z2 ? "jpeg_url" : "large_file_url";
                    }
                    String strOptString2 = jSONObject.optString(str6);
                    if (!z && !z2 && jSONObject.optLong("file_size", Long.MAX_VALUE) <= 16777216 && Policy.matches(jSONObject.optString("file_url"),Policy.IMAGE)) {
                        strOptString2 = jSONObject.getString("file_url");
                    }
                    if (z) {
                        str7 = "https://safebooru.org/";
                    } else {
                        str7 = i == 6 ? "https://cdn.donmai.us/" : "https://cdn.aibooru.download/";
                    }
                    if (strOptString.startsWith(z2 ? "https://assets.yande.re/data/preview/" : str7)) {
                        if (z2) {
                            str7 = "https://files.yande.re/";
                        }
                        if (strOptString2.startsWith(str7) && Policy.matches(strOptString2,Policy.IMAGE)) {
                            arrayList.add(new Discover.Item(names[i - 5] + " #" + jSONObject.getLong("id") + " · " + jSONObject.optString((z || z2) ? "tags" : "tag_string"), strOptString, strOptString2));
                        }
                    }
                }
                i3++;
            }
            return arrayList;
        }
        switch (i) {
            case 9:
                str2 = "https://wallpaperscraft.com/catalog/anime" + (i2 == 0 ? "" : "/page" + (i2 + 1));
                str3 = "src=\"(https://images[.]wallpaperscraft[.]com/image/single/[a-zA-Z0-9_-]+_300x168[.]jpg)\" alt=\"([^\"]+)\"";
                break;
            case 10:
                i3 = i2 * 12;
                str2 = "https://wallspic.com/tag/anime";
                str3 = "\"description\":\"([^\"]+)\",\"datePublished\":\"[^\"]+\",\"contentUrl\":\"(https://img[0-9][.]wallspic[.]com/crops/[^\"]+[.]jpg)\".{0,180}?\"contentUrl\":\"(https://img[0-9][.]wallspic[.]com/previews/[^\"]+[.]jpg)\"";
                break;
            case 11:
                str2 = "https://e-shuushuu.net/" + (i2 == 0 ? "" : "?page=" + (i2 + 1));
                str3 = "url:\"(https://cdn[.]e-shuushuu[.]net/fullsize/([0-9-]+)[.](?:jpg|png|webp))\",thumbnail_url:\"(https://cdn[.]e-shuushuu[.]net/thumbs/[0-9-]+[.]webp)\"";
                break;
            case 12:
                i3 = i2 * 12;
                str2 = "https://manyacg.top/";
                str3 = "src=\"(https://cdn[.]manyacg[.]top/[A-Za-z0-9/_-]+_thumb[.]avif)\" alt=\"([^\"]+)\"";
                break;
            case 13:
                i3 = i2 * 12;
                str2 = "https://theanimegallery.com/";
                str3 = "src=\"(https://cdn[.]theanimegallery[.]com/theanimegallery/[A-Za-z0-9_-]+[.]webp)\" alt=\"([^\"]+)\"";
                break;
            default:
                throw new IOException();
        }
        Matcher matcher = Pattern.compile(str3).matcher(new String(Discover.read(str2), "UTF-8"));
        HashSet hashSet = new HashSet();
        while (matcher.find() && arrayList.size() < 12) {
            String strReplace2 = matcher.group(i == 10 ? 1 : 2).replace("Preview wallpaper ", "");
            String strGroup2 = (i == 10 || i == 11) ? matcher.group(3) : matcher.group(1);
            if (i != 10) {
                strGroup = i == 11 ? matcher.group(1) : strGroup2.replace("_300x168.jpg", "_1920x1080.jpg").replace("_thumb.avif", "_regular.webp");
            } else {
                strGroup = matcher.group(2);
            }
            if (strReplace2.toLowerCase(Locale.ROOT).contains(str.toLowerCase(Locale.ROOT)) && hashSet.add(strGroup)) {
                int i4 = i3 - 1;
                if (i3 <= 0) {
                    Discover.Item item = new Discover.Item(strReplace2, strGroup2, strGroup);
                    if (i == 12) {
                        item.alternate = strGroup;
                    }
                    arrayList.add(item);
                }
                i3 = i4;
            }
        }
        return arrayList;
    }
}
