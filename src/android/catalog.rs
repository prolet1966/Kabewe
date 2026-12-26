use super::jni::{Kind::*, Mode::*, *};
// Catalog.browse(ILjava/lang/String;I)Ljava/util/ArrayList;
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Catalog_browse__ILjava_lang_String_2I(
    env: Env,
    this: usize,
    a0: i32,
    a1: usize,
    a2: i32,
) -> usize {
    let result=env.finish((||->R{
let mut local:[V;20]=core::array::from_fn(|_|bits(0));let mut s:[V;7]=core::array::from_fn(|_|bits(0));
local[0]=bits(a0 as u64);
local[1]=bits(a1 as u64);
local[2]=bits(a2 as u64);
let mut block=0usize;
loop{match block {
0=>{
s[0]=env.alloc(c"java/util/ArrayList")?;
s[1]=s[0].clone();
env.call(Special,c"java/util/ArrayList",c"<init>",c"()V",Void,s[1].p(),&[])?;
local[12]=s[0].clone();
s[0]=int(0);
local[13]=s[0].clone();
s[0]=local[0].clone();
s[1]=int(8);
if s[0].i()>s[1].i(){block=307;continue;}
s[0]=local[0].clone();
s[1]=int(5);
if s[0].i()!=s[1].i(){block=15;continue;}
s[0]=int(1);
block=17;continue;
},
15=>{
s[0]=int(0);
block=17;
},
17=>{
local[14]=s[0].clone();
s[0]=local[0].clone();
s[1]=int(8);
if s[0].i()!=s[1].i(){block=24;continue;}
s[0]=int(1);
block=26;continue;
},
24=>{
s[0]=int(0);
block=26;
},
26=>{
local[15]=s[0].clone();
s[0]=local[1].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"isEmpty",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=43;continue;}
s[0]=local[14].clone();
if s[0].i()!=0{block=35;continue;}
s[0]=local[15].clone();
if s[0].i()==0{block=38;continue;}
block=35;
},
35=>{
s[0]=env.text16("landscape")?;
block=40;continue;
},
38=>{
s[0]=env.text16("scenery")?;
block=40;
},
40=>{
local[6]=s[0].clone();
block=49;continue;
},
43=>{
s[0]=local[1].clone();
s[1]=int(32);
s[2]=int(95);
s[0]=env.call(Virtual,c"java/lang/String",c"replace",c"(CC)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
local[6]=s[0].clone();
block=49;
},
49=>{
s[0]=local[6].clone();
s[1]=int(6);
s[0]=env.call(Static,c"app/kabewe/engine/Policy",c"matches",c"(Ljava/lang/String;I)Z",Bool,0,&[s[0].0,s[1].0])?;
if s[0].i()!=0{block=58;continue;}
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
58=>{
s[0]=local[14].clone();
if s[0].i()==0{block=73;continue;}
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("https://safebooru.org/index.php?page=dapi&s=post&q=index&json=1&limit=12&pid=")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[2].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("&tags=")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[8]=s[0].clone();
block=115;continue;
},
73=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
local[16]=s[0].clone();
s[0]=local[15].clone();
if s[0].i()==0{block=83;continue;}
s[0]=env.text16("https://yande.re/post.json")?;
local[7]=s[0].clone();
block=93;continue;
},
83=>{
s[0]=local[0].clone();
s[1]=int(6);
if s[0].i()!=s[1].i(){block=89;continue;}
s[0]=env.text16("https://danbooru.donmai.us/posts.json")?;
block=91;continue;
},
89=>{
s[0]=env.text16("https://aibooru.online/posts.json")?;
block=91;
},
91=>{
local[7]=s[0].clone();
block=93;
},
93=>{
s[0]=local[16].clone();
s[1]=local[7].clone();
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("?limit=12&page=")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[2].clone();
s[2]=int(1);
s[1]=bits(s[1].i().wrapping_add(s[2].i()) as u64);
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("&tags=")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[15].clone();
if s[1].i()==0{block=109;continue;}
s[1]=env.text16("rating%3As+")?;
block=111;continue;
},
109=>{
s[1]=env.text16("rating%3Ag+")?;
block=111;
},
111=>{
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[8]=s[0].clone();
block=115;
},
115=>{
s[0]=env.alloc(c"org/json/JSONArray")?;
s[1]=s[0].clone();


s[4]=env.alloc(c"java/lang/StringBuilder")?;
s[5]=s[4].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[5].p(),&[])?;
s[5]=local[8].clone();
s[4]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[4].p(),&[s[5].0])?;
s[5]=local[6].clone();
s[6]=env.text16("UTF-8")?;
s[5]=env.call(Static,c"java/net/URLEncoder",c"encode",c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",Object,0,&[s[5].0,s[6].0])?;
s[4]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[4].p(),&[s[5].0])?;
s[4]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[4].p(),&[])?;
s[4]=env.call(Static,c"app/kabewe/engine/Discover",c"read",c"(Ljava/lang/String;)[B",Object,0,&[s[4].0])?;

s[2]=env.decode_utf8(s[4].p())?;
env.call(Special,c"org/json/JSONArray",c"<init>",c"(Ljava/lang/String;)V",Void,s[1].p(),&[s[2].0])?;
local[16]=s[0].clone();
block=135;
},
135=>{
s[0]=local[13].clone();
s[1]=local[16].clone();
s[1]=env.call(Virtual,c"org/json/JSONArray",c"length",c"()I",Int,s[1].p(),&[])?;
if s[0].i()>=s[1].i(){block=304;continue;}
s[0]=local[12].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"size",c"()I",Int,s[0].p(),&[])?;
s[1]=int(12);
if s[0].i()>=s[1].i(){block=304;continue;}
s[0]=local[16].clone();
s[1]=local[13].clone();
s[0]=env.call(Virtual,c"org/json/JSONArray",c"getJSONObject",c"(I)Lorg/json/JSONObject;",Object,s[0].p(),&[s[1].0])?;
local[17]=s[0].clone();
s[0]=local[14].clone();
if s[0].i()==0{block=153;continue;}
s[0]=env.text16("general")?;
local[9]=s[0].clone();
block=162;continue;
},
153=>{
s[0]=local[15].clone();
if s[0].i()==0{block=158;continue;}
s[0]=env.text16("s")?;
block=160;continue;
},
158=>{
s[0]=env.text16("g")?;
block=160;
},
160=>{
local[9]=s[0].clone();
block=162;
},
162=>{
s[0]=local[9].clone();
s[1]=local[17].clone();
s[2]=env.text16("rating")?;
s[1]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"equals",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=301;continue;}
s[0]=local[17].clone();
s[1]=local[14].clone();
if s[1].i()!=0{block=174;continue;}
s[1]=local[15].clone();
if s[1].i()==0{block=177;continue;}
block=174;
},
174=>{
s[1]=env.text16("preview_url")?;
block=179;continue;
},
177=>{
s[1]=env.text16("preview_file_url")?;
block=179;
},
179=>{
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[18]=s[0].clone();
s[0]=local[14].clone();
if s[0].i()==0{block=187;continue;}
s[0]=env.text16("file_url")?;
local[10]=s[0].clone();
block=196;continue;
},
187=>{
s[0]=local[15].clone();
if s[0].i()==0{block=192;continue;}
s[0]=env.text16("jpeg_url")?;
block=194;continue;
},
192=>{
s[0]=env.text16("large_file_url")?;
block=194;
},
194=>{
local[10]=s[0].clone();
block=196;
},
196=>{
s[0]=local[17].clone();
s[1]=local[10].clone();
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[19]=s[0].clone();
s[0]=local[14].clone();
if s[0].i()!=0{block=222;continue;}
s[0]=local[15].clone();
if s[0].i()!=0{block=222;continue;}
s[0]=local[17].clone();
s[1]=env.text16("file_size")?;
s[2]=bits(9223372036854775807);
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optLong",c"(Ljava/lang/String;J)J",Long,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=bits(16777216);
s[0]=int(if s[0].l()==s[1].l(){0}else if s[0].l() > s[1].l(){1}else{-1});
if s[0].i()>0{block=222;continue;}
s[0]=local[17].clone();
s[1]=env.text16("file_url")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
s[1]=int(7);
s[0]=env.call(Static,c"app/kabewe/engine/Policy",c"matches",c"(Ljava/lang/String;I)Z",Bool,0,&[s[0].0,s[1].0])?;
if s[0].i()==0{block=222;continue;}
s[0]=local[17].clone();
s[1]=env.text16("file_url")?;
s[0]=env.call(Virtual,c"org/json/JSONObject",c"getString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[19]=s[0].clone();
block=222;
},
222=>{
s[0]=local[14].clone();
if s[0].i()==0{block=228;continue;}
s[0]=env.text16("https://safebooru.org/")?;
local[11]=s[0].clone();
block=238;continue;
},
228=>{
s[0]=local[0].clone();
s[1]=int(6);
if s[0].i()!=s[1].i(){block=234;continue;}
s[0]=env.text16("https://cdn.donmai.us/")?;
block=236;continue;
},
234=>{
s[0]=env.text16("https://cdn.aibooru.download/")?;
block=236;
},
236=>{
local[11]=s[0].clone();
block=238;
},
238=>{
s[0]=local[18].clone();
s[1]=local[15].clone();
if s[1].i()==0{block=244;continue;}
s[1]=env.text16("https://assets.yande.re/data/preview/")?;
block=246;continue;
},
244=>{
s[1]=local[11].clone();
block=246;
},
246=>{
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=301;continue;}
s[0]=local[15].clone();
if s[0].i()==0{block=253;continue;}
s[0]=env.text16("https://files.yande.re/")?;
local[11]=s[0].clone();
block=253;
},
253=>{
s[0]=local[19].clone();
s[1]=local[11].clone();
s[0]=env.call(Virtual,c"java/lang/String",c"startsWith",c"(Ljava/lang/String;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=301;continue;}
s[0]=local[19].clone();
s[1]=int(7);
s[0]=env.call(Static,c"app/kabewe/engine/Policy",c"matches",c"(Ljava/lang/String;I)Z",Bool,0,&[s[0].0,s[1].0])?;
if s[0].i()==0{block=301;continue;}
s[0]=local[12].clone();
s[1]=env.alloc(c"app/kabewe/engine/Discover$Item")?;
s[2]=s[1].clone();
s[3]=env.alloc(c"java/lang/StringBuilder")?;
s[4]=s[3].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[4].p(),&[])?;
s[4]=env.field(true,c"app/kabewe/engine/Catalog",c"names",c"[Ljava/lang/String;",Object,0,None)?;
s[5]=local[0].clone();
s[6]=int(5);
s[5]=bits(s[5].i().wrapping_sub(s[6].i()) as u64);
s[4]=env.at(Object,s[4].p(),s[5].i(),None)?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=env.text16(" #")?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=local[17].clone();
s[5]=env.text16("id")?;
s[4]=env.call(Virtual,c"org/json/JSONObject",c"getLong",c"(Ljava/lang/String;)J",Long,s[4].p(),&[s[5].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(J)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=env.text16(" · ")?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[4]=local[17].clone();
s[5]=local[14].clone();
if s[5].i()!=0{block=287;continue;}
s[5]=local[15].clone();
if s[5].i()==0{block=290;continue;}
block=287;
},
287=>{
s[5]=env.text16("tags")?;
block=292;continue;
},
290=>{
s[5]=env.text16("tag_string")?;
block=292;
},
292=>{
s[4]=env.call(Virtual,c"org/json/JSONObject",c"optString",c"(Ljava/lang/String;)Ljava/lang/String;",Object,s[4].p(),&[s[5].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[3].p(),&[s[4].0])?;
s[3]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[3].p(),&[])?;
s[4]=local[18].clone();
s[5]=local[19].clone();
env.call(Special,c"app/kabewe/engine/Discover$Item",c"<init>",c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",Void,s[2].p(),&[s[3].0,s[4].0,s[5].0])?;
s[0]=env.call(Virtual,c"java/util/ArrayList",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
block=301;
},
301=>{
local[13]=int(local[13].i().wrapping_add(1));
block=135;continue;
},
304=>{
s[0]=local[12].clone();
return Ok(s[0].clone());
},
307=>{
s[0]=local[0].clone();
block=match s[0].i(){9=>310,10=>338,11=>348,12=>376,13=>386,_=>396};continue;
},
310=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("https://wallpaperscraft.com/catalog/anime")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[2].clone();
if s[1].i()!=0{block=320;continue;}
s[1]=env.text16("")?;
block=331;continue;
},
320=>{
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("/page")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[2].clone();
s[3]=int(1);
s[2]=bits(s[2].i().wrapping_add(s[3].i()) as u64);
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
block=331;
},
331=>{
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[3]=s[0].clone();
s[0]=env.text16("src=\"(https://images[.]wallpaperscraft[.]com/image/single/[a-zA-Z0-9_-]+_300x168[.]jpg)\" alt=\"([^\"]+)\"")?;
local[4]=s[0].clone();
block=401;continue;
},
338=>{
s[0]=local[2].clone();
s[1]=int(12);
s[0]=bits(s[0].i().wrapping_mul(s[1].i()) as u64);
local[13]=s[0].clone();
s[0]=env.text16("https://wallspic.com/tag/anime")?;
local[3]=s[0].clone();
s[0]=env.text16("\"description\":\"([^\"]+)\",\"datePublished\":\"[^\"]+\",\"contentUrl\":\"(https://img[0-9][.]wallspic[.]com/crops/[^\"]+[.]jpg)\".{0,180}?\"contentUrl\":\"(https://img[0-9][.]wallspic[.]com/previews/[^\"]+[.]jpg)\"")?;
local[4]=s[0].clone();
block=401;continue;
},
348=>{
s[0]=env.alloc(c"java/lang/StringBuilder")?;
s[1]=s[0].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[1].p(),&[])?;
s[1]=env.text16("https://e-shuushuu.net/")?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[2].clone();
if s[1].i()!=0{block=358;continue;}
s[1]=env.text16("")?;
block=369;continue;
},
358=>{
s[1]=env.alloc(c"java/lang/StringBuilder")?;
s[2]=s[1].clone();
env.call(Special,c"java/lang/StringBuilder",c"<init>",c"()V",Void,s[2].p(),&[])?;
s[2]=env.text16("?page=")?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[2]=local[2].clone();
s[3]=int(1);
s[2]=bits(s[2].i().wrapping_add(s[3].i()) as u64);
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(I)Ljava/lang/StringBuilder;",Object,s[1].p(),&[s[2].0])?;
s[1]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[1].p(),&[])?;
block=369;
},
369=>{
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"append",c"(Ljava/lang/String;)Ljava/lang/StringBuilder;",Object,s[0].p(),&[s[1].0])?;
s[0]=env.call(Virtual,c"java/lang/StringBuilder",c"toString",c"()Ljava/lang/String;",Object,s[0].p(),&[])?;
local[3]=s[0].clone();
s[0]=env.text16("url:\"(https://cdn[.]e-shuushuu[.]net/fullsize/([0-9-]+)[.](?:jpg|png|webp))\",thumbnail_url:\"(https://cdn[.]e-shuushuu[.]net/thumbs/[0-9-]+[.]webp)\"")?;
local[4]=s[0].clone();
block=401;continue;
},
376=>{
s[0]=local[2].clone();
s[1]=int(12);
s[0]=bits(s[0].i().wrapping_mul(s[1].i()) as u64);
local[13]=s[0].clone();
s[0]=env.text16("https://manyacg.top/")?;
local[3]=s[0].clone();
s[0]=env.text16("src=\"(https://cdn[.]manyacg[.]top/[A-Za-z0-9/_-]+_thumb[.]avif)\" alt=\"([^\"]+)\"")?;
local[4]=s[0].clone();
block=401;continue;
},
386=>{
s[0]=local[2].clone();
s[1]=int(12);
s[0]=bits(s[0].i().wrapping_mul(s[1].i()) as u64);
local[13]=s[0].clone();
s[0]=env.text16("https://theanimegallery.com/")?;
local[3]=s[0].clone();
s[0]=env.text16("src=\"(https://cdn[.]theanimegallery[.]com/theanimegallery/[A-Za-z0-9_-]+[.]webp)\" alt=\"([^\"]+)\"")?;
local[4]=s[0].clone();
block=401;continue;
},
396=>{
s[0]=env.alloc(c"java/io/IOException")?;
s[1]=s[0].clone();
env.call(Special,c"java/io/IOException",c"<init>",c"()V",Void,s[1].p(),&[])?;
return Err(if s[0].p()==0{env.fail(c"java/lang/NullPointerException")}else{s[0].clone()});
},
401=>{
s[0]=local[4].clone();
s[0]=env.call(Static,c"java/util/regex/Pattern",c"compile",c"(Ljava/lang/String;)Ljava/util/regex/Pattern;",Object,0,&[s[0].0])?;


s[3]=local[3].clone();
s[3]=env.call(Static,c"app/kabewe/engine/Discover",c"read",c"(Ljava/lang/String;)[B",Object,0,&[s[3].0])?;

s[1]=env.decode_utf8(s[3].p())?;
s[0]=env.call(Virtual,c"java/util/regex/Pattern",c"matcher",c"(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;",Object,s[0].p(),&[s[1].0])?;
local[14]=s[0].clone();
s[0]=env.alloc(c"java/util/HashSet")?;
s[1]=s[0].clone();
env.call(Special,c"java/util/HashSet",c"<init>",c"()V",Void,s[1].p(),&[])?;
local[15]=s[0].clone();
block=416;
},
416=>{
s[0]=local[14].clone();
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"find",c"()Z",Bool,s[0].p(),&[])?;
if s[0].i()==0{block=523;continue;}
s[0]=local[12].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"size",c"()I",Int,s[0].p(),&[])?;
s[1]=int(12);
if s[0].i()>=s[1].i(){block=523;continue;}
s[0]=local[14].clone();
s[1]=local[0].clone();
s[2]=int(10);
if s[1].i()!=s[2].i(){block=430;continue;}
s[1]=int(1);
block=432;continue;
},
430=>{
s[1]=int(2);
block=432;
},
432=>{
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
s[1]=env.text16("Preview wallpaper ")?;
s[2]=env.text16("")?;
s[0]=env.call(Virtual,c"java/lang/String",c"replace",c"(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
local[16]=s[0].clone();
s[0]=local[0].clone();
s[1]=int(10);
if s[0].i()==s[1].i(){block=444;continue;}
s[0]=local[0].clone();
s[1]=int(11);
if s[0].i()!=s[1].i(){block=449;continue;}
block=444;
},
444=>{
s[0]=local[14].clone();
s[1]=int(3);
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
block=453;continue;
},
449=>{
s[0]=local[14].clone();
s[1]=int(1);
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
block=453;
},
453=>{
local[17]=s[0].clone();
s[0]=local[0].clone();
s[1]=int(10);
if s[0].i()==s[1].i(){block=476;continue;}
s[0]=local[0].clone();
s[1]=int(11);
if s[0].i()!=s[1].i(){block=465;continue;}
s[0]=local[14].clone();
s[1]=int(1);
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
block=473;continue;
},
465=>{
s[0]=local[17].clone();
s[1]=env.text16("_300x168.jpg")?;
s[2]=env.text16("_1920x1080.jpg")?;
s[0]=env.call(Virtual,c"java/lang/String",c"replace",c"(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
s[1]=env.text16("_thumb.avif")?;
s[2]=env.text16("_regular.webp")?;
s[0]=env.call(Virtual,c"java/lang/String",c"replace",c"(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0,s[2].0])?;
block=473;
},
473=>{
local[5]=s[0].clone();
block=481;continue;
},
476=>{
s[0]=local[14].clone();
s[1]=int(2);
s[0]=env.call(Virtual,c"java/util/regex/Matcher",c"group",c"(I)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
local[5]=s[0].clone();
block=481;
},
481=>{
s[0]=local[16].clone();
s[1]=env.field(true,c"java/util/Locale",c"ROOT",c"Ljava/util/Locale;",Object,0,None)?;
s[0]=env.call(Virtual,c"java/lang/String",c"toLowerCase",c"(Ljava/util/Locale;)Ljava/lang/String;",Object,s[0].p(),&[s[1].0])?;
s[1]=local[1].clone();
s[2]=env.field(true,c"java/util/Locale",c"ROOT",c"Ljava/util/Locale;",Object,0,None)?;
s[1]=env.call(Virtual,c"java/lang/String",c"toLowerCase",c"(Ljava/util/Locale;)Ljava/lang/String;",Object,s[1].p(),&[s[2].0])?;
s[0]=env.call(Virtual,c"java/lang/String",c"contains",c"(Ljava/lang/CharSequence;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=521;continue;}
s[0]=local[15].clone();
s[1]=local[5].clone();
s[0]=env.call(Virtual,c"java/util/HashSet",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
if s[0].i()==0{block=521;continue;}
s[0]=local[13].clone();
s[1]=int(1);
s[0]=bits(s[0].i().wrapping_sub(s[1].i()) as u64);
local[18]=s[0].clone();
s[0]=local[13].clone();
if s[0].i()>0{block=518;continue;}
s[0]=env.alloc(c"app/kabewe/engine/Discover$Item")?;
s[1]=s[0].clone();
s[2]=local[16].clone();
s[3]=local[17].clone();
s[4]=local[5].clone();
env.call(Special,c"app/kabewe/engine/Discover$Item",c"<init>",c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",Void,s[1].p(),&[s[2].0,s[3].0,s[4].0])?;
local[19]=s[0].clone();
s[0]=local[0].clone();
s[1]=int(12);
if s[0].i()!=s[1].i(){block=513;continue;}
s[0]=local[19].clone();
s[1]=local[5].clone();
env.field(false,c"app/kabewe/engine/Discover$Item",c"alternate",c"Ljava/lang/String;",Object,s[0].p(),Some(s[1].0))?;
block=513;
},
513=>{
s[0]=local[12].clone();
s[1]=local[19].clone();
s[0]=env.call(Virtual,c"java/util/ArrayList",c"add",c"(Ljava/lang/Object;)Z",Bool,s[0].p(),&[s[1].0])?;
s[0]=bits(0);
block=518;
},
518=>{
s[0]=local[18].clone();
local[13]=s[0].clone();
block=521;
},
521=>{
block=416;continue;
},
523=>{
s[0]=local[12].clone();
return Ok(s[0].clone());
},_=>unreachable!()}}
})());
    result as usize
}
// Catalog.rustStatic()V
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Catalog_rustStatic__(env: Env, this: usize) -> () {
    let result = env.finish((|| -> R {
        let mut local: [V; 0] = core::array::from_fn(|_| bits(0));
        let mut s: [V; 4] = core::array::from_fn(|_| bits(0));
        let mut block = 0usize;
        loop {
            match block {
                0 => {
                    s[0] = int(9);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("Safebooru")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("Danbooru")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("AIBooru")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("Yande.re")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(4);
                    s[3] = env.text16("WallpapersCraft")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(5);
                    s[3] = env.text16("Wallspic")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(6);
                    s[3] = env.text16("E-Shuushuu")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(7);
                    s[3] = env.text16("ManyACG")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(8);
                    s[3] = env.text16("TheAnimeGallery")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Catalog", c"names", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    s[0] = int(9);
                    s[0] = env.array(Object, s[0].i(), Some(c"java/lang/String"))?;
                    s[1] = s[0].clone();
                    s[2] = int(0);
                    s[3] = env.text16("全年龄插画，默认 landscape")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(1);
                    s[3] = env.text16("普通分级插画，默认 scenery")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(2);
                    s[3] = env.text16("AI 插画 · 普通分级，默认 scenery")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(3);
                    s[3] = env.text16("安全分级插画，默认 landscape")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(4);
                    s[3] = env.text16("动漫壁纸 · 1920 × 1080")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(5);
                    s[3] = env.text16("动漫壁纸 · 含竖屏")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(6);
                    s[3] = env.text16("近期插画 · 可按编号筛选")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(7);
                    s[3] = env.text16("首页插画 · 保存 WebP 预览，优先加载 AVIF 缩略图")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    s[1] = s[0].clone();
                    s[2] = int(8);
                    s[3] = env.text16("首页精选 · 保存公开 WebP 图片")?;
                    env.at(Object, s[1].p(), s[2].i(), Some(s[3].0))?;
                    env.field(true, c"app/kabewe/engine/Catalog", c"tips", c"[Ljava/lang/String;", Object, 0, Some(s[0].0))?;
                    return Ok(bits(0));
                }
                _ => unreachable!(),
            }
        }
    })());
    ()
}
