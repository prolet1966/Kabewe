package app.kabewe.engine;
final class PortraitPan {
    static { System.loadLibrary("kabewe"); }
    private static native float drag(float page,float start,float dx,float dy,int width);
    private static native int offsetAction(float last,float value);
    private float page=.5f, last=Float.NaN, downX, downY, start;
    private boolean tracking;
    float page(){return page;}
    void end(){tracking=false;}
    void reset(){end(); last=Float.NaN; page=.5f;}
    void down(float x,float y){downX=x; downY=y; start=page; tracking=true;}
    boolean offset(float value){
        int action=offsetAction(last,value);
        if(action!=0) last=value;
        if(action!=2) return false;
        end();
        return update(value);
    }
    boolean move(float x,float y,int width){
        return tracking && update(drag(page,start,downX-x,downY-y,width));
    }
    private boolean update(float v){
        if(page==v) return false;
        page=v;
        return true;
    }
}
