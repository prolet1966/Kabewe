package app.kabewe.engine;
public final class RuntimeProbe {
    public static void main(String[] args) throws Exception {
        if(!Policy.matches("wallhaven.cc",Policy.ROUTED)
                || Policy.matches("wallhaven.cc.example",Policy.ROUTED)
                || !Policy.matches("https://i.pximg.net/a.jpg",Policy.REFERER)
                || Policy.matches("file.jpg.zip",Policy.IMAGE)
                || Policy.body(10,9)!=1 || Policy.body(10,-1)!=-2 || Policy.body(10,11)!=-3)
            throw new AssertionError("network policy");

        if(Policy.step(15,2700000L,7,2700000L,1)!=17 || Policy.classify(1,2)!=1
            || !Policy.accept(3,1200L,200000000L) || Policy.preset(1)!=0x0e030c
            || Policy.fps(30,true,true)!=0 || Policy.period(1)!=21600000L
            || Policy.frame(true,true,-1,5,5,true)!=2 || !Policy.collect(true,false,1,0,0,2)
            || Policy.readPlan(1,true,false)!=1200 || Policy.chunk(100,20,1L)!=80)
            throw new AssertionError("runtime JNI");
        String[] components={"Catalog","Collector","Core","Discover","DisplayFit","FitPresets","Folder","Framing","Home","HttpBody","Icons","Library","NetworkRetry","Performance","Policy","PortraitPan","Sheet","StagedImage","Theme","Transport","Ui","Walls"};
        for(String name:components) {
            Class<?> type=Class.forName("app.kabewe.engine."+name,false,RuntimeProbe.class.getClassLoader());
            type.getDeclaredMethods();
            for(Class<?> nested:type.getDeclaredClasses()) nested.getDeclaredMethods();
        }
        java.util.BitSet all=new java.util.BitSet(), favorites=new java.util.BitSet(), album=new java.util.BitSet();
        all.set(0,5); favorites.set(3,7); album.set(3);
        if(!Policy.visible(all,favorites,album,false).equals(album)
                || !Policy.visible(all,favorites,album,true).equals(java.util.BitSet.valueOf(new long[]{16})))
            throw new AssertionError("album visibility");
        System.out.println("PASS 22 component classes, nested method resolution and album filtering");
        PortraitPan pan=new PortraitPan();
        pan.offset(1);pan.down(500,100);pan.move(100,100,800);
        if(pan.page()!=1)throw new AssertionError("pan");
        for(int i=0;i<10000;i++){
            Framing f=new Framing(3840,2160,2512,3840,0,100,0,0,true,i/10000f);
            if(f.left>0.01f || f.left+f.width<2511.99f)throw new AssertionError("geometry");
        }
        java.lang.reflect.Method m=Walls.class.getDeclaredMethod("deadline",long.class,int.class,boolean.class,int.class,boolean.class,long.class);
        m.setAccessible(true);
        if((Long)m.invoke(null,0L,2,false,0,true,0L)!=4003L) throw new AssertionError("deadline");
        if ((Long)m.invoke(null,30L,0,true,0,true,31L)!=64L) throw new AssertionError("crossed deadline");
        if (Policy.schedule(369,194,2700000L,0L,7,2700000L,0,0L,0L)!=((195L<<32)|2700000L)) throw new AssertionError("45 minute plan");
        System.out.println("PASS 45-minute deadline and rendering across a boundary");
        int[] profile=new int[1206];
        for(long time:new long[]{0,130,123456789,98765432100L}){
            Policy.mountains(profile,time);
            for(int j=0;j<1206;j++) if(profile[j]!=Core.ridge(j%201*5,j/201,time/130))
                throw new AssertionError("mountains");
        }
        android.graphics.Bitmap src=android.graphics.Bitmap.createBitmap(256,128,android.graphics.Bitmap.Config.ARGB_8888);
        src.eraseColor(0xff884422);
        android.graphics.Bitmap out=android.graphics.Bitmap.createBitmap(128,256,android.graphics.Bitmap.Config.ARGB_8888);
        android.graphics.Canvas canvas=new android.graphics.Canvas(out);
        android.content.SharedPreferences prefs=(android.content.SharedPreferences)java.lang.reflect.Proxy.newProxyInstance(
                RuntimeProbe.class.getClassLoader(),new Class[]{android.content.SharedPreferences.class},(o,f,a)->a[1]);
        DisplayFit fit=new DisplayFit(prefs,3,false);
        for(int mode=0;mode<3;mode++) for(int bg=0;bg<4;bg++){
            out.eraseColor(0);
            fit.applyEncoded(mode+","+bg+",100,0,0");
            fit.paint(canvas,src,128,256);
            if((out.getPixel(0,0)>>>24)!=255 || out.getPixel(64,128)!=0xff884422)throw new AssertionError("paint");
        }
        for(int scene=0;scene<3;scene++) Walls.draw(canvas,scene,null,5000);
        if(Policy.grid(1920,true,493,30,0)!=0x0006001e00110000L)throw new AssertionError("grid");
        System.out.println("PASS 4824 ridge points, 12 wallpaper styles, 3 animated scenes, grid");
        System.out.println("PASS ARM64 runtime, frame recovery and 10000 JNI geometry calls");
    }
}
