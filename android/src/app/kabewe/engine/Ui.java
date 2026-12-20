package app.kabewe.engine;

import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.LinearGradient;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.InsetDrawable;
import android.graphics.drawable.RippleDrawable;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.TextView;

final class Ui {
    Ui() {
    }

    static int dp(Context context, int i) {
        return Math.round(i * context.getResources().getDisplayMetrics().density);
    }

    private static abstract class Painted extends Drawable {
        final Paint paint;

        Painted() {
            this.paint = new Paint(1);
        }

        @Override
        public int getOpacity() {
            return -3;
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
    }

    static final class DotGridDrawable extends Painted {
        final float density;
        float[] dots;
        Shader lower;
        final Theme t;
        Shader upper;

        DotGridDrawable(Theme theme, float f) {
            super();
            this.t = theme;
            this.density = f;
        }

        @Override
        protected void onBoundsChange(Rect rect) {
            if (rect.isEmpty()) {
                return;
            }
            float fMax = Math.max(rect.width(), rect.height()) * 0.57f;
            this.upper = new RadialGradient(rect.right, rect.top, fMax, this.t.ambient1, 0, Shader.TileMode.CLAMP);
            this.lower = new RadialGradient(rect.left, rect.bottom, fMax * 0.81f, this.t.ambient2, 0, Shader.TileMode.CLAMP);
            float f = this.density * 18.0f;
            int iCeil = (int) Math.ceil(rect.width() / f);
            int iCeil2 = (int) Math.ceil(rect.height() / f);
            this.dots = new float[iCeil * 2 * iCeil2];
            int i = 0;
            for (int i2 = 0; i2 < iCeil2; i2++) {
                int i3 = 0;
                while (i3 < iCeil) {
                    int i4 = i + 1;
                    this.dots[i] = rect.left + ((i3 + 0.5f) * f);
                    this.dots[i4] = rect.top + ((i2 + 0.5f) * f);
                    i3++;
                    i = i4 + 1;
                }
            }
        }

        @Override
        public void draw(Canvas canvas) {
            if (this.dots == null) {
                return;
            }
            canvas.drawColor(this.t.bgCanvas);
            this.paint.setColor(-1);
            this.paint.setShader(this.upper);
            canvas.drawRect(getBounds(), this.paint);
            this.paint.setShader(this.lower);
            canvas.drawRect(getBounds(), this.paint);
            this.paint.setShader(null);
            this.paint.setColor(this.t.dotColor);
            this.paint.setStrokeWidth(this.density * 1.55f);
            this.paint.setStrokeCap(Paint.Cap.ROUND);
            canvas.drawPoints(this.dots, this.paint);
        }
    }

    static Drawable dotGrid(Context context, Theme theme) {
        return new DotGridDrawable(theme, context.getResources().getDisplayMetrics().density);
    }

    static final class SkewGradientDrawable extends Painted {
        final int end;
        Shader gradient;
        final Path path;
        final int radius;
        final float slope;
        final int start;
        final int stroke;
        final int width;

        SkewGradientDrawable(int i, int i2, int i3, float f, int i4, int i5) {
            super();
            this.path = new Path();
            this.start = i;
            this.end = i2;
            this.radius = i3;
            this.stroke = i4;
            this.width = i5;
            this.slope = (float) Math.tan(Math.toRadians(f));
        }

        @Override
        protected void onBoundsChange(Rect rect) {
            if (rect.isEmpty()) {
                return;
            }
            RectF rectF = new RectF(rect);
            float fMin = Math.min(rect.width() * 0.14f, (Math.abs(this.slope) * rect.height()) / 2.0f);
            rectF.inset((this.width / 2.0f) + fMin, this.width / 2.0f);
            this.path.reset();
            this.path.addRoundRect(rectF, this.radius, this.radius, Path.Direction.CW);
            if (this.slope != 0.0f) {
                Matrix matrix = new Matrix();
                matrix.setSkew(Math.copySign((fMin * 2.0f) / rect.height(), this.slope), 0.0f, rectF.centerX(), rectF.centerY());
                this.path.transform(matrix);
            }
            this.gradient = this.start == this.end ? null : new LinearGradient(rect.left, rect.top, rect.right, rect.bottom, this.start, this.end, Shader.TileMode.CLAMP);
        }

        @Override
        public void draw(Canvas canvas) {
            this.paint.setStyle(Paint.Style.FILL);
            this.paint.setShader(this.gradient);
            this.paint.setColor(this.gradient == null ? this.start : -1);
            canvas.drawPath(this.path, this.paint);
            if (this.width > 0) {
                this.paint.setStyle(Paint.Style.STROKE);
                this.paint.setShader(null);
                this.paint.setStrokeWidth(this.width);
                this.paint.setColor(this.stroke);
                canvas.drawPath(this.path, this.paint);
            }
        }
    }

    static GradientDrawable round(int i, int i2, int i3, int i4) {
        GradientDrawable gradientDrawable = new GradientDrawable();
        gradientDrawable.setColor(i);
        gradientDrawable.setCornerRadius(i2);
        if (i4 > 0) {
            gradientDrawable.setStroke(i4, i3);
        }
        return gradientDrawable;
    }

    static Drawable ripple(Theme theme, Drawable drawable) {
        return new RippleDrawable(ColorStateList.valueOf(theme.accentSoft), drawable, null);
    }

    static Drawable surface(Home home, boolean z) {
        Theme theme = home.skin;
        return round(theme.bgSurface, home.dp(theme.cardRadiusDp), z ? theme.accentStart : theme.border, home.dp(z ? 2 : 1));
    }

    static Drawable action(Home home, boolean z, int i) {
        Theme theme = home.skin;
        int iDp = home.dp(theme.skewDeg == 0.0f ? 32 : 11);
        int i2 = z ? theme.accentStart : i;
        if (z) {
            i = theme.accentEnd;
        }
        return ripple(theme, new SkewGradientDrawable(i2, i, iDp, theme.skewDeg, 0, 0));
    }

    static TextView text(Context context, String str, float f, int i, boolean z) {
        TextView textView = new TextView(context);
        textView.setText(str);
        textView.setTextSize(f);
        textView.setTextColor(i);
        if (z) {
            textView.setTypeface(Typeface.DEFAULT_BOLD);
        }
        textView.setIncludeFontPadding(false);
        textView.setLineSpacing(0.0f, 1.08f);
        return textView;
    }

    static TextView mono(Home home, String str, int i, int i2) {
        TextView textViewText = text(home, str, i, i2, false);
        textViewText.setTypeface(Typeface.MONOSPACE);
        return textViewText;
    }

    static void icon(TextView textView, Icons.Glyph glyph, int i, int i2, boolean z) {
        Icons icons = new Icons(glyph, i);
        int iDp = dp(textView.getContext(), i2);
        int iDp2 = 0;
        icons.setBounds(0, 0, iDp, iDp);
        Drawable drawable = z ? null : icons;
        if (!z) {
            icons = null;
        }
        textView.setCompoundDrawablesRelative(drawable, icons, null, null);
        if (textView.length() != 0) {
            iDp2 = dp(textView.getContext(), z ? 5 : 7);
        }
        textView.setCompoundDrawablePadding(iDp2);
        if (!z && textView.length() == 0) {
            textView.addOnLayoutChangeListener((clickedView, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8) -> Ui.iconAction0(iDp, textView, clickedView, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8));
        }
    }

    static void iconAction0(int i, TextView textView, View view, int i2, int i3, int i4, int i5, int i6, int i7, int i8, int i9) {
        int iMax = Math.max(0, ((i4 - i2) - i) / 2);
        if (textView.getPaddingLeft() != iMax) {
            textView.setPadding(iMax, 0, iMax, 0);
        }
    }

    static TextView kicker(Home home, String str) {
        TextView textViewMono = mono(home, str, 10, home.skin.ink);
        textViewMono.setLetterSpacing(0.085f);
        textViewMono.setGravity(16);
        SkewGradientDrawable skewGradientDrawable = new SkewGradientDrawable(home.skin.accentStart, home.skin.accentEnd, home.dp(1), -12.0f, 0, 0);
        skewGradientDrawable.setBounds(0, 0, home.dp(5), home.dp(12));
        textViewMono.setCompoundDrawables(skewGradientDrawable, null, null, null);
        textViewMono.setCompoundDrawablePadding(home.dp(7));
        return textViewMono;
    }

    static LinearLayout heading(Home home, String str, String str2) {
        LinearLayout linearLayoutColumn = column(home);
        linearLayoutColumn.addView(kicker(home, str));
        TextView textViewText = text(home, str2, 22.0f, home.skin.textPrimary, true);
        textViewText.setPadding(0, home.dp(3), 0, 0);
        linearLayoutColumn.addView(textViewText);
        return linearLayoutColumn;
    }

    static void interactive(View view) {
        view.setMinimumHeight(dp(view.getContext(), 48));
        if (view instanceof TextView) {
            ((TextView) view).setMinHeight(dp(view.getContext(), 48));
        }
        view.setClickable(true);
        view.setFocusable(true);
    }

    private static TextView control(Home home, String str) {
        TextView textViewText = text(home, str, 14.0f, home.skin.textPrimary, true);
        textViewText.setGravity(17);
        textViewText.setPadding(home.dp(14), home.dp(7), home.dp(14), home.dp(7));
        interactive(textViewText);
        return textViewText;
    }

    static TextView primaryButton(Home home, String str) {
        TextView textViewControl = control(home, str);
        textViewControl.setTextColor(home.skin.accentOn);
        textViewControl.setBackground(action(home, true, 0));
        if (!home.skin.isDark) {
            textViewControl.setShadowLayer(home.dp(2), 0.0f, home.dp(1), 1426070858);
        }
        return textViewControl;
    }

    static TextView tonalButton(Home home, String str) {
        TextView textViewControl = control(home, str);
        textViewControl.setBackground(action(home, false, home.skin.bgSurface2));
        textViewControl.setTextColor(home.skin.ink);
        return textViewControl;
    }

    static TextView ghostButton(Home home, String str) {
        TextView textViewControl = control(home, str);
        textViewControl.setBackground(ripple(home.skin, round(0, home.dp(14), 0, 0)));
        textViewControl.setTextColor(home.skin.ink);
        return textViewControl;
    }

    static TextView button(Home home, String str, boolean z) {
        return z ? primaryButton(home, str) : tonalButton(home, str);
    }

    static TextView chip(Home home, String str, boolean z) {
        TextView textViewControl = control(home, str);
        textViewControl.setTextSize(13.0f);
        styleChip(home, textViewControl, z);
        return textViewControl;
    }

    static void styleChip(Home home, TextView textView, boolean z) {
        textView.setSelected(z);
        Theme theme = home.skin;
        textView.setTextColor(z ? theme.accentOn : theme.textSecondary);
        textView.setBackground(new InsetDrawable(action(home, z, home.skin.bgSurface), 0, home.dp(5), 0, home.dp(5)));
        int i = home.getResources().getConfiguration().screenWidthDp < 410 ? 9 : 16;
        textView.setPadding(home.dp(i), 0, home.dp(i), 0);
        textView.setMinWidth(home.dp(50));
    }

    static TextView statusPill(Home home, String str, int i, int i2) {
        TextView textViewText = text(home, str, 12.0f, i, true);
        textViewText.setGravity(17);
        textViewText.setPadding(home.dp(10), home.dp(5), home.dp(10), home.dp(5));
        textViewText.setBackground(round(i2, home.dp(20), 0, 0));
        return textViewText;
    }

    static LinearLayout column(Context context) {
        LinearLayout linearLayout = new LinearLayout(context);
        linearLayout.setOrientation(1);
        return linearLayout;
    }

    static LinearLayout card(Home home) {
        LinearLayout linearLayoutColumn = column(home);
        linearLayoutColumn.setBackground(surface(home, false));
        int iDp = home.dp(home.wide ? 18 : 14);
        linearLayoutColumn.setPadding(iDp, iDp, iDp, iDp);
        return linearLayoutColumn;
    }

    static LinearLayout row(Context context) {
        LinearLayout linearLayout = new LinearLayout(context);
        linearLayout.setGravity(16);
        return linearLayout;
    }

    static LinearLayout.LayoutParams weight() {
        return new LinearLayout.LayoutParams(0, -2, 1.0f);
    }

    static LinearLayout.LayoutParams gap(Context context, int i) {
        LinearLayout.LayoutParams layoutParams = new LinearLayout.LayoutParams(-1, -2);
        layoutParams.topMargin = dp(context, i);
        return layoutParams;
    }

    static void addAction(LinearLayout linearLayout, View view) {
        LinearLayout.LayoutParams layoutParamsWeight = weight();
        if (linearLayout.getChildCount() > 0) {
            layoutParamsWeight.setMarginStart(dp(linearLayout.getContext(), 8));
        }
        linearLayout.addView(view, layoutParamsWeight);
    }
}
