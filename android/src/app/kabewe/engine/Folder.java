package app.kabewe.engine;

import android.content.ContentResolver;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.util.Log;
import java.io.IOException;
import java.io.InputStream;
import java.util.Arrays;
import java.util.BitSet;
import java.util.HashSet;
import java.util.Map;
import java.util.TreeMap;
import java.util.UUID;

final class Folder {
    static final int REQUEST = 81;

    Folder() {
    }

    static void choose(Home home) {
        if (home.busy || home.discover.working) {
            return;
        }
        Intent intent = new Intent("android.intent.action.OPEN_DOCUMENT_TREE");
        intent.putExtra("android.provider.extra.INITIAL_URI", DocumentsContract.buildDocumentUri("com.android.externalstorage.documents", "primary:Pictures/Kabegame"));
        home.startActivityForResult(intent, REQUEST);
    }

    static void load(Home home, Uri uri) {
        Core core = home.core;
        home.busy = true;
        home.refresh();
        Core.NET.execute(() -> Folder.loadAction2(home, uri, core));
    }

    static void loadAction2(Home home, Uri uri, Core core) {
        String str;
        String str2;
        BitSet bitSet = new BitSet();
        String str3 = "";
        try {
            ContentResolver contentResolver = home.getContentResolver();
            String treeDocumentId = DocumentsContract.getTreeDocumentId(uri);
            Uri uriBuildChildDocumentsUriUsingTree = DocumentsContract.buildChildDocumentsUriUsingTree(uri, treeDocumentId);
            TreeMap treeMap = new TreeMap();
            Cursor cursorQuery = contentResolver.query(uriBuildChildDocumentsUriUsingTree, new String[]{"document_id", "_display_name", "mime_type"}, null, null, null);
            try {
                if (cursorQuery == null) {
                    throw new IOException();
                }
                while (cursorQuery.moveToNext()) {
                    if (Arrays.asList("image/jpeg", "image/png", "image/webp").contains(cursorQuery.getString(2))) {
                        treeMap.put(cursorQuery.getString(1), DocumentsContract.buildDocumentUriUsingTree(uri, cursorQuery.getString(0)));
                        if (treeMap.size() > 2048) {
                            throw new IOException();
                        }
                    }
                }
                if (cursorQuery != null) {
                    cursorQuery.close();
                }
                int size = treeMap.size();
                if (size == 0) {
                    throw new IOException();
                }
                String strSubstring = treeDocumentId.substring(Math.max(treeDocumentId.lastIndexOf(47), treeDocumentId.lastIndexOf(58)) + 1);
                if (strSubstring.isEmpty()) {
                    strSubstring = "本地导入";
                }
                str2 = "a:" + UUID.randomUUID();
                HashSet<String> hashSet = new HashSet(Library.keys(core.p));
                for (String str4 : hashSet) {
                    if (uri.toString().equals(core.p.getString("tree:" + str4, ""))) {
                        str2 = str4;
                    }
                }
                if (hashSet.add(str2)) {
                    core.p.edit().putStringSet("groups", hashSet).putString(str2, strSubstring + " · 原图").putString("tree:" + str2, uri.toString()).apply();
                }
                try {
                    int i = 0;
                    int i2 = 0;
                    for (Object entryObject : treeMap.entrySet()) {
                        Map.Entry entry = (Map.Entry) entryObject;
                        try {
                            InputStream inputStreamOpenInputStream = contentResolver.openInputStream((Uri) entry.getValue());
                            try {
                                bitSet.set(core.store(inputStreamOpenInputStream, (String) entry.getKey(), true));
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
                        } catch (Exception e) {
                            i++;
                        }
                        int i3 = i2 + 1;
                        if (i3 % 20 == 0 || i3 == size) {
                            Library.change(core, str2, bitSet, true);
                            final String progressText = "正在导入 " + i3 + " / " + size;
                            home.runOnUiThread(() -> Folder.loadAction0(home, progressText));
                        }
                        i2 = i3;
                    }
                    str = "已加入 " + bitSet.cardinality() + " 张 · 失败 " + i + " 张";
                    Log.i("KabeFolder", str);
                } catch (Exception e2) {
                    str3 = str2;
                    str = "未能读取文件夹，请选择含有 1 至 2048 张 JPG、PNG 或 WebP 的目录。";
                    str2 = str3;
                }
                final String folderResult = str;
                final String importResult = str2;
                home.runOnUiThread(() -> Folder.loadAction1(home, folderResult, importResult));
            } catch (Throwable th3) {
                if (cursorQuery == null) {
                    throw th3;
                }
                try {
                    cursorQuery.close();
                    throw th3;
                } catch (Throwable th4) {
                    th3.addSuppressed(th4);
                    throw th3;
                }
            }
        } catch (Exception e3) {
        }
    }

    static void loadAction0(Home home, String str) {
        if (home.closed || home.tab != 0) {
            return;
        }
        home.status.setText(str);
    }

    static void loadAction1(Home home, String str, String str2) {
        home.busy = false;
        if (home.closed) {
            return;
        }
        home.notice = str;
        if (home.tab == 0) {
            home.library.open(str2);
        }
    }
}
