package app.kabewe.engine;

import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Rect;
import android.graphics.drawable.Drawable;

final class Icons extends Drawable {
    private final Paint paint = new Paint(1);
    private final Path path = new Path();

    enum Glyph {
        brandStar,
        gallery,
        batches,
        settings,
        shield,
        search,
        close,
        check,
        multiSelect,
        folderLock,
        refresh,
        history,
        activity,
        palette,
        externalLink,
        eye,
        chevronDown,
        chevronUp
    }

    Icons(Glyph glyph, int i) {
        this.paint.setColor(i);
        this.paint.setStrokeWidth(1.9f);
        this.paint.setStrokeCap(Paint.Cap.ROUND);
        this.paint.setStrokeJoin(Paint.Join.ROUND);
        this.paint.setStyle(Paint.Style.STROKE);
        switch (glyph) {
            case brandStar:
                this.paint.setStyle(Paint.Style.FILL);
                star(10.0f, 13.0f, 10.0f);
                star(19.0f, 5.0f, 4.0f);
                break;
            case gallery:
                this.path.addRoundRect(2.0f, 3.0f, 22.0f, 21.0f, 4.0f, 4.0f, Path.Direction.CW);
                circle(15.8f, 8.5f, 1.6f);
                line(3.0f, 17.0f, 9.0f, 11.0f, 15.0f, 17.0f, 18.0f, 14.0f, 22.0f, 18.0f);
                break;
            case batches:
                line(2.0f, 7.0f, 12.0f, 2.0f, 22.0f, 7.0f, 12.0f, 12.0f, 2.0f, 7.0f);
                line(2.0f, 12.0f, 12.0f, 17.0f, 22.0f, 12.0f);
                line(2.0f, 17.0f, 12.0f, 22.0f, 22.0f, 17.0f);
                break;
            case settings:
                circle(12.0f, 12.0f, 3.3f);
                for (int i2 = 0; i2 < 32; i2++) {
                    double d = ((((double) i2) + 0.5d) * 3.141592653589793d) / 16.0d;
                    int i3 = i2 % 4;
                    float f = (i3 == 1 || i3 == 2) ? 10.5f : 8.0f;
                    float fCos = (((float) Math.cos(d)) * f) + 12.0f;
                    float fSin = (f * ((float) Math.sin(d))) + 12.0f;
                    Path path = this.path;
                    if (i2 == 0) {
                        path.moveTo(fCos, fSin);
                    } else {
                        path.lineTo(fCos, fSin);
                    }
                }
                this.path.close();
                break;
            case shield:
                line(12.0f, 2.0f, 21.0f, 6.0f, 21.0f, 11.0f);
                this.path.quadTo(21.0f, 18.0f, 12.0f, 22.0f);
                this.path.quadTo(3.0f, 18.0f, 3.0f, 11.0f);
                this.path.lineTo(3.0f, 6.0f);
                this.path.close();
                line(8.0f, 12.0f, 11.0f, 15.0f, 16.0f, 9.0f);
                break;
            case search:
                circle(10.5f, 10.5f, 7.5f);
                line(16.0f, 16.0f, 21.0f, 21.0f);
                break;
            case close:
                line(6.0f, 6.0f, 18.0f, 18.0f);
                line(6.0f, 18.0f, 18.0f, 6.0f);
                break;
            case check:
                line(4.0f, 12.0f, 10.0f, 18.0f, 20.0f, 6.0f);
                break;
            case multiSelect:
                this.path.addRoundRect(3.0f, 3.0f, 21.0f, 21.0f, 5.0f, 5.0f, Path.Direction.CW);
                line(7.0f, 12.0f, 11.0f, 16.0f, 17.0f, 9.0f);
                break;
            case folderLock:
                line(10.0f, 20.0f, 4.0f, 20.0f, 2.0f, 18.0f, 2.0f, 5.0f, 4.0f, 3.0f, 9.0f, 3.0f, 12.0f, 6.0f, 20.0f, 6.0f, 22.0f, 8.0f, 22.0f, 10.0f);
                this.path.addRoundRect(13.0f, 14.0f, 22.0f, 21.0f, 2.0f, 2.0f, Path.Direction.CW);
                this.path.addArc(15.0f, 9.0f, 20.0f, 18.0f, 180.0f, 180.0f);
                break;
            case refresh:
                this.path.addArc(3.0f, 3.0f, 21.0f, 21.0f, 10.0f, 300.0f);
                line(21.0f, 2.0f, 21.0f, 8.0f, 15.0f, 8.0f);
                break;
            case history:
                this.path.addArc(3.0f, 3.0f, 21.0f, 21.0f, 215.0f, 304.0f);
                line(2.0f, 3.0f, 2.0f, 9.0f, 8.0f, 9.0f);
                line(12.0f, 7.0f, 12.0f, 12.0f, 16.0f, 15.0f);
                break;
            case activity:
                line(1.0f, 13.0f, 6.0f, 13.0f, 10.0f, 3.0f, 14.0f, 21.0f, 18.0f, 11.0f, 23.0f, 11.0f);
                break;
            case palette:
                this.path.moveTo(12.0f, 22.0f);
                this.path.cubicTo(-2.0f, 22.0f, -1.0f, 2.0f, 12.0f, 2.0f);
                this.path.cubicTo(24.0f, 2.0f, 26.0f, 15.0f, 17.0f, 15.0f);
                this.path.cubicTo(10.0f, 14.0f, 19.0f, 22.0f, 12.0f, 22.0f);
                circle(7.0f, 11.0f, 1.0f);
                circle(11.0f, 7.0f, 1.0f);
                circle(16.0f, 8.0f, 1.0f);
                break;
            case externalLink:
                line(10.0f, 4.0f, 3.0f, 4.0f, 3.0f, 21.0f, 20.0f, 21.0f, 20.0f, 14.0f);
                line(10.0f, 14.0f, 21.0f, 3.0f, 14.0f, 3.0f);
                line(21.0f, 3.0f, 21.0f, 10.0f);
                break;
            case eye:
                this.path.moveTo(1.0f, 12.0f);
                this.path.quadTo(12.0f, -3.0f, 23.0f, 12.0f);
                this.path.quadTo(12.0f, 27.0f, 1.0f, 12.0f);
                circle(12.0f, 12.0f, 3.0f);
                break;
            case chevronDown:
                line(5.0f, 9.0f, 12.0f, 16.0f, 19.0f, 9.0f);
                break;
            case chevronUp:
                line(5.0f, 15.0f, 12.0f, 8.0f, 19.0f, 15.0f);
                break;
        }
    }

    private void line(float... fArr) {
        this.path.moveTo(fArr[0], fArr[1]);
        for (int i = 2; i < fArr.length; i += 2) {
            this.path.lineTo(fArr[i], fArr[i + 1]);
        }
    }

    private void circle(float f, float f2, float f3) {
        this.path.addCircle(f, f2, f3, Path.Direction.CW);
    }

    private void star(float f, float f2, float f3) {
        float f4 = f2 - f3;
        this.path.moveTo(f, f4);
        float f5 = 0.16f * f3;
        float f6 = f + f5;
        float f7 = f2 - f5;
        this.path.quadTo(f6, f7, f + f3, f2);
        float f8 = f2 + f5;
        this.path.quadTo(f6, f8, f, f2 + f3);
        float f9 = f - f5;
        this.path.quadTo(f9, f8, f - f3, f2);
        this.path.quadTo(f9, f7, f, f4);
        this.path.close();
    }

    @Override
    public void draw(Canvas canvas) {
        Rect bounds = getBounds();
        canvas.save();
        canvas.translate(bounds.left, bounds.top);
        canvas.scale(bounds.width() / 24.0f, bounds.height() / 24.0f);
        canvas.drawPath(this.path, this.paint);
        canvas.restore();
    }

    @Override
    public void setAlpha(int i) {
        this.paint.setAlpha(i);
        invalidateSelf();
    }

    @Override
    public void setColorFilter(ColorFilter colorFilter) {
        this.paint.setColorFilter(colorFilter);
        invalidateSelf();
    }

    @Override
    public int getOpacity() {
        return -3;
    }
}
