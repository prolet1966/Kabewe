package app.kabewe.engine;

/* JADX INFO: loaded from: classes.dex */
final class Framing {
    final float height;
    final float left;
    final float top;
    final float width;

    /* JADX WARN: Code duplicated, block: B:10:0x001d  */
    Framing(int i, int i2, float f, float f2, int i3, int i4, int i5, int i6, boolean z, float f3) {
        boolean z2 = false;
        float f4 = i;
        float f5 = f / f4;
        float f6 = i2;
        float f7 = f2 / f6;
        float fMin = Math.min(f5, f7);
        float fMax = Math.max(f5, f7);
        if (z && f2 > f && i > i2) {
            z2 = i3 != 1;
        }
        if (i3 == 2) {
            fMin = fMax;
        } else if (z2) {
            fMin = Math.min(fMax, fMin * 1.2f);
        }
        float f8 = (fMin * i4) / 100.0f;
        this.width = f4 * f8;
        this.height = f8 * f6;
        float fMax2 = i5 / 100.0f;
        if (z2 && this.width > f) {
            fMax2 = Math.max(-1.0f, Math.min(1.0f, (fMax2 + 1.0f) - (f3 * 2.0f)));
        }
        this.left = ((f - this.width) + (Math.abs(f - this.width) * fMax2)) / 2.0f;
        this.top = ((f2 - this.height) + ((Math.abs(f2 - this.height) * i6) / 100.0f)) / 2.0f;
    }
}
