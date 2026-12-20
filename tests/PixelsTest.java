package app.kabewe.engine;
import java.util.Random;

public class PixelsTest {
    public static void main(String[] args) {
        Random rng=new Random(30012);
        for(int i=0;i<100;i++){
            int[] pixels=new int[2048];
            for(int j=0;j<1024;j++) pixels[j]=rng.nextInt();
            int[] a=pixels.clone(),b=new int[1024];
            Policy.blur(pixels);
            for(int pass=0;pass<6;pass++){
                for(int j=0;j<1024;j++){
                    int color=0xff000000;
                    for(int c=0;c<=16;c+=8){
                        int sum=0;
                        for(int k=-3;k<=3;k++){
                            int p=pass%2==0?j/32*32+Math.max(0,Math.min(31,j%32+k))
                                :Math.max(0,Math.min(31,j/32+k))*32+j%32;
                            sum+=a[p]>>>c&255;
                        }
                        color|=(sum/7)<<c;
                    }
                    b[j]=color;
                }
                int[] temp=a;a=b;b=temp;
            }
            for(int j=0;j<1024;j++) if(a[j]!=pixels[j]) throw new AssertionError("blur");
        }
        if (Policy.tone(0,0,0,0)!=0xff181c24) throw new AssertionError("tone");
        if (Policy.fit(-1,5,500,-200,102)!=0x0003fa00c8L) throw new AssertionError("fit");
        for(int n=0;n<=2051;n++) for(int limit:new int[]{12,24,30,48}){
            long grid=Policy.grid(1920,true,n,limit,9999);
            if((grid>>>48)!=6 || ((grid>>>32)&65535)!=limit || (grid&65535)!=Math.max(0,(n-1)/limit))
                throw new AssertionError("grid");
        }
        System.out.println("PASS 102400 blur pixels, 8208 grid layouts, tone and fit");
    }
}
