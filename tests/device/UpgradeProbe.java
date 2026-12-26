package app.kabewe.engine;

import android.content.*;
import android.util.Base64;
import java.io.*;
import java.nio.file.Files;
import java.security.MessageDigest;
import java.util.*;
import static app.kabewe.engine.GalleryProbe.*;

// Two processes with distinct APKs and native libraries share only this
// synthetic directory. Never read the installed application's data.
public final class UpgradeProbe {
    static final File dir = new File("compat");
    static final File deck = new File(dir, "prefs");
    static final String title = "测试 🌄 夕暮れ";
    static final Context context = new ContextWrapper(null) {
        public File getFilesDir() { return dir; }
        public SharedPreferences getSharedPreferences(String name, int flags) {
            check(name.equals("deck") || name.equals("kabewe_ui"), "namespace");
            return prefs;
        }
    };

    static void seed() throws Exception {
        check(dir.mkdir(), "fresh fixture");
        Core core = new Core(context);
        for (int i=0; i<2; i++) {
            byte[] png = image(i==0 ? 256 : 128, i==0 ? 128 : 256, 0xff123456+i);
            check(core.store(new ByteArrayInputStream(png), title+i, true)==3+i, "slot");
        }
        BitSet pair=new BitSet();
        pair.set(3,5);
        prefs.edit().putString("scope","g").putString("g","相册")
            .putString("items:g", Core.encode(pair)).putString("starsV2", Core.encode(pair))
            .putString("fitP:3","2,1,100,0,0").putString("list","4,3")
            .putBoolean("custom",true).putInt("anchor",4).putInt("mode",7)
            .putLong("start",1797744000000L).putLong("customMs",2700000L)
            .putString(Collector.key(2),"{\"source\":2,\"count\":3,\"wifi\":true}")
            .putString("skin","sky").putString("night_mode","dark").apply();
        try (DataOutputStream out=new DataOutputStream(new FileOutputStream(deck))) {
            for (String key:new TreeSet<>(map.keySet())) {
                Object value=map.get(key);
                out.writeUTF(key); out.writeUTF(value.getClass().getSimpleName()); out.writeUTF(value.toString());
            }
        }
        System.out.println("PASS 3.0.2 synthetic fixture written: "+map.size()+" keys");
    }

    static void verify() throws Exception {
        try (DataInputStream in=new DataInputStream(new FileInputStream(deck))) {
            while (in.available()>0) {
                String key=in.readUTF(), type=in.readUTF(), v=in.readUTF();
                switch(type) {
                    case "Boolean": map.put(key,Boolean.valueOf(v)); break;
                    case "Integer": map.put(key,Integer.valueOf(v)); break;
                    case "Long": map.put(key,Long.valueOf(v)); break;
                    case "String": map.put(key,v); break;
                    default: throw new AssertionError(type);
                }
            }
        }
        Map<String,Object> before=new HashMap<>(map);
        Core c=new Core(context);
        check(c.all().cardinality()==5 && c.mode()==7, "mode");
        check(c.order().equals(Arrays.asList(4,3)), "order");
        check(c.stars().cardinality()==2 && c.stars().equals(Library.members(prefs,"g")), "album");
        check(c.suits(3,true) && c.suits(4,false), "orientation");
        check(Collector.config(prefs,2).getInt("count")==3, "collector");
        Theme t=Theme.resolve(context);
        check(t.isDark && t.skin.equals("sky"), "theme");
        for (int i=3; i<=4; i++) {
            byte[] data=Files.readAllBytes(c.file(i).toPath());
            String sum=Base64.encodeToString(MessageDigest.getInstance("SHA-256").digest(data),2);
            check(sum.equals(map.get("hash"+i)) && c.read(i,0)!=null, "integrity");
            check(c.name(i).equals(title+(i-3)), "unicode");
        }
        check(before.equals(map), "preferences modified");
        System.out.println("PASS candidate read "+map.size()+" keys unchanged, two images, hashes, Unicode, album, stars, queue, orientations, theme and job");
    }

    public static void main(String[] args) {
        try {
            check(dir.getCanonicalPath().matches("/data/local/tmp/kw30018[.][A-Za-z0-9]+/compat"),"scratch");
            if ("seed".equals(args[0])) seed(); else verify();
            System.exit(0);
        } catch (Throwable t) { t.printStackTrace(); System.exit(1); }
    }
}
