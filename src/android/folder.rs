use super::jni::{Kind::*, Mode::*, *};
// Folder.choose(Lapp/kabewe/engine/Home;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Folder_choose__Lapp_kabewe_engine_Home_2(env: Env, this: usize, a0: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 8;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"discover", c"Lapp/kabewe/engine/Discover;", Object, s[0].p(), None)?;
                    s[0] = env.field(false, c"app/kabewe/engine/Discover", c"working", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 10;
                        continue;
                    }
                    block = 8;
                }
                8 => {
                    return Ok(bits(0));
                }
                10 => {
                    s[0] = env.alloc(c"android/content/Intent")?;
                    s[1] = s[0].clone();
                    s[2] = env.text16("android.intent.action.OPEN_DOCUMENT_TREE")?;
                    env.call(Special, c"android/content/Intent", c"<init>", c"(Ljava/lang/String;)V", Void, s[1].p(), &[s[2].0])?;
                    local[1] = s[0].clone();
                    s[0] = local[1].clone();
                    s[1] = env.text16("android.provider.extra.INITIAL_URI")?;
                    s[2] = env.text16("com.android.externalstorage.documents")?;
                    s[3] = env.text16("primary:Pictures/Kabegame")?;
                    s[2] = env.call(
                        Static,
                        c"android/provider/DocumentsContract",
                        c"buildDocumentUri",
                        c"(Ljava/lang/String;Ljava/lang/String;)Landroid/net/Uri;",
                        Object,
                        0,
                        &[s[2].0, s[3].0],
                    )?;
                    s[0] = env.call(
                        Virtual,
                        c"android/content/Intent",
                        c"putExtra",
                        c"(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;",
                        Object,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    s[0] = bits(0);
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = int(81);
                    env.call(
                        Virtual,
                        c"app/kabewe/engine/Home",
                        c"startActivityForResult",
                        c"(Landroid/content/Intent;I)V",
                        Void,
                        s[0].p(),
                        &[s[1].0, s[2].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Folder.load(Lapp/kabewe/engine/Home;Landroid/net/Uri;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Folder_load__Lapp_kabewe_engine_Home_2Landroid_net_Uri_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"core", c"Lapp/kabewe/engine/Core;", Object, s[0].p(), None)?;
                    local[2] = s[0].clone();
                    s[0] = local[0].clone();
                    s[1] = int(1);
                    env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    env.call(Virtual, c"app/kabewe/engine/Home", c"refresh", c"()V", Void, s[0].p(), &[])?;
                    s[0] = env.field(true, c"app/kabewe/engine/Core", c"NET", c"Ljava/util/concurrent/ExecutorService;", Object, 0, None)?;
                    s[1] = local[0].clone();
                    s[2] = local[1].clone();
                    s[3] = local[2].clone();
                    s[1] = env.call(
                        Static,
                        c"app/kabewe/engine/Folder",
                        c"bind0",
                        c"(Lapp/kabewe/engine/Home;Landroid/net/Uri;Lapp/kabewe/engine/Core;)Ljava/lang/Runnable;",
                        Object,
                        0,
                        &[s[1].0, s[2].0, s[3].0],
                    )?;
                    env.call(
                        Virtual,
                        c"java/util/concurrent/ExecutorService",
                        c"execute",
                        c"(Ljava/lang/Runnable;)V",
                        Void,
                        s[0].p(),
                        &[s[1].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Folder.loadAction2(Lapp/kabewe/engine/Home;Landroid/net/Uri;Lapp/kabewe/engine/Core;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Folder_loadAction2__Lapp_kabewe_engine_Home_2Landroid_net_Uri_2Lapp_kabewe_engine_Core_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> () {
    let result=env.finish((||->R{
let mut local:[V;23]=core::array::from_fn(|_|bits(0));let mut s:[V;6]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
let mut block=0usize;
loop {let run=(||->R{
loop{match block {
0=>{
s[0]=env.alloc(c"java/util/BitSet")?;
s[1]=s[0].clone();
env.call(Special,c"java/util/BitSet",c"<init>",c"()V",Void,s[1].p(),&[])?;
local[5]=s[0].clone();
s[0]=env.text16("")?;
local[6]=s[0].clone();
block=7;
},
7=>{
s[0]=local[0].clone();
s[0]=env.call(Virtual,c"app/kabewe/engine/Home",c"getContentResolver",c"()Landroid/content/ContentResolver;",Object,s[0].p(),&[])?;
local[7]=s[0].clone();
s[0]=local[1].clone();
s[0]=env.call(Static,c"android/provider/DocumentsContract",c"getTreeDocumentId",c"(Landroid/net/Uri;)Ljava/lang/String;",Object,0,&[s[0].0])?;
local[8]=s[0].clone();
s[0]=local[1].clone();
s[1]=local[8].clone();
s[0]=env.call(Static,c"android/provider/DocumentsContract",c"buildChildDocumentsUriUsingTree",c"(Landroid/net/Uri;Ljava/lang/String;)Landroid/net/Uri;",Object,0,&[s[0].0,s[1].0])?;
local[9]=s[0].clone();
s[0]=env.alloc(c"java/util/TreeMap")?;
s[1]=s[0].clone();
env.call(Special,c"java/util/TreeMap",c"<init>",c"()V",Void,s[1].p(),&[])?;
local[10]=s[0].clone();
s[0]=local[7].clone();
s[1]=local[9].clone();
s[2]=int(3);
s[2]=env.array(Object,s[2].i(),Some(c"java/lang/String"))?;
s[3]=s[2].clone();
s[4]=int(0);
s[5]=env.text16("document_id")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(1);
s[5]=env.text16("_display_name")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=s[2].clone();
s[4]=int(2);
s[5]=env.text16("mime_type")?;
env.at(Object,s[3].p(),s[4].i(),Some(s[5].0))?;
s[3]=bits(0);
s[4]=bits(0);
s[5]=bits(0);
s[0]=env.call(Virtual,c"android/content/ContentResolver",c"query",c"(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;",Object,s[0].p(),&[s[1].0,s[2].0,s[3].0,s[4].0,s[5].0])?;
local[11]=s[0].clone();
block=43;
},
43=>{
s[0]=local[11].clone();
if s[0].p()!=0{block=50;continue;}
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
50=>{
s[0]=local[11].clone();
s[0]=env.call(Virtual,c"android/database/Cursor",c"moveToNext",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=93;continue;}
s[0]=int(3);
s[0]=env.array(Object,s[0].i(),Some(c"java/lang/String"))?;
s[1]=s[0].clone();
s[2]=int(0);
s[3]=env.text16("image/jpeg")?;
env.at(Object,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(1);
s[3]=env.text16("image/png")?;
env.at(Object,s[1].p(),s[2].i(),Some(s[3].0))?;
s[1]=s[0].clone();
s[2]=int(2);
s[3]=env.text16("image/webp")?;
env.at(Object,s[1].p(),s[2].i(),Some(s[3].0))?;
s[0]=env.call(Static,c"java/util/Arrays",c"asList",c"([Ljava/lang/Object;)Ljava/util/List;",Object,0,&[s[0].0])?;
s[1]=local[11].clone();
s[2]=int(2);
s[1]=env.call(Virtual,c"android/database/Cursor",c"getString",c"(I)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/util/List",c"contains",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=50;continue;}
s[0]=local[10].clone();
s[1]=local[11].clone();
s[2]=int(1);
s[1]=env.call(Virtual,c"android/database/Cursor",c"getString",c"(I)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[1].clone();
s[3]=local[11].clone();
s[4]=int(0);
s[3]=env.call(Virtual,c"android/database/Cursor",c"getString",c"(I)Ljava/lang/String;",Object,s[3].p(),&[s[4].0])?;
s[2]=env.call(Static,c"android/provider/DocumentsContract",c"buildDocumentUriUsingTree",c"(Landroid/net/Uri;Ljava/lang/String;)Landroid/net/Uri;",Object,0,&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/util/TreeMap",c"put",c"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[0]=bits(0);
s[0]=local[10].clone();
s[0]=env.call(Virtual,c"java/util/TreeMap",c"size",c"()I",Int,s[0].p(),&[])?;
s[1]=int(2048);
if s[0].i()<=s[1].i(){block=50;continue;}
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
93=>{
s[0]=local[11].clone();
if s[0].p()==0{block=98;continue;}
s[0]=local[11].clone();
env.call(Virtual,c"android/database/Cursor",c"close",c"()V",Void,s[0].p(),&[])?;
block=98;
},
98=>{
s[0]=local[10].clone();
s[0]=env.call(Virtual,c"java/util/TreeMap",c"size",c"()I",Int,s[0].p(),&[])?;
local[12]=s[0].clone();
s[0]=local[12].clone();
if s[0].i()!=0{block=108;continue;}
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
108=>{
s[0]=local[8].clone();
s[1]=local[8].clone();
s[2]=int(47);
s[1]=env.call(Virtual,c"java/lang/String",c"lastIndexOf",c"(I)I",Int,s[1].p(),&[s[2].0])?;
s[2]=local[8].clone();
s[3]=int(58);
s[2]=env.call(Virtual,c"java/lang/String",c"lastIndexOf",c"(I)I",Int,s[2].p(),&[s[3].0])?;
s[1]=env.call(Static,c"java/lang/Math",c"max",c"(II)I",Int,0,&[s[1].0,s[2].0])?;
s[2]=int(1);
s[1]=bits(s[1].i().wrapping_add(s[2].i()) as u64);
s[0]=env.call(Virtual,c"java/lang/String",c"substring",c"(I)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[13]=s[0].clone();
s[0]=local[13].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=126;continue;}
s[0]=env.text16("本地导入")?;
local[13]=s[0].clone();
block=126;
},
126=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("a:")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.call(Static,c"java/util/UUID",c"randomUUID",c"()Ljava/util/UUID;",Object,0,&[])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/Object;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[4]=s[0].clone();
s[0]=env.alloc(c"java/util/HashSet")?;
s[1]=s[0].clone();
s[2]=local[2].clone();
s[2]=env.field(false,c"app/kabewe/engine/Core",c"p",c"Landroid/content/SharedPreferences;",Object,s[2].p(),None)?;
s[2]=env.call(Static,c"app/kabewe/engine/Library",c"keys",c"(Landroid/content/SharedPreferences;)Ljava/util/List;",Object,0,&[s[2].0])?;
env.call(Special,c"java/util/HashSet",c"<init>",c"(Ljava/util/Collection;)V",Void,s[1].p(),&[s[2].0])?;
local[14]=s[0].clone();
s[0]=local[14].clone();
s[0]=env.call(Virtual,c"java/util/HashSet",c"iterator",c"()Ljava/util/Iterator;",Object,s[0].p(),&[])?;
local[15]=s[0].clone();
block=146;
},
146=>{
s[0]=local[15].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"hasNext",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=174;continue;}
s[0]=local[15].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"next",c"()Ljava/lang/Object;",Object,s[0].p(),&[])?;
env.cast(s[0].p(),c"java/lang/String")?;
local[16]=s[0].clone();
s[0]=local[1].clone();
s[0]=env.call(Virtual,c"android/net/Uri",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
s[1]=local[2].clone();
s[1]=env.field(false,c"app/kabewe/engine/Core",c"p",c"Landroid/content/SharedPreferences;",Object,s[1].p(),None)?;
s[2]=env.alloc(c"java/lang/StringBuilder")?;
s[3]=s[2].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[3]=env.text16("tree:")?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[3]=local[16].clone();
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[2].p(),&[])?;
s[3]=env.text16("")?;
s[1]=env.call(Virtual,c"android/content/SharedPreferences",c"getString",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0,s[3].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=172;continue;}
s[0]=local[16].clone();
local[4]=s[0].clone();
block=172;
},
172=>{
block=146;continue;
},
174=>{
s[0]=local[14].clone();
s[1]=local[4].clone();
s[0]=env.call(Virtual,c"java/util/HashSet",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=207;continue;}
s[0]=local[2].clone();
s[0]=env.field(false,c"app/kabewe/engine/Core",c"p",c"Landroid/content/SharedPreferences;",Object,s[0].p(),None)?;
s[0]=env.call(Virtual,c"android/content/SharedPreferences",c"edit",c"()Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[])?;
s[1]=env.text16("groups")?;
s[2]=local[14].clone();
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putStringSet",c"(Ljava/lang/String;Ljava/util/Set;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=local[4].clone();
s[2]=env.alloc(c"java/lang/StringBuilder")?;
s[3]=s[2].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[3].p(),&[])?;
s[3]=local[13].clone();
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[3]=env.text16(" · 原图")?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[2].p(),&[s[3].0])?;
s[2]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[2].p(),&[])?;
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putString",c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("tree:")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[4].clone();
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
s[2]=local[1].clone();
s[2]=env.call(Virtual,c"android/net/Uri",c"toString",c"()Ljava/lang/String;",Object,s[2].p(),&[])?;
s[0]=env.call(Virtual,c"android/content/SharedPreferences$Editor",c"putString",c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",Object,s[0].p(),&[s[1].0,s[2].0])?;
env.call(Virtual,c"android/content/SharedPreferences$Editor",c"apply",c"()V",Void,s[0].p(),&[])?;
block=207;
},
207=>{
s[0]=int(0);
local[15]=s[0].clone();
s[0]=int(0);
local[16]=s[0].clone();
s[0]=local[10].clone();
s[0]=env.call(Virtual,c"java/util/TreeMap",c"entrySet",c"()Ljava/util/Set;",Object,s[0].p(),&[])?;
s[0]=env.call(Virtual,c"java/util/Set",c"iterator",c"()Ljava/util/Iterator;",Object,s[0].p(),&[])?;
local[17]=s[0].clone();
block=216;
},
216=>{
s[0]=local[17].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"hasNext",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=311;continue;}
s[0]=local[17].clone();
s[0]=env.call(Virtual,c"java/util/Iterator",c"next",c"()Ljava/lang/Object;",Object,s[0].p(),&[])?;
local[18]=s[0].clone();
s[0]=local[18].clone();
env.cast(s[0].p(),c"java/util/Map$Entry")?;
local[19]=s[0].clone();
block=226;
},
226=>{
s[0]=local[7].clone();
s[1]=local[19].clone();
s[1]=env.call(Virtual,c"java/util/Map$Entry",c"getValue",c"()Ljava/lang/Object;",Object,s[1].p(),&[])?;
env.cast(s[1].p(),c"android/net/Uri")?;
s[0]=env.call(Virtual,c"android/content/ContentResolver",c"openInputStream",c"(Landroid/net/Uri;)Ljava/io/InputStream;",Object,s[0].p(),&[s[1].0])?;
local[20]=s[0].clone();
block=233;
},
233=>{
s[0]=local[5].clone();
s[1]=local[2].clone();
s[2]=local[20].clone();
s[3]=local[19].clone();
s[3]=env.call(Virtual,c"java/util/Map$Entry",c"getKey",c"()Ljava/lang/Object;",Object,s[3].p(),&[])?;
env.cast(s[3].p(),c"java/lang/String")?;
s[4]=int(1);
s[1]=env.call(Virtual,c"app/kabewe/engine/Core",c"store",c"(Ljava/io/InputStream;Ljava/lang/String;Z)I",Int,s[1].p(),&[s[2].0,s[3].0,s[4].0])?;
env.call(Virtual,c"java/util/BitSet",c"set",c"(I)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[20].clone();
if s[0].p()==0{block=247;continue;}
s[0]=local[20].clone();
env.call(Virtual,c"java/io/InputStream",c"close",c"()V",Void,s[0].p(),&[])?;
block=247;
},
247=>{
block=266;continue;
},
249=>{
local[21]=s[0].clone();
s[0]=local[20].clone();
if s[0].p()==0{block=263;continue;}
block=253;
},
253=>{
s[0]=local[20].clone();
env.call(Virtual,c"java/io/InputStream",c"close",c"()V",Void,s[0].p(),&[])?;
block=256;
},
256=>{
block=263;continue;
},
258=>{
local[22]=s[0].clone();
s[0]=local[21].clone();
s[1]=local[22].clone();
env.call(Virtual,c"java/lang/Throwable",c"addSuppressed",c"(Ljava/lang/Throwable;)V",Void,s[0].p(),&[s[1].0])?;
block=263;
},
263=>{
s[0]=local[21].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
266=>{
block=271;continue;
},
268=>{
local[20]=s[0].clone();
local[15]=int(local[15].i().wrapping_add(1));
block=271;
},
271=>{
s[0]=local[16].clone();
s[1]=int(1);
s[0]=bits(s[0].i().wrapping_add(s[1].i()) as u64);
local[20]=s[0].clone();
s[0]=local[20].clone();
s[1]=int(20);
if s[1].i()==0{return Err(env.fail(c"java/lang/ArithmeticException"))}
s[0]=bits(s[0].i().wrapping_rem(s[1].i()) as u64);
if s[0].i()==0{block=283;continue;}
s[0]=local[20].clone();
s[1]=local[12].clone();
if s[0].i()!=s[1].i(){block=307;continue;}
block=283;
},
283=>{
s[0]=local[2].clone();
s[1]=local[4].clone();
s[2]=local[5].clone();
s[3]=int(1);
env.call(Static,c"app/kabewe/engine/Library",c"change",c"(Lapp/kabewe/engine/Core;Ljava/lang/String;Ljava/util/BitSet;Z)V",Void,0,&[s[0].0,s[1].0,s[2].0,s[3].0])?;
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("正在导入 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[20].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" / ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[12].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[21]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[0].clone();
s[2]=local[21].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Folder",c"bind1",c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)Ljava/lang/Runnable;",Object,0,&[s[1].0,s[2].0])?;
env.call(Virtual,c"app/kabewe/engine/Home",c"runOnUiThread",c"(Ljava/lang/Runnable;)V",Void,s[0].p(),&[s[1].0])?;
block=307;
},
307=>{
s[0]=local[20].clone();
local[16]=s[0].clone();
block=216;continue;
},
311=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("已加入 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[5].clone();
s[1]=env.call(Virtual,c"java/util/BitSet",c"cardinality",c"()I",Int,s[1].p(),&[])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" 张 · 失败 ")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[15].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16(" 张")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[3]=s[0].clone();
s[0]=env.text16("KabeFolder")?;
s[1]=local[3].clone();
s[0]=env.call(Static,c"android/util/Log",c"i",c"(Ljava/lang/String;Ljava/lang/String;)I",Int,0,&[s[0].0,s[1].0])?;
s[0]=bits(0);
block=332;
},
332=>{
block=342;continue;
},
334=>{
local[15]=s[0].clone();
s[0]=local[4].clone();
local[6]=s[0].clone();
s[0]=env.text16("未能读取文件夹，请选择含有 1 至 2048 张 JPG、PNG 或 WebP 的目录。")?;
local[3]=s[0].clone();
s[0]=local[6].clone();
local[4]=s[0].clone();
block=342;
},
342=>{
s[0]=local[3].clone();
local[15]=s[0].clone();
s[0]=local[4].clone();
local[16]=s[0].clone();
s[0]=local[0].clone();
s[1]=local[0].clone();
s[2]=local[15].clone();
s[3]=local[16].clone();
s[1]=env.call(Static,c"app/kabewe/engine/Folder",c"bind2",c"(Lapp/kabewe/engine/Home;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Runnable;",Object,0,&[s[1].0,s[2].0,s[3].0])?;
env.call(Virtual,c"app/kabewe/engine/Home",c"runOnUiThread",c"(Ljava/lang/Runnable;)V",Void,s[0].p(),&[s[1].0])?;
block=353;
},
353=>{
block=373;continue;
},
355=>{
local[12]=s[0].clone();
s[0]=local[11].clone();
if s[0].p()!=0{block=361;continue;}
s[0]=local[12].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
361=>{
s[0]=local[11].clone();
env.call(Virtual,c"android/database/Cursor",c"close",c"()V",Void,s[0].p(),&[])?;
s[0]=local[12].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
366=>{
local[13]=s[0].clone();
s[0]=local[12].clone();
s[1]=local[13].clone();
env.call(Virtual,c"java/lang/Throwable",c"addSuppressed",c"(Ljava/lang/Throwable;)V",Void,s[0].p(),&[s[1].0])?;
s[0]=local[12].clone();
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
373=>{
block=377;continue;
},
375=>{
local[7]=s[0].clone();
block=377;
},
377=>{
return Ok(bits(0));
},_=>unreachable!()}}
})();let ex=match run{Ok(v)=>return Ok(v),Err(v)=>v};
if (233..247).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=249;continue;}
if (253..256).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=258;continue;}
if (226..266).contains(&block)&&env.instance(ex.p(),c"java/lang/Exception")?{s[0]=ex;block=268;continue;}
if (207..332).contains(&block)&&env.instance(ex.p(),c"java/lang/Exception")?{s[0]=ex;block=334;continue;}
if (43..353).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=355;continue;}
if (361..366).contains(&block)&&env.instance(ex.p(),c"java/lang/Throwable")?{s[0]=ex;block=366;continue;}
if (7..373).contains(&block)&&env.instance(ex.p(),c"java/lang/Exception")?{s[0]=ex;block=375;continue;}
return Err(ex);}
})());
    ()
}
// Folder.loadAction0(Lapp/kabewe/engine/Home;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Folder_loadAction0__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 7;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 9;
                        continue;
                    }
                    block = 7;
                }
                7 => {
                    return Ok(bits(0));
                }
                9 => {
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"status", c"Landroid/widget/TextView;", Object, s[0].p(), None)?;
                    s[1] = local[1].clone();
                    env.call(Virtual, c"android/widget/TextView", c"setText", c"(Ljava/lang/CharSequence;)V", Void, s[0].p(), &[s[1].0])?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Folder.loadAction1(Lapp/kabewe/engine/Home;Ljava/lang/String;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Folder_loadAction1__Lapp_kabewe_engine_Home_2Ljava_lang_String_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = int(0);
                    env.field(false, c"app/kabewe/engine/Home", c"busy", c"Z", Bool, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"closed", c"Z", Bool, s[0].p(), None)?;
                    if s[0].i() == 0 {
                        block = 8;
                        continue;
                    }
                    return Ok(bits(0));
                }
                8 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.field(false, c"app/kabewe/engine/Home", c"notice", c"Ljava/lang/String;", Object, s[0].p(), Some(s[1].0))?;
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"tab", c"I", Int, s[0].p(), None)?;
                    if s[0].i() != 0 {
                        block = 19;
                        continue;
                    }
                    s[0] = local[0].clone();
                    s[0] = env.field(false, c"app/kabewe/engine/Home", c"library", c"Lapp/kabewe/engine/Library;", Object, s[0].p(), None)?;
                    s[1] = local[2].clone();
                    env.call(Virtual, c"app/kabewe/engine/Library", c"open", c"(Ljava/lang/String;)V", Void, s[0].p(), &[s[1].0])?;
                    block = 19;
                }
                19 => {
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Folder.lambda$loadAction2$2(Lapp/kabewe/engine/Home;Ljava/lang/String;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Folder_lambda_00024loadAction2_000242__Lapp_kabewe_engine_Home_2Ljava_lang_String_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Folder",
                        c"loadAction1",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;Ljava/lang/String;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Folder.lambda$loadAction2$1(Lapp/kabewe/engine/Home;Ljava/lang/String;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Folder_lambda_00024loadAction2_000241__Lapp_kabewe_engine_Home_2Ljava_lang_String_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 2] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 2] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Folder",
                        c"loadAction0",
                        c"(Lapp/kabewe/engine/Home;Ljava/lang/String;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
// Folder.lambda$load$0(Lapp/kabewe/engine/Home;Landroid/net/Uri;Lapp/kabewe/engine/Core;)V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Folder_lambda_00024load_000240__Lapp_kabewe_engine_Home_2Landroid_net_Uri_2Lapp_kabewe_engine_Core_2(
    env: Env,
    this: usize,
    a0: usize,
    a1: usize,
    a2: usize,
) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 3] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 3] = core::array::from_fn(|_| bits(0));
        local[0] = bits(a0 as u64);
        local[1] = bits(a1 as u64);
        local[2] = bits(a2 as u64);
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = local[0].clone();
                    s[1] = local[1].clone();
                    s[2] = local[2].clone();
                    env.call(
                        Static,
                        c"app/kabewe/engine/Folder",
                        c"loadAction2",
                        c"(Lapp/kabewe/engine/Home;Landroid/net/Uri;Lapp/kabewe/engine/Core;)V",
                        Void,
                        0,
                        &[s[0].0, s[1].0, s[2].0],
                    )?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
