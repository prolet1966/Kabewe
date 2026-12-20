package app.kabewe.engine;

public final class PanTest {
    private static void near(float a, float b) {
        if (!(Math.abs(a-b)<.01f)) throw new AssertionError(a+" != "+b);
    }
    private static Framing frame(int mode, boolean enabled, float page) {
        return new Framing(3840, 2160, 2512, 3840, mode, 100, 0, 0, enabled, page);
    }
    public static void main(String[] args) {
        PortraitPan p = new PortraitPan();
        p.offset(1); p.offset(1); near(p.page(), .5f);
        p.down(2000,1000);
        p.move(1990,1000,2512); p.move(1700,1500,2512); near(p.page(),.5f);
        p.move(744,1000,2512); near(p.page(),1);
        p.offset(1); near(p.page(),1);
        p.offset(.25f); p.move(0,1000,2512); near(p.page(),.25f);
        p.down(1000,1000); p.move(1628,1000,2512); near(p.page(),0);
        p.end(); p.move(0,1000,2512); near(p.page(),0);
        p.reset(); p.offset(Float.NaN); p.offset(-1); p.offset(2); near(p.page(),.5f);
        p.down(20,50); p.move(100,50,0); near(p.page(),.5f);
        for(int mode : new int[]{0,2}) {
            Framing a=frame(mode,true,0), b=frame(mode,true,1);
            near(a.left,0); near(b.left+b.width,2512);
            near(frame(mode,true,.5f).left,b.left/2);
            if (b.left >= 0) throw new AssertionError();
            near(frame(mode,false,0).left,frame(mode,false,1).left);
        }
        near(frame(1,true,0).left,frame(1,true,1).left);
        System.out.println("PASS constant offset, touch, launcher takeover, next swipe, reset, framing");
    }
}
