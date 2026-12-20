package app.kabewe.engine;
final class Framing {
    static { System.loadLibrary("kabewe"); }
    final float left, top, width, height;
    private static native long pair(int iw,int ih,float w,float h,int mode,int zoom,int dx,int dy,boolean pan,float page,boolean size);
    Framing(int iw,int ih,float w,float h,int mode,int zoom,int dx,int dy,boolean pan,float page) {
        long pos=pair(iw,ih,w,h,mode,zoom,dx,dy,pan,page,false);
        long size=pair(iw,ih,w,h,mode,zoom,dx,dy,pan,page,true);
        left=Float.intBitsToFloat((int)(pos>>>32));
        top=Float.intBitsToFloat((int)pos);
        width=Float.intBitsToFloat((int)(size>>>32));
        height=Float.intBitsToFloat((int)size);
    }
}
