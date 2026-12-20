package app.kabewe.engine;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.Build;
import android.view.Window;
import android.view.WindowInsetsController;

final class Theme {
    final int accent2;
    final int accentEnd;
    final int accentOn;
    final int accentSoft;
    final int accentStart;
    final int ambient1;
    final int ambient2;
    final int bgCanvas;
    final int bgRail;
    final int bgSurface;
    final int bgSurface2;
    final int border;
    final int cardRadiusDp;
    final int danger;
    final int dangerSoft;
    final int dotColor;
    final int ink;
    final boolean isDark;
    final String mode;
    final int ok;
    final int okSoft;
    final float skewDeg;
    final String skin;
    final int successInk;
    final int textMuted;
    final int textPrimary;
    final int textSecondary;
    final int tileRadiusDp;
    final int warn;
    final int warnSoft;
    final int warningInk;

    static SharedPreferences prefs(Context context) {
        return context.getSharedPreferences("kabewe_ui", 0);
    }

    static Theme resolve(Context context) {
        SharedPreferences sharedPreferencesPrefs = prefs(context);
        String string = sharedPreferencesPrefs.getString("night_mode", "system");
        return new Theme(sharedPreferencesPrefs.getString("skin", "sky"), string, "dark".equals(string) || ("system".equals(string) && (context.getResources().getConfiguration().uiMode & 48) == 32));
    }

    Theme(String str, String str2, boolean z) {
        int i;
        int i2;
        this.skin = str;
        this.mode = str2;
        this.isDark = z;
        boolean zEquals = "sakura".equals(str);
        this.bgCanvas = zEquals ? z ? -15331301 : -133384 : z ? -16051679 : -854017;
        int i3 = -1;
        if (zEquals) {
            if (z) {
                i = -14739674;
            } else {
                i = -1;
            }
        } else if (z) {
            i = -15590352;
        } else {
            i = -1;
        }
        this.bgSurface = i;
        this.bgSurface2 = zEquals ? z ? -13950923 : -201744 : z ? -15128508 : -1642241;
        this.bgRail = zEquals ? z ? -266792417 : -218104579 : z ? -351464155 : -218103809;
        this.accentStart = zEquals ? z ? -37987 : -1024368 : z ? -14313729 : -15300609;
        this.accentEnd = zEquals ? z ? -26952 : -30552 : z ? -13051393 : -13060353;
        int i4 = 691584504;
        int i5 = 704608936;
        if (zEquals) {
            i2 = z ? 704608936 : 535319172;
        } else {
            i2 = z ? 691584504 : 521570303;
        }
        this.accentSoft = i2;
        this.accent2 = zEquals ? z ? -10166305 : -13065307 : z ? -35412 : -40037;
        if (zEquals) {
            if (z) {
                i3 = -14284010;
            }
        } else if (z) {
            i3 = -16377813;
        }
        this.accentOn = i3;
        this.textPrimary = zEquals ? z ? -134923 : -13821148 : z ? -1182209 : -15457736;
        this.textSecondary = zEquals ? z ? -4546898 : -9087644 : z ? -6770220 : -11639675;
        this.textMuted = zEquals ? z ? -8099464 : -5995116 : z ? -10125405 : -8613198;
        if (zEquals) {
            i4 = z ? 704608936 : 619205252;
        } else if (!z) {
            i4 = 605456383;
        }
        this.border = i4;
        int i6 = -13315175;
        if (zEquals) {
            if (!z) {
                i6 = -14773140;
            }
        } else if (!z) {
            i6 = -15818898;
        }
        this.ok = i6;
        int i7 = 640996249;
        if (zEquals) {
            if (!z) {
                i7 = -1902866;
            }
        } else if (!z) {
            i7 = -2164756;
        }
        this.okSoft = i7;
        int i8 = -278748;
        if (zEquals) {
            if (!z) {
                i8 = -3573232;
            }
        } else if (!z) {
            i8 = -2525434;
        }
        this.warn = i8;
        int i9 = 704364324;
        if (zEquals) {
            if (!z) {
                i9 = -68641;
            }
        } else if (!z) {
            i9 = -68665;
        }
        this.warnSoft = i9;
        int i10 = -298619;
        if (zEquals) {
            if (!z) {
                i10 = -2541496;
            }
        } else if (!z) {
            i10 = -1753510;
        }
        this.danger = i10;
        int i11 = 704344453;
        if (zEquals) {
            if (!z) {
                i11 = -136982;
            }
        } else if (!z) {
            i11 = -6421;
        }
        this.dangerSoft = i11;
        this.dotColor = zEquals ? z ? 402619048 : 401101444 : z ? 439926264 : 437817599;
        if (!zEquals) {
            i5 = z ? 775470584 : 690133247;
        } else if (!z) {
            i5 = 703620756;
        }
        this.ambient1 = i5;
        this.ambient2 = zEquals ? z ? 614101759 : 704627842 : z ? 620719784 : 620719005;
        this.cardRadiusDp = zEquals ? 22 : 16;
        this.tileRadiusDp = zEquals ? 18 : 14;
        this.skewDeg = zEquals ? 0.0f : -8.0f;
        this.ink = z ? this.accentEnd : zEquals ? -5494952 : -15704394;
        this.successInk = z ? this.ok : -16161720;
        this.warningInk = z ? this.warn : -7847155;
    }

    static void applySystemBars(Activity activity, Theme theme) {
        Window window = activity.getWindow();
        window.setStatusBarColor(theme.bgCanvas);
        window.setNavigationBarColor(theme.bgCanvas);
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController insetsController = window.getInsetsController();
            if (insetsController != null) {
                insetsController.setSystemBarsAppearance(theme.isDark ? 0 : 24, 24);
                return;
            }
            return;
        }
        window.getDecorView().setSystemUiVisibility(theme.isDark ? 0 : 8208);
    }
}
