package app.kabewe.engine;

import android.animation.ArgbEvaluator;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Shader;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.os.Process;
import android.os.SystemClock;
import android.service.wallpaper.WallpaperService;
import android.util.Log;
import android.view.GestureDetector;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import java.io.FileDescriptor;
import java.io.PrintWriter;
import java.util.ArrayDeque;
import java.util.Iterator;

public final class Walls extends WallpaperService {
    static { System.loadLibrary("kabewe"); }
    private static native long deadline(long wait, int failures, boolean ok, int fps, boolean active, long spent);
    static final int[][] colors = {new int[]{-15328441, -5020024, -12910, -14672831}, new int[]{-16574667, -16156795, -8394033, -16244424}, new int[]{-7848621, -620455, -9066, -11983814}};

    private static final ThreadLocal<int[]> heights=ThreadLocal.withInitial(()->new int[1206]);
    static void draw(Canvas canvas, int i, Bitmap bitmap, long j) {
        int i2 = i;
        int width = canvas.getWidth();
        int height = canvas.getHeight();
        Paint paint = new Paint(3);
        if (i2 >= 3 && bitmap != null) {
            float f = width;
            float f2 = height;
            float fMax = Math.max(f / bitmap.getWidth(), f2 / bitmap.getHeight());
            float width2 = (f - (bitmap.getWidth() * fMax)) / 2.0f;
            float height2 = (f2 - (bitmap.getHeight() * fMax)) / 2.0f;
            canvas.drawBitmap(bitmap, (Rect) null, new RectF(width2, height2, f - width2, f2 - height2), paint);
            return;
        }
        int[][] iArr = colors;
        if (i2 >= 3) {
            i2 = 0;
        }
        int[] iArr2 = iArr[i2];
        float f3 = height;
        paint.setShader(new LinearGradient(0.0f, 0.0f, 0.0f, f3 * 0.76f, new int[]{iArr2[0], iArr2[1], iArr2[2]}, (float[]) null, Shader.TileMode.CLAMP));
        canvas.drawPaint(paint);
        paint.setShader(null);
        for (int i3 = 1; i3 < 116; i3++) {
            paint.setColor(-1711276033);
            canvas.drawCircle((((i3 * 317) % 997) * width) / 997.0f, ((((i3 * i3) * 47) % 439) * height) / 1000.0f, width * 8.0E-4f, paint);
        }
        float fMin = Math.min(width, height) * 0.105f;
        paint.setColor(587199183);
        float f4 = width;
        float f5 = 0.69f * f4;
        float f6 = f3 * 0.37f;
        canvas.drawCircle(f5, f6, 1.46f * fMin, paint);
        paint.setColor(-4663);
        canvas.drawCircle(f5, f6, fMin, paint);
        int[] profile=heights.get();
        Policy.mountains(profile,j);
        int i4 = 0;
        while (i4 < 6) {
            Path path = new Path();
            path.moveTo(0.0f, f3);
            for (int i5 = 0; i5 <= 1000; i5 += 5) {
                path.lineTo((width * i5) / 1000.0f, (profile[i4*201+i5/5] * height) / 1000.0f);
            }
            path.lineTo(f4, f3);
            path.close();
            i4++;
            paint.setColor(((Integer) new ArgbEvaluator().evaluate(i4 / 6.0f, Integer.valueOf(iArr2[1]), Integer.valueOf(iArr2[3]))).intValue());
            canvas.drawPath(path, paint);
        }
    }

    final class Player extends WallpaperService.Engine implements SharedPreferences.OnSharedPreferenceChangeListener {
        long begin;
        final Core core;
        final PortraitPan scroll = new PortraitPan();
        final Runnable frame;
        int generation;
        final GestureDetector gesture;
        Bitmap image;
        Bitmap last;
        int lastSlot;
        final Handler main;
        final BroadcastReceiver power;
        boolean ready;
        final ArrayDeque<String> recent;
        int recorded;
        int surfaceFailures;
        boolean shown;
        int slot;

        Player() {
            super();
            this.lastSlot = -1;
            this.main = new Handler(Looper.getMainLooper());
            this.core = new Core(Walls.this);
            this.recent = new ArrayDeque<>();
            this.slot = -1;
            this.frame = this::render;
            this.gesture = new GestureDetector(Walls.this, new WallpaperGestures());
            this.power = new PowerModeReceiver();
            this.recorded = -1;
        }

        @Override
        protected void dump(String str, FileDescriptor fileDescriptor, PrintWriter printWriter, String[] strArr) {
            super.dump(str, fileDescriptor, printWriter, strArr);
            synchronized (this.recent) {
                Iterator<String> it = this.recent.iterator();
                while (it.hasNext()) {
                    printWriter.println(str + it.next());
                }
            }
        }

        @Override
        public void onCreate(SurfaceHolder surfaceHolder) {
            super.onCreate(surfaceHolder);
            Walls.this.registerReceiver(this.power, new IntentFilter("android.os.action.POWER_SAVE_MODE_CHANGED"));
            this.core.p.registerOnSharedPreferenceChangeListener(this);
            setOffsetNotificationsEnabled(pan());
            setTouchEventsEnabled(true);
        }

        class WallpaperGestures extends GestureDetector.SimpleOnGestureListener {
            WallpaperGestures() {
            }

            @Override
            public boolean onDown(MotionEvent motionEvent) {
                return true;
            }

            @Override
            public boolean onDoubleTap(MotionEvent motionEvent) {
                if (Player.this.core.p.getBoolean("tap", false)) {
                    Player.this.core.step(1, !Player.this.portrait());
                }
                return true;
            }
        }

        @Override
        public void onSharedPreferenceChanged(SharedPreferences sharedPreferences, String str) {
            if ("portraitPan".equals(str)) {
                setOffsetNotificationsEnabled(pan());
                scroll.reset();
            }
            this.core.invalidate();
            this.last = null;
            reset();
        }

        boolean pan() {
            return this.core.p.getBoolean("portraitPan", false);
        }

        boolean portrait() {
            return Walls.this.getResources().getConfiguration().orientation == 1;
        }

        void redrawPan() {
            if (this.shown && this.ready && this.image != null && this.image.getWidth() > this.image.getHeight() && portrait()) {
                this.main.removeCallbacks(this.frame);
                this.main.post(this.frame);
            }
        }

        @Override
        public void onOffsetsChanged(float f, float f2, float f3, float f4, int i, int i2) {
            if (pan() && portrait() && scroll.offset(f)) redrawPan();
        }

        @Override
        public void onTouchEvent(MotionEvent event) {
            gesture.onTouchEvent(event);
            if (!pan() || !portrait() || event.getPointerCount() != 1) {
                scroll.end();
                return;
            }
            switch (event.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    scroll.down(event.getX(), event.getY());
                    break;
                case MotionEvent.ACTION_MOVE:
                    if (scroll.move(event.getX(), event.getY(), getSurfaceHolder().getSurfaceFrame().width())) {
                        redrawPan();
                    }
                    break;
                default:
                    scroll.end();
            }
        }

        @Override
        public void onVisibilityChanged(boolean z) {
            this.shown = z;
            if (!z) scroll.end();
            reset();
            if (z || !this.core.p.getBoolean("trim", false)) {
                return;
            }
            Core.cache.evictAll();
        }

        class PowerModeReceiver extends BroadcastReceiver {
            PowerModeReceiver() {
            }

            @Override
            public void onReceive(Context context, Intent intent) {
                Player.this.reset();
            }
        }

        int fps() {
            return Policy.fps(core.p.getInt("fps",12),core.p.getBoolean("savePower",true),
                    ((PowerManager) Walls.this.getSystemService("power")).isPowerSaveMode());
        }

        @Override
        public void onSurfaceChanged(SurfaceHolder surfaceHolder, int i, int i2, int i3) {
            scroll.reset();
            this.ready = true;
            reset();
        }

        @Override
        public void onSurfaceDestroyed(SurfaceHolder surfaceHolder) {
            this.ready = false;
            reset();
            super.onSurfaceDestroyed(surfaceHolder);
        }

        @Override
        public void onDestroy() {
            Walls.this.unregisterReceiver(this.power);
            this.ready = false;
            reset();
            this.core.p.unregisterOnSharedPreferenceChangeListener(this);
            super.onDestroy();
        }

        void reset() {
            surfaceFailures = 0;
            if (!this.shown || !this.ready) {
                this.last = null;
            }
            this.generation++;
            this.slot = -1;
            this.image = null;
            this.main.removeCallbacks(this.frame);
            if (this.ready && this.shown) {
                this.main.post(this.frame);
            }
        }

        void render() {
            if (!this.ready || !this.shown) {
                return;
            }
            final boolean landscape = !portrait();
            long started = SystemClock.elapsedRealtime();
            long schedule = core.schedule(landscape, System.currentTimeMillis());
            final int iCurrent = (int)(schedule >>> 32);
            int action=Policy.frame(ready,shown,slot,iCurrent,lastSlot,last!=null);
            if (action==0) return;
            if (action!=1) {
                surfaceFailures = 0;
                this.slot = iCurrent;
                this.image = null;
                this.begin = SystemClock.elapsedRealtime();
                if (action==2) {
                    this.image = this.last;
                } else if (action==3) {
                    int i = this.generation + 1;
                    this.generation = i;
                    Core.IO.execute(() -> this.decodeInBackground(iCurrent, i));
                    return;
                }
            }
            SurfaceHolder holder = getSurfaceHolder();
            boolean frameOk = false;
            try {
                Canvas canvas = holder.lockHardwareCanvas();
                if (canvas != null) {
                    try {
                        if (iCurrent < 3 || image == null) {
                            Walls.draw(canvas, iCurrent, image, fps() == 0 ? 0L : SystemClock.uptimeMillis());
                        } else {
                            new DisplayFit(core.p, iCurrent, landscape).paint(canvas, image,
                                    canvas.getWidth(), canvas.getHeight(), scroll.page());
                        }
                    } finally {
                        holder.unlockCanvasAndPost(canvas);
                    }
                    frameOk = true;
                }
            } catch (RuntimeException failure) {
                Log.w("Kabewe", "Wallpaper frame failed: " + failure.getClass().getSimpleName());
            }

            if (iCurrent >= 3 && (recorded != generation || !frameOk || surfaceFailures > 0)) {
                synchronized (recent) {
                    recorded = generation;
                    if (recent.size() >= 600) recent.removeFirst();
                    long now = SystemClock.elapsedRealtime();
                    recent.addLast("KabePerf t=" + now + " slot=" + iCurrent
                            + " size=" + core.order(landscape).size()
                            + " ok=" + (frameOk && image != null)
                            + " ms=" + (now - begin) + " cpu=" + Process.getElapsedCpuTime()
                            + " mode=" + core.mode() + " seq=" + core.sequence()
                            + " frameOk=" + frameOk + " retry=" + surfaceFailures);
                }
            }
            long periodLeft = schedule & 0xffffffffL;
            long plan = Walls.deadline(periodLeft, surfaceFailures, frameOk,
                    frameOk && iCurrent < 3 ? fps() : 0, ready && shown, SystemClock.elapsedRealtime()-started);
            surfaceFailures = (int)(plan & 3);
            long wait = plan >>> 2;
            if (wait > 0) main.postDelayed(frame, wait);
        }

        void showDecodedBitmap(int i, int i2, Bitmap bitmap) {
            if (i == this.generation) {
                this.lastSlot = i2;
                this.last = bitmap;
                this.image = bitmap;
                render();
            }
        }

        void decodeInBackground(int i, int i2) {
            final Bitmap decodedBitmap = this.core.read(i, this.core.p.getInt("quality", 0));
            this.main.post(() -> this.showDecodedBitmap(i2, i, decodedBitmap));
        }
    }

    @Override
    public WallpaperService.Engine onCreateEngine() {
        return new Player();
    }
}
