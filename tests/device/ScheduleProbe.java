package app.kabewe.engine;
import android.content.*;
import java.io.*;
import java.lang.reflect.Proxy;
import java.util.*;
public final class ScheduleProbe {
 static long checks;
 static void check(boolean b,String message){checks++;if(!b)throw new AssertionError(message);}
 static long period=2700000;
 static void probe()throws Exception {
  for(int n:new int[]{1,2,3,127,128,369,493,502,2051}){
   for(int seed=0;seed<8;seed++){
    BitSet seen=new BitSet();
    int last=-1;
    for(int i=0;i<n*2;i++){
     long ms=i*period;
     int v=Core.pick(n,0,ms,7,period,1,seed,0);
     check(v>=0&&v<n,"bounds");
     if(i<n){check(!seen.get(v),"repeat in shuffle");seen.set(v);}
     int r=Core.pick(n,0,ms,7,period,2,seed,0);
     check(r>=0&&r<n&&(n==1||last!=r),"adjacent random n="+n+" tick="+i);
     check(r==Core.pick(n,0,0,7,period,2,seed,i),"resume");
     last=r;
    }
   }
   for(long t:new long[]{0,1,period-1,period,period+1,86400000L-1,86400000L,7*86400000L,365*86400000L}){
    check(Core.delay(t,7,period)==period-t%period,"deadline");
    check(Core.pick(n,0,t,7,period,0,0,0)==t/period%n,"sleep");
   }
   long time=0;
   for(int j=0;j<n;j++){
    long d=Core.day(time,n);
    check(d>>>32==j,"day");
    time+=d&0xffffffffL;
    check(Core.day(time-1,n)>>>32==j,"boundary");
   }
   check(time==86400000,"day length");
  }
  System.out.println("PASS native timing, day boundaries, resume, shuffle, random checks="+checks);
  Map<String,Object> data=new HashMap<>();
  BitSet ids=new BitSet();
  try(BufferedReader in=new BufferedReader(new FileReader("integrity.csv"))){
   in.readLine();String line;
   while((line=in.readLine())!=null){
    String[] row=line.split(",");
    if(!row[1].equals("true"))continue;
    int i=Integer.parseInt(row[0]);ids.set(i);
    data.put("autoOrient:"+i,row[6]);
   }
  }
  check(ids.cardinality()==493,"fixture count");
  data.put("allV2",Core.encode(ids));data.put("anchor",194);
  data.put("mode",7);data.put("customMs",period);
  SharedPreferences prefs=(SharedPreferences)Proxy.newProxyInstance(ScheduleProbe.class.getClassLoader(),new Class[]{SharedPreferences.class},(o,m,a)->{
   if(m.getName().equals("contains"))return data.containsKey(a[0]);
   if(m.getName().startsWith("get")&&a.length==2)return data.getOrDefault(a[0],a[1]);
   throw new AssertionError("unexpected "+m.getName());
  });
  Core core=new Core(new ContextWrapper(null){
   public File getFilesDir(){return new File(".");}
   public SharedPreferences getSharedPreferences(String n,int mode){return prefs;}
  });
  check(core.order(true).size()==369&&core.order(false).size()==128,"queue sizes");
  for(int j=0;j<1000;j++){
   data.put("start",System.currentTimeMillis()-period*j-5000);
   int l=core.current(true),p=core.current(false);
   check(l==core.current(true),"return from portrait");
   check(core.suits(l,true)&& (p==194||core.suits(p,false)),"orientation");
  }
  data.put("orientFilter",false);core.invalidate();
  check(core.order(true).size()==493&&core.order(false).size()==493,"filter off");
  System.out.println("PASS 1000 orientation cycles, 369/128 -> 493/493, no preference writes, total checks="+checks);
 }
 public static void main(String[] args){
  try{probe();System.exit(0);}catch(Throwable e){e.printStackTrace();System.exit(1);}
 }
}
