package app.kabewe.engine;
import java.nio.file.*;
import java.util.*;
public final class PolicyTest {
    static int checks;
    static void check(boolean value) {
        if(!value) throw new AssertionError("case "+checks);
        checks++;
    }
    public static void main(String[] args)throws Exception{
        if(!Policy.matches("wallhaven.cc",Policy.ROUTED)
                || Policy.matches("wallhaven.cc.example",Policy.ROUTED)
                || !Policy.matches("https://i.pximg.net/a.jpg",Policy.REFERER)
                || Policy.matches("file.jpg.zip",Policy.IMAGE)
                || Policy.body(10,9)!=1 || Policy.body(10,-1)!=-2 || Policy.body(10,11)!=-3)
            throw new AssertionError("network policy");

        BitSet all=new BitSet();
        int[] o=new int[2051];
        for(String l:Files.readAllLines(Paths.get("tests/orientation.txt"))){
            String[] a=l.split(" ");int id=Integer.parseInt(a[0]);
            all.set(id);o[id]=a[1].equals("p")?1:a[1].equals("l")?2:0;
        }
        ArrayList<Integer> q=Policy.queue(all,null,null,null,false,false);
        check(q.size()==493);
        check(Policy.oriented(q,i->o[i],true,194).size()==369);
        check(Policy.oriented(q,i->o[i],false,194).size()==128);
        Random rng=new Random(30012);
        for(int t=0;t<1000;t++) {
            BitSet stars=new BitSet(),members=new BitSet(),changes=new BitSet();
            for(int i=0;i<40;i++){
                stars.set(rng.nextInt(600));
                if(t%2==0) members.set(rng.nextInt(600));
                changes.set(rng.nextInt(600));
            }
            for(int flags=0;flags<8;flags++){
                BitSet visible=(BitSet)all.clone();
                if((flags&1)!=0) visible.and(stars);
                if((flags&2)!=0){
                    if((flags&4)!=0) visible.andNot(members);
                    else visible.and(members);
                }
                check(visible.equals(Policy.visible(all,(flags&1)!=0?stars:null,
                        (flags&2)!=0?members:null,(flags&4)!=0)));
            }
            boolean only=t%3==0;
            BitSet ref=(BitSet)members.clone();ref.and(all);
            if(ref.isEmpty() && only){ref.or(stars);ref.and(all);}
            if(ref.isEmpty())ref.or(all);
            ArrayList<Integer> expected=new ArrayList<>();
            ref.stream().forEach(expected::add);
            check(Policy.queue(all,stars,members,null,only,false).equals(expected));
            check(Policy.queue(all,stars,members,"bad,194,194,0,-1,2051",only,false).equals(List.of(194)));
            boolean landscape=rng.nextBoolean();
            int anchor=expected.get(rng.nextInt(expected.size()));
            ArrayList<Integer> rotated=new ArrayList<>(expected);
            rotated.removeIf(id->o[id]!=0 && (o[id]==2)!=landscape);
            if(rotated.isEmpty())rotated.addAll(expected);
            if(!rotated.contains(anchor))rotated.add(anchor);
            check(Policy.oriented(expected,i->o[i],landscape,anchor).equals(rotated));
            for(boolean add:new boolean[]{true,false}){
                BitSet b=(BitSet)members.clone();
                if(add)b.or(changes);else b.andNot(changes);
                b.and(all);
                check(Policy.membership(all,members,changes,add).equals(b));
            }
            check(Policy.step(12,2700000L*t+1,7,2700000,-1)==11+t);
        }
        all.set(0,3);check(Policy.membership(all,null,all,false).cardinality()==493);
        all.set(0,2051);check(Policy.queue(all,null,null,null,false,false).size()==2051);
        check(Policy.accept(2050,4294967296L,134217728));
        check(!Policy.accept(2051,1,134217728));
        check(!Policy.accept(3,4294967297L,134217728));
        check(!Policy.accept(3,1,134217727));
        check(Policy.period(2)==86400000 && Policy.period(1)==21600000 && Policy.period(0)==3600000);
        check(Policy.collect(true,false,1,2,1,5));
        check(!Policy.collect(false,false,0,0,0,5));
        check(!Policy.collect(true,true,0,0,0,5));
        check(!Policy.collect(true,false,1,2,2,5));
        check(Policy.chunk(100,1,30000000001L)==-1);
        check(Policy.frame(true,true,-1,5,5,true)==2);
        check(Policy.frame(true,false,5,6,5,true)==0);
        check(Policy.frame(true,true,4,5,4,true)==3);
        check(Policy.frame(true,true,4,1,4,true)==4);
        check(Policy.fps(30,true,true)==0 && Policy.fps(12,false,true)==12);
        System.out.println("PASS gallery, jobs, frame actions and storage checks="+checks);
    }
}
