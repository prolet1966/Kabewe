package app.kabewe.engine;
import android.content.*;
import android.graphics.*;
import java.io.*;
import java.lang.reflect.Proxy;
import java.util.*;
public final class GalleryProbe {
 static int checks;
 static void check(boolean b,String label){checks++;if(!b)throw new AssertionError(label);}
 static Map<String,Object> map=new HashMap<>();
 static SharedPreferences.Editor editor(){
  Map<String,Object> edits=new HashMap<>();
  return (SharedPreferences.Editor)Proxy.newProxyInstance(GalleryProbe.class.getClassLoader(),new Class[]{SharedPreferences.Editor.class},(obj,m,a)->{
    String n=m.getName();
    if(n.startsWith("put")){edits.put((String)a[0],a[1]);return obj;}
    if(n.equals("remove")){edits.put((String)a[0],null);return obj;}
    if(n.equals("apply")||n.equals("commit")){
     for(String k:edits.keySet()){if(edits.get(k)==null)map.remove(k);else map.put(k,edits.get(k));}
     return n.equals("commit")?true:null;
    }
    throw new AssertionError(n);
  });
 }
 static SharedPreferences prefs=(SharedPreferences)Proxy.newProxyInstance(GalleryProbe.class.getClassLoader(),new Class[]{SharedPreferences.class},(o,m,a)->{
  if(m.getName().equals("contains"))return map.containsKey(a[0]);
  if(m.getName().equals("edit"))return editor();
  if(m.getName().startsWith("get")&&a.length==2)return map.getOrDefault(a[0],a[1]);
  throw new AssertionError(m.getName());
 });
 static byte[] image(int w,int h,int color){
  Bitmap b=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);b.eraseColor(color);
  ByteArrayOutputStream out=new ByteArrayOutputStream();
  b.compress(Bitmap.CompressFormat.PNG,100,out);b.recycle();return out.toByteArray();
 }
 static void probe()throws Exception{
  File dir=new File("synthetic-"+System.nanoTime()).getCanonicalFile();
  if(!dir.getPath().startsWith("/data/local/tmp/kw30018.")||!dir.mkdir())throw new AssertionError("scratch");
  Core core=new Core(new ContextWrapper(null){
   public File getFilesDir(){return dir;}
   public SharedPreferences getSharedPreferences(String name,int mode){return prefs;}
  });
  int stale=0;
  for(int j=0;j<100;j++){
   boolean wide=j%2==0;
   byte[] b=image(wide?256:128,wide?128:256,0xff001100+j);
   String name="fixture-"+j;
   int n=core.store(new ByteArrayInputStream(b),name,true);
   check(n==3,"slot reuse");check(core.all().cardinality()==4,"count");
   check(core.store(new ByteArrayInputStream(b),name,true)==n,"exact duplicate");
   check(core.store(new ByteArrayInputStream(b),"other",false)==n,"content dedup");
   int other=core.store(new ByteArrayInputStream(b),"other",true);
   check(other==4,"distinct name");
   core.invalidate();
   check(core.suits(n,wide)&&!core.suits(n,!wide),"auto orientation");
   check(core.read(n,0)!=null,"decode");
   map.put("groups",Collections.singleton("g"));map.put("g","fixture");map.put("scope","g");
   BitSet items=new BitSet();items.set(n);items.set(other);items.set(0);
   map.put("items:g",Core.encode(items));map.put("starsV2",Core.encode(items));
   map.put("list","3,4");map.put("custom",true);map.put("anchor",n);
   map.put("fitP:3","2,1,100,0,0");map.put("orient:3","b");
   check(core.remove(items)==2,"delete count");
   check(core.all().cardinality()==3&&core.all().get(0),"builtins");
   check(!map.containsKey("fitP:3")&&!map.containsKey("orient:3")&&!map.containsKey("hash3")&&!map.containsKey("anchor"),"metadata");
   check(core.stars().cardinality()==1&&Library.members(prefs,"g").cardinality()==1,"membership");
   check(core.custom().isEmpty()&&!prefs.getBoolean("custom",true),"custom list");
   check(dir.list().length==0,"files");
   if(core.orientation(3)!=Core.ORIENT_BOTH)stale++;
  }
  try{core.store(new ByteArrayInputStream(new byte[]{1,2,3}),"bad");throw new AssertionError("bad accepted");}catch(IOException expected){}
  check(dir.list().length==0&&core.all().cardinality()==3,"bad cleanup");
  check(dir.delete(),"scratch cleanup");
  System.out.println("PASS cycles=100 checks="+checks+" stale="+stale);
 }
 public static void main(String[] args){try{probe();System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}
