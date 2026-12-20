package app.kabewe.engine;

import android.app.Dialog;
import android.content.Context;
import android.content.DialogInterface;
import android.graphics.drawable.ColorDrawable;
import android.view.View;
import android.view.Window;
import android.widget.AbsListView;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

final class Sheet extends Dialog {
    private final Home activity;
    private TextView cancel;
    private final TextView primary;

    Sheet(Builder builder, SheetLayout anonymousClass1) {
        this(builder);
    }

    private Sheet(Builder builder) {
        super(builder.a, builder.a.skin.isDark ? android.R.style.Theme_Material_Dialog_NoActionBar : android.R.style.Theme_Material_Light_Dialog_NoActionBar);
        Home home = builder.a;
        this.activity = home;
        Theme theme = home.skin;
        requestWindowFeature(1);
        Window window = getWindow();
        window.setBackgroundDrawable(new ColorDrawable(0));
        window.setDimAmount(theme.isDark ? 0.64f : 0.38f);
        window.setSoftInputMode(16);
        setCanceledOnTouchOutside(true);
        SheetLayout anonymousClass1 = new SheetLayout(home, home);
        anonymousClass1.setOrientation(1);
        anonymousClass1.setBackground(Ui.surface(home, false));
        anonymousClass1.setClipToOutline(true);
        int iDp = home.dp(home.wide ? 22 : 16);
        anonymousClass1.setPadding(0, iDp, 0, iDp);
        LinearLayout linearLayoutColumn = Ui.column(home);
        linearLayoutColumn.setPadding(iDp, 0, iDp, home.dp(14));
        TextView textViewMono = Ui.mono(home, builder.tag, 11, theme.ink);
        textViewMono.setGravity(16);
        textViewMono.setLetterSpacing(0.08f);
        Ui.icon(textViewMono, Icons.Glyph.brandStar, theme.accentStart, 19, false);
        linearLayoutColumn.addView(textViewMono);
        linearLayoutColumn.addView(Ui.text(home, builder.title, 20.0f, theme.textPrimary, true), Ui.gap(home, 7));
        anonymousClass1.addView(linearLayoutColumn);
        window.setTitle(builder.title);
        View view = builder.body;
        View view2 = view;
        if (view == null) {
            TextView textViewText = Ui.text(home, builder.message, 15.0f, theme.textSecondary, false);
            textViewText.setLineSpacing(home.dp(3), 1.1f);
            textViewText.setPadding(iDp, 0, iDp, home.dp(4));
            view2 = textViewText;
        }
        boolean z = view2 instanceof AbsListView;
        View view3 = view2;
        if (!z) {
            boolean z2 = view2 instanceof ScrollView;
            view3 = view2;
            if (!z2) {
                ScrollView scrollView = new ScrollView(home);
                scrollView.addView(view2, new FrameLayout.LayoutParams(-1, -2));
                view3 = scrollView;
            }
        }
        anonymousClass1.addView(view3, new LinearLayout.LayoutParams(-1, -2, 1.0f));
        LinearLayout linearLayoutRow = Ui.row(home);
        linearLayoutRow.setPadding(iDp, home.dp(16), iDp, 0);
        if (builder.negative != null) {
            this.cancel = Ui.tonalButton(home, builder.negative);
            this.cancel.setOnClickListener((clickedView) -> this.newAction0(builder, clickedView));
            linearLayoutRow.addView(this.cancel, new LinearLayout.LayoutParams(-2, -2));
            this.cancel.setMinWidth(home.dp(84));
        }
        this.primary = Ui.primaryButton(home, builder.positive);
        this.primary.setOnClickListener((clickedView) -> this.newAction1(builder, clickedView));
        Ui.addAction(linearLayoutRow, this.primary);
        anonymousClass1.addView(linearLayoutRow);
        setContentView(anonymousClass1);
    }

    class SheetLayout extends LinearLayout {
        final Home a;

        SheetLayout(Context context, Home home) {
            super(context);
            this.a = home;
        }

        @Override
        protected void onMeasure(int i, int i2) {
            int iMin = (int) (this.a.getResources().getDisplayMetrics().heightPixels * 0.83f);
            if (View.MeasureSpec.getMode(i2) != 0) {
                iMin = Math.min(iMin, View.MeasureSpec.getSize(i2));
            }
            super.onMeasure(i, View.MeasureSpec.makeMeasureSpec(iMin, Integer.MIN_VALUE));
        }
    }

    void newAction0(Builder builder, View view) {
        finishAction(-2, builder.no);
    }

    void newAction1(Builder builder, View view) {
        finishAction(-1, builder.yes);
    }

    private void finishAction(int i, DialogInterface.OnClickListener onClickListener) {
        if (onClickListener != null && !this.activity.closed) {
            onClickListener.onClick(this, i);
        }
        dismiss();
    }

    TextView primary() {
        return this.primary;
    }

    void committing() {
        setCancelable(false);
        setCanceledOnTouchOutside(false);
        if (this.cancel != null) {
            this.cancel.setVisibility(8);
        }
        this.primary.setEnabled(false);
        this.primary.setText("正在重新核对副本…");
        this.primary.setAlpha(0.68f);
    }

    @Override
    public void show() {
        if (this.activity.closed || this.activity.isFinishing()) {
            return;
        }
        super.show();
        this.activity.sheets.add(this);
        getWindow().setLayout(Math.min(this.activity.dp(520), this.activity.getResources().getDisplayMetrics().widthPixels - this.activity.dp(32)), -2);
    }

    @Override
    protected void onStop() {
        this.activity.sheets.remove(this);
        super.onStop();
    }

    static final class Builder {
        private final Home a;
        private View body;
        private String negative;
        private DialogInterface.OnClickListener no;
        private DialogInterface.OnClickListener yes;
        private String title = "确认操作";
        private String tag = "KABEWE  /  CONFIRM";
        private String message = "";
        private String positive = "确定";

        Builder(Home home) {
            this.a = home;
        }

        Builder tag(String str) {
            this.tag = str;
            return this;
        }

        Builder setTitle(String str) {
            this.title = str;
            return this;
        }

        Builder setView(View view) {
            this.body = view;
            return this;
        }

        Builder setMessage(String str) {
            this.message = str;
            return this;
        }

        Builder setNegativeButton(String str, DialogInterface.OnClickListener onClickListener) {
            this.negative = str;
            this.no = onClickListener;
            return this;
        }

        Builder setPositiveButton(String str, DialogInterface.OnClickListener onClickListener) {
            this.positive = str;
            this.yes = onClickListener;
            return this;
        }

        Sheet create() {
            return new Sheet(this, null);
        }

        void show() {
            create().show();
        }
    }
}
