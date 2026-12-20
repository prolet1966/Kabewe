package app.kabewe.engine;

import android.app.job.JobInfo;
import android.app.job.JobParameters;
import android.app.job.JobScheduler;
import android.app.job.JobService;
import android.content.ComponentName;
import android.content.SharedPreferences;
import android.os.Handler;
import android.os.Looper;
import android.text.format.DateFormat;
import android.util.Log;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.IOException;
import java.util.ArrayList;
import java.util.BitSet;
import java.util.Date;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import org.json.JSONObject;

public final class Collector extends JobService {
    static final int BASE = 36410;
    static final String KEY = "job:";
    final Set<JobParameters> running = Collections.synchronizedSet(new HashSet());
    static final String[] RATE = {"每小时", "每 6 小时", "每天"};
    static final int[] HOURS = {1, 6, 24};
    static final Set<Integer> active = Collections.synchronizedSet(new HashSet());

    interface Cancel {
        boolean stopped();
    }

    static String key(int i) {
        return KEY + i;
    }

    static JSONObject config(SharedPreferences sharedPreferences, int i) {
        try {
            return new JSONObject(sharedPreferences.getString(key(i), "{}"));
        } catch (Exception e) {
            return new JSONObject();
        }
    }

    static void stop(Home home, int i) {
        home.core.p.edit().remove(key(i)).apply();
        ((JobScheduler) home.getSystemService(JobScheduler.class)).cancel(i + BASE);
    }

    static void stopFor(Home home, String str) {
        for (int i = 0; i < Discover.SOURCES.length; i++) {
            if (str.equals(config(home.core.p, i).optString("group"))) {
                stop(home, i);
            }
        }
    }

    public static void schedule(Home home, int i, String str, int i2, boolean z, String str2, int i3, int i4, boolean z2) {
        try {
            JSONObject jSONObjectPut = new JSONObject().put("source", i).put("q", str).put("period", i2).put("phone", z).put("group", str2).put("rate", i3).put("count", i4).put("wifi", z2).put("generation", UUID.randomUUID().toString());
            if (((JobScheduler) home.getSystemService(JobScheduler.class)).schedule(new JobInfo.Builder(BASE + i, new ComponentName(home, (Class<?>) Collector.class)).setRequiredNetworkType(z2 ? 2 : 1).setPersisted(true).setRequiresStorageNotLow(true).setPeriodic(Policy.period(i3)).build()) != 1) {
                throw new IOException();
            }
            home.core.p.edit().putString(key(i), jSONObjectPut.toString()).remove("log:" + i).apply();
            tasks(home);
        } catch (Exception e) {
            Log.w("KabeweJob", "schedule", e);
            home.message("系统未能安排任务，请检查后台运行限制。");
        }
    }

    static void setup(Home home, String str) {
        if (str.length() > 60 || str.contains(":")) {
            home.message("请检查筛选条件。");
            return;
        }
        Discover discover = home.discover;
        int i = discover.source;
        int i2 = discover.period;
        boolean z = discover.phone;
        List<String> listKeys = Library.keys(home.core.p);
        listKeys.add(0, "");
        int i3 = 2;
        int i4 = 1;
        int[] iArr = {0, 2, 0, 1};
        int i5 = 3;
        int[] iArr2 = {1, 3, 6, 12};
        LinearLayout linearLayoutCard = Ui.card(home);
        home.add(linearLayoutCard, home.text(Discover.SOURCES[i] + "   ·   " + (str.isEmpty() ? "不筛选" : str) + "\n沿用当前榜单条件，收集第一页。每个图源保留一个计划，保存会替换同源计划。", 14, home.skin.textSecondary), -2);
        home.section(linearLayoutCard, "收集频率与每次上限");
        int i6 = 1;
        while (i6 <= i3) {
            int i7 = i6 == i4 ? i5 : 4;
            LinearLayout linearLayoutRow = home.row(linearLayoutCard);
            TextView[] textViewArr = new TextView[i7];
            int i8 = 0;
            while (i8 < i7) {
                int i9 = i6;
                final int optionIndex = i8;
                textViewArr[i8] = home.button(linearLayoutRow, i6 == 1 ? RATE[i8] : iArr2[i8] + " 张", iArr[i6] == i8, () -> Collector.setupAction0(iArr, i9, optionIndex, textViewArr, home));
                i8++;
                linearLayoutCard = linearLayoutCard;
                i2 = i2;
                i5 = i5;
                i7 = i7;
                i6 = i9;
                z = z;
                i = i;
            }
            i6++;
            i2 = i2;
            i3 = 2;
            i4 = 1;
        }
        LinearLayout linearLayout = linearLayoutCard;
        TextView textViewButton = home.button(linearLayout, "仅非计费网络", false, () -> Collector.setupAction1());
        textViewButton.setOnClickListener((clickedView) -> Collector.setupAction2(iArr, textViewButton, clickedView));
        home.section(linearLayout, "目标画册 · 点按切换");
        TextView textViewButton2 = home.button(linearLayout, "仅图库", false, () -> Collector.setupAction3());
        textViewButton2.setOnClickListener((clickedView) -> Collector.setupAction4(iArr, listKeys, textViewButton2, home, clickedView));
        home.add(linearLayout, home.text("系统可能因省电或网络延后执行。USB 辅助图源依赖电脑在线。", 12, home.skin.textSecondary), -2);
        final int sourceId = i;
        final int periodIndex = i2;
        final boolean phoneMode = z;
        new Sheet.Builder(home).tag("02  /  SCHEDULE").setTitle("定时收集").setView(linearLayout).setNegativeButton("取消", null).setPositiveButton("保存并启用", (clickedDialog, arg1) -> Collector.schedule(home, sourceId, str, periodIndex, phoneMode, (String) listKeys.get(iArr[0]), iArr[1], iArr2[iArr[2]], iArr[3] == 1)).show();
    }

    static void setupAction0(int[] iArr, int i, int i2, TextView[] textViewArr, Home home) {
        iArr[i] = i2;
        int i3 = 0;
        while (i3 < textViewArr.length) {
            textViewArr[i3].setBackground(Ui.action(home, i3 == i2, home.skin.bgSurface2));
            TextView textView = textViewArr[i3];
            Theme theme = home.skin;
            textView.setTextColor(i3 == i2 ? theme.accentOn : theme.ink);
            i3++;
        }
    }

    static void setupAction1() {
    }

    static void setupAction2(int[] iArr, TextView textView, View view) {
        iArr[3] = iArr[3] ^ 1;
        textView.setText(iArr[3] == 1 ? "仅非计费网络" : "允许移动数据");
    }

    static void setupAction3() {
    }

    static void setupAction4(int[] iArr, List list, TextView textView, Home home, View view) {
        iArr[0] = (iArr[0] + 1) % list.size();
        textView.setText(iArr[0] == 0 ? "仅图库" : home.library.label((String) list.get(iArr[0])));
    }

    static void tasks(Home home) {
        LinearLayout linearLayoutCard = Ui.card(home);
        Sheet sheetCreate = new Sheet.Builder(home).setTitle("定时收集").setView(linearLayoutCard).setPositiveButton("关闭", null).create();
        int i = 0;
        for (int i2 = 0; i2 < Discover.SOURCES.length; i2++) {
            JSONObject jSONObjectConfig = config(home.core.p, i2);
            if (jSONObjectConfig.has("source")) {
                i++;
                String strOptString = jSONObjectConfig.optString("group");
                home.section(linearLayoutCard, Discover.SOURCES[i2] + " · " + RATE[jSONObjectConfig.optInt("rate")] + " · " + jSONObjectConfig.optInt("count") + " 张");
                home.add(linearLayoutCard, home.text((strOptString.isEmpty() ? "仅图库" : home.library.label(strOptString)) + " · " + (jSONObjectConfig.optBoolean("wifi") ? "非计费网络" : "任意网络") + " · " + jSONObjectConfig.optString("q") + "\n" + home.core.p.getString("log:" + i2, "等待系统调度"), 13, home.skin.textSecondary), -2);
                LinearLayout linearLayoutRow = home.row(linearLayoutCard);
                final int runSource = i2;
                home.button(linearLayoutRow, "立即执行", false, () -> Collector.collectNow(sheetCreate, home, runSource));
                final int stopSource = i2;
                home.button(linearLayoutRow, "停止计划", false, () -> Collector.cancelCollection(home, stopSource, sheetCreate));
            }
        }
        if (i == 0) {
            home.add(linearLayoutCard, home.text("暂无计划。在「发现」选择图源和条件后，点「定时」创建。", 14, home.skin.textSecondary), -2);
        }
        home.button(linearLayoutCard, "前往发现", true, () -> Collector.openDiscover(sheetCreate, home));
        sheetCreate.show();
    }

    static boolean tasksAction6() {
        return false;
    }

    static void refreshTasks(Home home) {
        if (home.closed || home.isFinishing()) {
            return;
        }
        home.refresh();
        tasks(home);
    }

    static void collectNow(Sheet sheet, Home home, int i) {
        sheet.dismiss();
        execute(home.core, i, () -> Collector.tasksAction6(), () -> home.runOnUiThread(() -> Collector.refreshTasks(home)));
    }

    static void cancelCollection(Home home, int i, Sheet sheet) {
        stop(home, i);
        sheet.dismiss();
        tasks(home);
    }

    static void openDiscover(Sheet sheet, Home home) {
        sheet.dismiss();
        home.go(3);
    }

    static void execute(Core core, int i, Cancel cancel, Runnable runnable) {
        if (!active.add(Integer.valueOf(i))) {
            runnable.run();
            return;
        }
        SharedPreferences sharedPreferences = core.p;
        final String currentPlan = sharedPreferences.getString(key(i), "");
        final int taskSource = i;
        final JSONObject currentConfig = config(sharedPreferences, i);
        Core.NET.execute(() -> Collector.runCollection(currentPlan, cancel, sharedPreferences, taskSource, currentConfig, core, runnable));
    }

    static void runCollection(String plan, Cancel cancel, SharedPreferences sharedPreferences, int source, JSONObject config, Core core, Runnable done) {
        int added = 0;
        int reused = 0;
        int failed = 0;
        String error = "";
        String stage = "查询图源";
        try {
            String current = sharedPreferences.getString(key(source), "");
            if (plan.isEmpty() || cancel.stopped() || !plan.equals(current)) {
                return;
            }
            sharedPreferences.edit().putString("log:" + source, "正在收集…").apply();
            java.util.function.BooleanSupplier cancelled = () ->
                    cancel.stopped() || !plan.equals(sharedPreferences.getString(key(source), ""));
            ArrayList<Discover.Item> items = NetworkRetry.read(cancelled, () ->
                    Discover.search(source, config.optInt("period"), config.optBoolean("phone"), config.optString("q"), 0));
            int target = config.optInt("count");
            for (Discover.Item item : items) {
                if (!Policy.collect(plan.equals(sharedPreferences.getString(key(source), "")),cancel.stopped(),added,reused,failed,target)) {
                    break;
                }
                stage = "下载图片";
                try (StagedImage image = StagedImage.download(core.dir, cancelled, () -> Core.openOnce(item.url))) {
                    stage = "校验入库";
                    synchronized (Core.class) {
                        if (cancel.stopped() || !plan.equals(sharedPreferences.getString(key(source), ""))) {
                            break;
                        }
                        int before = core.all().cardinality();
                        int slot = core.commitImage(image, item.title, false);
                        BitSet one = new BitSet();
                        one.set(slot);
                        Library.change(core, config.optString("group"), one, true);
                        sharedPreferences.edit().putString("source" + slot, Discover.SOURCES[source]).apply();
                        if (core.all().cardinality() > before) {
                            added++;
                        } else {
                            reused++;
                        }
                    }
                } catch (Exception e) {
                    failed++;
                    error = describeFailure(source, stage, e);
                }
            }
        } catch (Exception e) {
            failed++;
            error = describeFailure(source, stage, e);
        } finally {
            if (!plan.isEmpty() && !cancel.stopped() && plan.equals(sharedPreferences.getString(key(source), ""))) {
                String line = DateFormat.format("MM-dd HH:mm", new Date()) + "  新增 " + added + " · 复用 " + reused + " · 失败 " + failed + " " + error;
                sharedPreferences.edit().putString("log:" + source, line).apply();
            }
            active.remove(Integer.valueOf(source));
            done.run();
        }
    }

    private static String describeFailure(int source, String stage, Exception e) {
        String reason = Transport.error(e);
        if (!(e instanceof java.util.concurrent.CancellationException)) {
            Log.w("KabeweJob", "source=" + source + " " + stage + " "
                    + e.getClass().getSimpleName() + " " + reason);
        }
        return stage + "失败 · " + reason;
    }

    @Override
    public boolean onStartJob(JobParameters jobParameters) {
        this.running.add(jobParameters);
        execute(new Core(this), jobParameters.getJobId() - BASE, () -> this.wasCancelled(jobParameters), () -> this.postCompletion(jobParameters));
        return true;
    }

    boolean wasCancelled(JobParameters jobParameters) {
        return !this.running.contains(jobParameters);
    }

    void finishIfRunning(JobParameters jobParameters) {
        if (this.running.remove(jobParameters)) {
            jobFinished(jobParameters, false);
        }
    }

    void postCompletion(JobParameters jobParameters) {
        new Handler(Looper.getMainLooper()).post(() -> this.finishIfRunning(jobParameters));
    }

    @Override
    public boolean onStopJob(JobParameters jobParameters) {
        this.running.remove(jobParameters);
        return false;
    }
}
