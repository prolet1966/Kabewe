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
    @Override public void onCreate(Bundle b){super.onCreate(b);start();}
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
        check(resumed.await(18,java.util.concurrent.TimeUnit.SECONDS));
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
    @Override public void onStart(){
        Bundle b=new Bundle();int code=Activity.RESULT_CANCELED;
        try{
            probe();b.putString("result","PASS clicks="+clicks+" checks="+checks);code=Activity.RESULT_OK;
        }catch(Throwable e){b.putString("error",stage+" "+android.util.Log.getStackTraceString(e));}
        finally{if(home!=null)runOnMainSync(()->home.finish());finish(code,b);}
    }
}
