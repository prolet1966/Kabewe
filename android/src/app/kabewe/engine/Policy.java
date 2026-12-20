package app.kabewe.engine;

import java.util.ArrayList;
import java.util.BitSet;

// Android storage adapters. Native calls only borrow private, per-call arrays.
final class Policy {
    static { System.loadLibrary("kabewe"); }
    static native int readPlan(int attempt,boolean transientFailure,boolean cancelled);
    static native int chunk(int remaining,int count,long elapsedNs);
    static native long period(int rate);
    static native boolean collect(boolean valid,boolean stopped,int added,int reused,int failed,int target);
    static native int frame(boolean ready,boolean visible,int current,int next,int last,boolean cached);
    static native int fps(int preferred,boolean pause,boolean saving);
    private static native boolean testBytes(byte[] value,int rule);
    static final int ROUTED=0, RELAY_URL=1, REFERER=2, REDIRECT=3, DESTINATION=4, RECONNECT=5, TAG=6, IMAGE=7;
    static boolean matches(String text,int rule){
        return text!=null && testBytes(text.getBytes(java.nio.charset.StandardCharsets.UTF_8),rule);
    }
    static native long body(long remaining,long read);
    static native int source(int index,int count);
    static native int periodIndex(int provider,int index);
    static native boolean replaceResults(int requestedPage,int count);
    static native boolean allSelected(int selected,int total);
    static native long grid(int width,boolean wide,int total,int limit,int page);
    static native long fit(int mode,int bg,int zoom,int x,int y);
    static native int tone(int a,int b,int c,int d);
    static void blur(int[] pixels) {
        if(transform(pixels,6,0,0,0)!=0) throw new IllegalArgumentException("blur");
    }
    static void mountains(int[] buffer,long time) {
        if(transform(buffer,7,(int)((time/130L)&65535),0,0)!=0) throw new IllegalArgumentException("scene");
    }
    static native int preset(int index);
    private static final int N = 2051;
    private static native int transform(int[] data,int op,int count,int flags,int anchor);
    static native int classify(int width,int height);
    static native long schedule(int count,int anchor,long elapsed,long local,int mode,
            long custom,int sequence,long seed,long position);
    static native long step(long pos,long elapsed,int mode,long custom,int delta);
    static native boolean accept(int slot,long bytes,long free);
    private static void flags(int[] data,BitSet bits,int flag) {
        if(bits==null) return;
        for(int i=bits.nextSetBit(0);i>=0 && i<N;i=bits.nextSetBit(i+1)) data[i]|=flag;
    }
    private static ArrayList<Integer> result(int[] data,int op,int count,int opts,int anchor) {
        int size=transform(data,op,count,opts,anchor);
        if(size<0 || size>N) throw new IllegalStateException("Invalid queue");
        ArrayList<Integer> ids=new ArrayList<>(size);
        for(int i=0;i<size;i++) ids.add(data[N+i]);
        return ids;
    }
    static ArrayList<Integer> queue(BitSet all,BitSet stars,BitSet album,String custom,boolean only,boolean customOnly) {
        int[] a=new int[2*N];
        flags(a,all,1); flags(a,stars,2); flags(a,album,4);
        int n=0;
        if(custom!=null) for(String value:custom.split(",")) {
            if(n==N) break;
            try {a[N+n]=Integer.parseInt(value);n++;} catch(NumberFormatException ignored){}
        }
        return result(a,customOnly?1:0,n,(custom!=null?1:0)|(only?2:0),0);
    }
    static ArrayList<Integer> oriented(ArrayList<Integer> ids,java.util.function.IntUnaryOperator orientation,boolean landscape,int anchor) {
        int[] a=new int[2*N];
        int n=0;
        for(int id:ids) {
            int o=orientation.applyAsInt(id);
            a[id]=o==1?16:o==2?32:0;
            a[N+n++]=id;
        }
        return result(a,2,n,landscape?1:0,anchor);
    }
    static BitSet visible(BitSet all,BitSet stars,BitSet album,boolean adding) {
        int[] data=new int[2*N];
        flags(data,all,1);
        flags(data,stars,2);
        flags(data,album,4);
        int filters=(stars==null?0:1)|(album==null?0:2)|(adding?4:0);
        BitSet out=new BitSet();
        for(int slot:result(data,8,0,filters,0)) out.set(slot);
        return out;
    }
    static BitSet membership(BitSet all,BitSet members,BitSet change,boolean add) {
        int[] a=new int[2*N];
        flags(a,all,1); flags(a,members,4); flags(a,change,8);
        BitSet out=new BitSet();
        for(int id:result(a,members==null?5:add?3:4,0,0,0)) out.set(id);
        return out;
    }
}
