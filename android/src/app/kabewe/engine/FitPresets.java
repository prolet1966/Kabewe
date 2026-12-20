package app.kabewe.engine;

import android.content.SharedPreferences;
import java.util.ArrayList;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Named display-fit presets. Built-ins are immutable; custom presets are stored as a small JSON
 * array in the same SharedPreferences file the rest of the engine uses.
 */
final class FitPresets {
    static final String KEY = "fitPresets";
    static final class Entry {
        final String name;
        final String value;
        final boolean custom;

        Entry(String name, String value, boolean custom) {
            this.name = name;
            this.value = value;
            this.custom = custom;
        }
    }

    private static final Entry[] BUILTIN = {
        new Entry("均衡", "0,3,100,0,0", false),
        new Entry("完整深色", "1,1,100,0,0", false),
        new Entry("铺满亚克力", "2,3,100,0,0", false),
        new Entry("纯黑", "0,2,100,0,0", false)
    };

    private FitPresets() {
    }

    static ArrayList<Entry> all(SharedPreferences p) {
        ArrayList<Entry> out = new ArrayList<>();
        for (Entry entry : BUILTIN) {
            out.add(entry);
        }
        out.addAll(custom(p));
        return out;
    }

    static ArrayList<Entry> custom(SharedPreferences p) {
        ArrayList<Entry> out = new ArrayList<>();
        JSONArray array = read(p);
        for (int i = 0; i < array.length(); i++) {
            JSONObject object = array.optJSONObject(i);
            if (object == null) {
                continue;
            }
            String name = object.optString("name", "");
            String value = object.optString("value", "");
            if (!name.isEmpty() && !value.isEmpty()) {
                out.add(new Entry(name, value, true));
            }
        }
        return out;
    }

    static String validationError(SharedPreferences p, String raw) {
        String name = raw == null ? "" : raw.trim();
        if (name.isEmpty()) {
            return "请输入预设名称";
        }
        if (name.length() > 24) {
            return "名称不超过 24 个字符";
        }
        for (Entry entry : BUILTIN) {
            if (entry.name.equals(name)) {
                return "该名称已被内置预设使用";
            }
        }
        for (Entry entry : custom(p)) {
            if (entry.name.equals(name)) {
                return "名称已存在";
            }
        }
        return null;
    }

    static boolean save(SharedPreferences p, String raw, String value) {
        if (validationError(p, raw) != null) {
            return false;
        }
        String name = raw.trim();
        JSONArray array = read(p);
        try {
            array.put(new JSONObject().put("name", name).put("value", value));
        } catch (Exception e) {
            return false;
        }
        p.edit().putString(KEY, array.toString()).apply();
        return true;
    }

    static boolean remove(SharedPreferences p, String raw) {
        String name = raw == null ? "" : raw.trim();
        JSONArray array = read(p);
        JSONArray kept = new JSONArray();
        boolean removed = false;
        for (int i = 0; i < array.length(); i++) {
            JSONObject object = array.optJSONObject(i);
            if (object != null && name.equals(object.optString("name", ""))) {
                removed = true;
                continue;
            }
            if (object != null) {
                kept.put(object);
            }
        }
        if (removed) {
            p.edit().putString(KEY, kept.toString()).apply();
        }
        return removed;
    }

    private static JSONArray read(SharedPreferences p) {
        try {
            String raw = p.getString(KEY, "[]");
            return raw == null ? new JSONArray() : new JSONArray(raw);
        } catch (Exception e) {
            return new JSONArray();
        }
    }
}
