package app.kabewe.engine;
import android.app.*;
import android.content.*;
import android.os.*;
import android.view.*;
import android.widget.*;
import java.util.*;
import java.util.concurrent.FutureTask;

public final class Smoke extends Instrumentation {
    volatile Home home;
    final java.util.concurrent.CountDownLatch resumed=new java.util.concurrent.CountDownLatch(1);
    @Override public void callActivityOnResume(Activity activity) {
        super.callActivityOnResume(activity);
        if(activity instanceof Home) {home=(Home)activity;resumed.countDown();}
    }
    int clicks, checks;
    String stage="launch";
    boolean live;
    @Override public void onCreate(Bundle b){super.onCreate(b);live="1".equals(b.getString("live"));start();}
    void check(boolean ok){if(!ok)throw new AssertionError(stage);checks++;}
    View find(View v,String label){
        if(v instanceof TextView && v.isClickable() &&
                ((TextView)v).getText().toString().replaceFirst("^0[1-4] ","").equals(label))return v;
        if(v instanceof ViewGroup){
            ViewGroup g=(ViewGroup)v;
            for(int i=0;i<g.getChildCount();i++){
                View result=find(g.getChildAt(i),label);
                if(result!=null)return result;
            }
        }
        return null;
    }
    void click(String label){
        stage=label;
        View v=find(home.root,label);
        check(v!=null && v.isEnabled() && v.performClick());
        clicks++;
    }
    void ui(Runnable action)throws Exception{
        FutureTask<Void> task=new FutureTask<>(action,null);
        runOnMainSync(task);task.get();waitForIdleSync();
    }
    void probe()throws Exception{
        Context ctx=getTargetContext();
        check(ctx.getPackageName().equals("app.kabewe.smoke301"));
        Bundle ready=new Bundle();ready.putString("ready","yes");sendStatus(1,ready);
        check(resumed.await(55,java.util.concurrent.TimeUnit.SECONDS));
        ready.putString("foreground","yes");sendStatus(1,ready);
        waitForIdleSync();
        ui(()->{
            check(home.tab==0 && home.core.all().cardinality()==3);
            click("多选整理");check(home.library.editing);
            click("全选当前结果");check(home.library.selected.cardinality()==3);
            click("反选");check(home.library.selected.isEmpty());
            click("退出多选");check(!home.library.editing);
            click("我的画册");check(home.sheets.size()==1);
            for(Sheet sheet:new ArrayList<>(home.sheets))sheet.dismiss();
        });
        ui(()->{
            click("发现");check(home.tab==3);
            for(int i=Discover.SOURCES.length-1;i>=0;i--){
                click(Discover.SOURCES[i]);check(home.discover.source==i);
            }
            int index=0;
            for(String label:new String[]{"日榜","周榜","月榜","年榜"}){
                click(label);check(home.discover.period==index++);
            }
        });
        ui(()->{
            Discover d=home.discover;
            click(Discover.SOURCES[3]);check(d.period==2);
            click(Discover.SOURCES[0]);
            stage="selection";
            d.results.add(new Discover.Item("one","",""));
            d.results.add(new Discover.Item("two","",""));
            home.refresh();
            click("已选 0 · 全选");check(d.selected.size()==2);
            click("已选 2 · 清空");check(d.selected.isEmpty());
            click("已选 0 · 全选");
            int token=d.token;
            d.showResults(new ArrayList<>(),1);
            check(d.results.size()==2 && d.selected.size()==2 && d.page==0 && d.token==token);
            d.showResults(new ArrayList<>(),0);
            check(d.results.isEmpty() && d.selected.isEmpty() && d.views.isEmpty() && d.token!=token);
            check(find(home.root,"加入图库")==null);
            home.core.p.edit().putInt("provider",-7).putInt("period",99).apply();
            Discover restored=new Discover(home);
            check(restored.source==0 && restored.period==3);
            click("调度");check(home.tab==1);
            for(int i=0;i<Core.modes.length-1;i++){
                click(Core.modes[i]);check(home.core.mode()==i);
            }
            int seq=0;
            for(String label:new String[]{"顺序循环","乱序循环","随机播放"}){
                click(label);check(home.core.sequence()==seq++);
            }
            click("按时段 · 均分全天"); check(home.core.mode()==6);
            click("固定");click("顺序循环");
            int previous=home.core.current(home.isLandscape());
            click("下一张");check(home.core.current(home.isLandscape())!=previous);
            click("上一张");check(home.core.current(home.isLandscape())==previous);
        });
        ui(()->{
            click("设置");check(home.tab==2);
            int i=0;
            for(String label:new String[]{"省电","均衡","高画质"}){
                click(label);check(home.core.p.getInt("fps",-1)==new int[]{0,12,24}[i++]);
            }
            click("恢复性能默认值");check(!home.core.p.contains("fps"));
            click("图库");check(home.tab==0);
        });
    }
    // Only in the independent test package with the optional online manifest.
    void collect() throws Exception {
        Context ctx=getTargetContext();
        android.app.job.JobScheduler js=ctx.getSystemService(android.app.job.JobScheduler.class);
        Core core=home.core;
        String failure="";
        for (int source:new int[]{5,9}) {
            stage="job "+Discover.SOURCES[source];
            int id=Collector.BASE+source;
            String log="log:"+source;
            int before=core.all().cardinality();
            String plan=new org.json.JSONObject().put("source",source).put("q",source==5 ? "landscape" : "")
                .put("period",0).put("phone",false).put("count",1).put("group","").toString();
            check(core.p.edit().putString(Collector.key(source),plan).remove(log).commit());
            try {
                android.app.job.JobInfo job=new android.app.job.JobInfo.Builder(id,new ComponentName(ctx,Collector.class))
                    .setRequiredNetworkType(android.app.job.JobInfo.NETWORK_TYPE_ANY)
                    .setRequiresStorageNotLow(true).build();
                check(js.schedule(job)==android.app.job.JobScheduler.RESULT_SUCCESS);
                long until=SystemClock.elapsedRealtime()+70000;
                String line="";
                while(SystemClock.elapsedRealtime()<until) {
                    line=core.p.getString(log,"");
                    if(line.contains("新增") && !Collector.active.contains(source)) break;
                    Thread.sleep(250);
                }
                Bundle status=new Bundle();
                status.putString("collection",stage+" "+line);
                sendStatus(2,status);
                if(!line.contains("新增 1")) { failure+=stage+" "+line+" ";continue; }
                check(core.all().cardinality()==before+1);
                int slot=core.all().nextSetBit(3);
                check(slot>=3 && core.read(slot,0)!=null);
                check(Discover.SOURCES[source].equals(core.p.getString("source"+slot,"")));
                try(java.io.FileInputStream in=new java.io.FileInputStream(core.file(slot))) {
                    check(core.store(in,"duplicate",false)==slot);
                }
                check(core.all().cardinality()==before+1);
                return;
            } finally {
                js.cancel(id);
                core.p.edit().remove(Collector.key(source)).commit();
            }
        }
        throw new AssertionError(failure);
    }
    @Override public void onStart(){
        Bundle b=new Bundle();int code=Activity.RESULT_CANCELED;
        try{
            probe();b.putString("ui","PASS clicks="+clicks+" checks="+checks);if(live)collect();b.putString("result","PASS clicks="+clicks+" checks="+checks);code=Activity.RESULT_OK;
        }catch(Throwable e){b.putString("error",stage+" "+android.util.Log.getStackTraceString(e));}
        finally{if(home!=null)runOnMainSync(()->home.finish());finish(code,b);}
    }
}
