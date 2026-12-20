package app.kabewe.engine;
public final class FramingTest {
 public static void main(String[] args){
  int count=0;
  for(int w:new int[]{3840,2512})for(int mode:new int[]{0,1})for(boolean pan:new boolean[]{true,false})for(float pos:new float[]{0f,.5f,1f}){
   for(int i=1;i<=3000;i++){
    int h=w==3840?2512:3840;
    int iw=1024+i,ih=3000;
    Framing f=new Framing(iw,ih,w,h,mode,100,0,0,pan,pos);
    if(w>=h||!pan||mode==1||iw<=ih){
     if(f.left<-.01||f.top<-.01||f.left+f.width>w+.01||f.top+f.height>h+.01)throw new AssertionError();
    }else if(f.width>w*1.201||f.left>.01||f.left+f.width<w-.01)throw new AssertionError();
    count++;
   }
  }
  System.out.println(count+" framing cases passed");
 }
}
