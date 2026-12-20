package app.kabewe.engine;
import java.util.Random;

// Compile the release geometry under a different name to compare all four fields.
public final class Parity {
    public static void main(String[] args) {
        Random rng = new Random(311);
        for (int i=0;i<100000;i++) {
            int iw=1+rng.nextInt(16384), ih=1+rng.nextInt(16384);
            int w=1+rng.nextInt(5000), h=1+rng.nextInt(5000);
            int mode=i%3, zoom=20+rng.nextInt(281), dx=rng.nextInt(201)-100, dy=rng.nextInt(201)-100;
            boolean pan=rng.nextBoolean();
            float page=rng.nextFloat();
            Framing a=new Framing(iw,ih,w,h,mode,zoom,dx,dy,pan,page);
            Reference b=new Reference(iw,ih,w,h,mode,zoom,dx,dy,pan,page);
            if(a.left!=b.left || a.top!=b.top || a.width!=b.width || a.height!=b.height)
                throw new AssertionError("geometry "+i);
        }
        int checks=0;
        for (long wait:new long[]{0,1,15,16,17,249,250,251,500,999,1000,2700000,2592000000L})
        for (int failed=0;failed<=3;failed++)
        for (boolean ok:new boolean[]{false,true})
        for (boolean active:new boolean[]{false,true})
        for (int fps:new int[]{0,1,15,24,30,60,120}) {
            long d=wait;
            int n=failed;
            if(!ok && failed<3) {
                long retry=250L<<n++;
                d=d>0?Math.min(d,retry):retry;
            } else if(ok) {
                n=0;
                if(fps>0) d=d==0?1000/fps:Math.min(d,1000/fps);
            }
            long plan=Walls.deadline(wait,failed,ok,fps,active,0L);
            if((plan&3)!=n || (plan>>>2)!=(active && d>0?Math.max(16,d):0))
                throw new AssertionError("deadline "+checks);
            checks++;
        }
        if ((Walls.deadline(30L,0,true,0,true,40L)>>>2)!=16L
                || (Walls.deadline(2700000L,0,true,0,true,90L)>>>2)!=2699910L
                || (Walls.deadline(0L,0,true,0,true,90L)>>>2)!=0L)
            throw new AssertionError("draw crossing deadline");
        System.out.println("PASS 100000 rectangles and "+checks+" frame deadlines");
    }
}
final class Walls {
    static {System.loadLibrary("kabewe");}
    static native long deadline(long wait,int failed,boolean ok,int fps,boolean active,long spent);
}
