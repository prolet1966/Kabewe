package app.kabewe.engine;

import android.content.SharedPreferences;
import android.graphics.*;
import java.util.Arrays;

// Deterministic texture, not a user photo. Render the exact tablet dimensions.
public final class MirrorProbe {
    static void check(boolean ok,String reason) {
        if(!ok)throw new AssertionError(reason);
    }
    static int distance(int a,int b) {
        int diff=0;
        for(int bit=0;bit<24;bit+=8)diff=Math.max(diff,Math.abs(((a>>bit)&255)-((b>>bit)&255)));
        return diff;
    }
    static void run(int iw,int ih,int w,int h,int mode) {
        SharedPreferences prefs=(SharedPreferences)java.lang.reflect.Proxy.newProxyInstance(
                MirrorProbe.class.getClassLoader(),new Class[]{SharedPreferences.class},(o,f,a)->a[1]);
        DisplayFit fit=new DisplayFit(prefs,3,w>h);
        Bitmap src=Bitmap.createBitmap(iw,ih,Bitmap.Config.RGB_565);
        int[] pixels=new int[Math.max(w,iw)], ref=new int[w];
        for(int y=0;y<ih;y++){
            for(int x=0;x<iw;x++){
                pixels[x]=Color.rgb((x/6)%256,(y/6)%256,((x/18+y/18)%2)*180+50);
            }
            src.setPixels(pixels,0,iw,0,y,iw,1);
        }
        Bitmap out=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
        Bitmap control=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
        String preset=mode+",3,100,0,0";
        fit.applyEncoded(preset);
        check(fit.encode().equals(preset),"round trip");
        fit.paint(new Canvas(out),src,w,h);
        fit.applyEncoded(mode+",4,100,0,0");
        check(fit.background==4,"legacy background");
        fit.paint(new Canvas(control),src,w,h);
        float scale=Math.min(w/(float)iw,h/(float)ih);
        int x0=Math.round((w-iw*scale)/2), y0=Math.round((h-ih*scale)/2);
        boolean landscape=w>h;
        int changed=0, inside=0;
        for(int y=0;y<h;y++){
            out.getPixels(pixels,0,w,0,y,w,1);
            control.getPixels(ref,0,w,0,y,w,1);
            for(int x=0;x<w;x++){
                if((pixels[x]>>>24)!=255)throw new AssertionError("transparent hole");
                if(x>=x0&&x<w-x0&&y>=y0&&y<h-y0){
                    inside++;
                    if(pixels[x]!=ref[x])throw new AssertionError("changed source pixel "+x+","+y);
                }else if(distance(pixels[x],ref[x])>12)changed++;
            }
        }
        boolean vert=y0>0;
        int gap=vert?y0:x0;
        if(!landscape){
            check(changed==0,"portrait should not mirror margin, changed="+changed);
            System.out.println("mode="+mode+" viewport="+w+"x"+h+" margin="+gap+" unchanged="+inside+" reflected="+changed+" portrait=blurred");
            src.recycle();out.recycle();control.recycle();
            return;
        }
        check(changed>0,"missing margin");
        int samples=0,near=0,far=0;
        for (int i=8;i<(vert?w:h)-8;i+=17) {
            for(int edge:new int[]{gap,(vert?h:w)-gap}) {
                int sign=edge==gap?-1:1;
                int outer=edge+(sign<0?-1:0);
                int inner=edge+(sign<0?0:-1);
                int border=sign<0?0:(vert?h:w)-1;
                int a=vert?out.getPixel(i,outer):out.getPixel(outer,i);
                int b=vert?out.getPixel(i,inner):out.getPixel(inner,i);
                int c=vert?out.getPixel(i,border):out.getPixel(border,i);
                int d=vert?control.getPixel(i,border):control.getPixel(border,i);
                near+=distance(a,b);far+=distance(c,d);samples++;
            }
        }
        System.out.println("mode="+mode+" viewport="+w+"x"+h+" margin="+gap+" unchanged="+inside+" reflected="+changed+" seamDiff="+near/(float)samples+" outerDiff="+far/(float)samples);
        check(near<samples*12 && far<samples*6,"mirror continuity and fade");
        src.recycle();out.recycle();control.recycle();
    }
    public static void main(String[] args) {
        try{
            run(4096,2341,3840,2512,0);
            run(4096,2341,3840,2512,1);
            run(4096,2522,3840,2512,1);
            run(1170,2048,1256,1920,1);
            System.out.println("PASS landscape mirrored margins, portrait blurred fallback and unmodified foreground");
            System.exit(0);
        }catch(Throwable e){e.printStackTrace();System.exit(1);}
    }
}
