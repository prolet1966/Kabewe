package app.kabewe.engine;

import java.util.*;
import java.io.*;

// Opt-in live test. Never print response bodies, titles, image URLs or cookies.
public final class SourceProbe {
    static void enableUsb() {
        if (!"1".equals(System.getenv("KABEWE_USB"))) return;
        GalleryProbe.map.put("usb", true);
        android.content.SharedPreferences sp=(android.content.SharedPreferences)java.lang.reflect.Proxy.newProxyInstance(
            SourceProbe.class.getClassLoader(),new Class[]{android.content.SharedPreferences.class},(o,m,a)->{
                String n=m.getName();
                if(n.equals("getBoolean")&&a.length==2)return "usb".equals(a[0])?Boolean.TRUE:a[1];
                if(n.startsWith("get")&&a.length==2)return a[1];
                if(n.equals("contains"))return "usb".equals(a[0]);
                if(n.equals("getAll"))return new HashMap<String,Object>();
                throw new AssertionError(n);
            });
        Transport.prefs=sp;
    }
    public static void main(String[] args) {
        try {
            int source=Integer.parseInt(args[0]);
            enableUsb();
            String query=source==5 || source==2 ? "landscape" : "";
            ArrayList<Discover.Item> items=Discover.search(source,0,false,query,0);
            System.out.println("source="+source+" items="+items.size());
            if (items.isEmpty()) System.exit(2);
            if (args.length>1) {
                File dir=new File("probe").getCanonicalFile();
                if (!dir.getPath().matches("/data/local/tmp/kw30018[.][A-Za-z0-9]+/probe") || !dir.mkdir()) throw new IOException();
                try {
                    Core core=new Core(new android.content.ContextWrapper(null){
                        public File getFilesDir(){return dir;}
                        public android.content.SharedPreferences getSharedPreferences(String name,int mode){return GalleryProbe.prefs;}
                    });
                    if ("collect".equals(args[1])) {
                        String plan=new org.json.JSONObject().put("source",source).put("q",query)
                            .put("period",0).put("count",1).put("group","").toString();
                        core.p.edit().putString(Collector.key(source),plan).apply();
                        for(int i=0; i<2; i++){
                            java.util.concurrent.CountDownLatch done=new java.util.concurrent.CountDownLatch(1);
                            Collector.execute(core,source,()->false,done::countDown);
                            if(!done.await(90,java.util.concurrent.TimeUnit.SECONDS))throw new AssertionError("timeout");
                            String line=core.p.getString("log:"+source,"");
                            if(!line.contains(i==0 ? "新增 1" : "复用 1") || core.all().cardinality()!=4 ||
                                    core.read(3,0)==null || !Discover.SOURCES[source].equals(core.p.getString("source3","")))
                                throw new AssertionError("collector");
                            System.out.println("PASS collector "+(i==0 ? "insert" : "reuse")+" and completion");
                        }
                    } else {
                    int index=Integer.parseInt(System.getenv().getOrDefault("KABEWE_ITEM_INDEX","0"));
                    String url=items.get(Math.max(0,Math.min(index,items.size()-1))).url;
                    int slot;
                    try(InputStream in=Core.openOnce(url)){slot=core.store(in,"sample",false);}
                    if(slot!=3 || core.read(slot,0)==null)throw new AssertionError("decode");
                    try(InputStream in=new FileInputStream(core.file(slot))){
                        if(core.store(in,"duplicate",false)!=slot)throw new AssertionError("duplicate");
                    }
                    System.out.println("PASS download, decode, store, dedup, bytes="+core.file(slot).length());
                    }
                } finally {
                    new File(dir,"wall-3").delete();
                    if (!dir.delete())throw new AssertionError("cleanup");
                }
            }
        } catch (Throwable e) {
            System.out.println("FAIL "+e.getClass().getName());
            for (StackTraceElement t:e.getStackTrace()) if(t.getClassName().startsWith("app.kabewe.")) System.out.println(t.getClassName()+"."+t.getMethodName());
            if(e instanceof Exception)System.out.println(Transport.error((Exception)e));
            System.exit(1);
        }
        System.exit(0);
    }
}
