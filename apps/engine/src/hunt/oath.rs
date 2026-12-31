//! 誓约之血。改编自 SimonNisk 的同名非商业跑团模组。剧情内容 CC BY-NC-SA 4.0。
//! 角色的台词、亲见事实与主神的观众提示分别投送。每个事件都是可单独续播的现场。
use super::*;
mod contract;
mod villa;
mod hall;
mod forest;
mod harbour;
#[cfg(test)] mod tests;
pub(super) const WORLD:&str="誓约之血";
const OFF:&str="残梦事务所";
const UNI:&str="河畔大学";
const EXH:&str="城市展厅";
const AIR:&str="犀牛停机坪";
const TOP:&str="大厦天台";
const ARC:&str="七十八层档案室";
const BOARD:&str="董事会议厅";
const ROAD:&str="女王大街";
const HALL:&str="别墅玄关";
const BED:&str="二楼卧室";
const GAR:&str="后院车库";
const CAS:&str="钻石赌场";
const VIP:&str="五号包间";
const CLUB:&str="舞池";
const BR:&str="跨河大桥";
const LAB:&str="地下书房";
const MAY:&str="市长办公室";
const YARD:&str="集装箱堆场";
const WOOD:&str="龙柳林道";
const GATE:&str="白塔正门";
const DUCT:&str="地下水道";
const TUBE:&str="试验大厅";
const FILES:&str="证物库";
const SAMPLE:&str="样本室";
const EXIT:&str="基地出口";
const PORT:&str="港口码头";
const SHIP:&str="运输船";
const BANK:&str="岸防阵地";
const COPS:&str="斯坦福德警局";
const HWY:&str="出城公路";
const LI:&str="李鸿瑞";
const BOSS:&str="马尔斯";
const KEV:&str="胖子";
const ANN:&str="黑水仙";
const LEO:&str="大师兄";
const HU:&str="黄亚健";
const CEO:&str="执行官";
const ED:&str="埃德加";
const MR:&str="市长";
const COP:&str="女警";
const SEC:&str="秘书";
const WILL:&str="威廉";
const GUARD:&str="守卫";
const WARD:&str="看护员";
const CHIEF:&str="哈珀";
const GUN:&str="操作员";
const DEEP:&str="深潜者";

pub(super) fn active(s:&EngineState)->bool {
    s.world.world_id==WORLD && s.world.world_data_version=="2.2.1"
}

pub(super) fn step(c:&mut Chase<'_>)->Result<(),String>{
    if c.alive().is_empty(){return Ok(())}
    // 不允许在换场后沿用上一幕的临时动作与演员。道具和人情另存在 props。
    c.set("face","");
    match c.round() {
        1..=12=>contract::play(c),
        13..=26=>villa::play(c),
        27..=37=>hall::play(c),
        38..=49=>forest::play(c),
        50..=56=>harbour::play(c),
        _=>return Err("誓约终章没有正确结算".into())
    }
    Ok(())
}

fn title(r:u32)->&'static str{match r{
    1..=5=>"序章 · 两份委托",6..=12=>"第一章 · 七十八层",13..=19=>"第二章 · 拉里的求救",
    20..=26=>"第三章 · 钻石赌场",27..=30=>"第四章 · 没有楼层的电梯",
    31..=37=>"第五章 · 市长的客人",38..=49=>"第六章 · 龙柳国家公园",
    50..=55=>"第七章 · 布里斯班港",_=>"终章 · 报纸上的名字"
}}
fn time(r:u32)->&'static str{match r{
    1..=3=>"周五 09:00",4=>"周五 10:15",5=>"周五 16:00",6=>"周五 18:27",7=>"周五 18:35",
    8..=9=>"周五 19:59",10..=11=>"周五 20:01",12=>"周五 20:04",13=>"周五 23:38",14..=15=>"周六 00:07",
    16..=18=>"周六 00:11",19..=20=>"周六 00:18",21..=22=>"周六 00:42",23..=25=>"周六 01:10",
    26=>"周六 01:15",27=>"周六 03:22",28..=30=>"周六 03:27",31=>"周六 09:10",32..=34=>"周六 09:13",35=>"周六 09:17",
    36..=37=>"周六 09:36",38=>"周六 18:45",39..=42=>"周六 19:05",43..=47=>"周六 21:52",48..=50=>"周六 22:03",
    51..=55=>"周六 22:21",_=>"尾声"
}}

// 只写当时观众能确认的事。不能把幕后判定或当轮其他席位的菜单放到字幕。
pub(super) fn frame(c:&Chase<'_>,room:&str,h:&mut Value){
    h["chapter"]=json!(title(c.round()));h["timeLabel"]=json!(match (c.round(),room) {
        (13,HALL)=>"周六 00:05", (20,CAS)=>"周六 00:39",
        (27,LAB)=>"周六 03:26", (31,MAY)=>"周六 09:12",
        (35,YARD)=>"周六 09:30",(50,PORT)=>"周六 22:21",
        _=>time(c.round()),
    });
    let local=c.get(&format!("focus.{room}"));
    h["intent"]=json!(if local.is_empty(){c.get("intent")}else{local});
    let face=c.get("face");
    if !face.is_empty(){h["effect"]=json!(face)}
    if c.round()>=50 && c.num("ending")>0 {h["ending"]=json!(c.num("ending"))}
    if c.flag("dispensed") && c.round()>=30 && (!c.flag("captured")||c.flag("recovered")){h["vials"]=json!(c.num("vials"))}
    if matches!(room,SHIP|BANK|PORT)&&c.flag("attack"){
        h["hits"]=json!(c.num("hits"));
        h["charges"]=json!(c.num(match room{SHIP=>"ship_stock",BANK=>"bank_stock",_=>"charges"}));
    }
    if let Some(mark)=c.track.props.get("die"){if !mark.is_null(){h["check"]=mark.clone()}}
    let san=c.here(room).into_iter().map(|id|(c.name(&id),json!(sanity(c,&id)))).collect::<serde_json::Map<_,_>>();
    h["sanity"]=Value::Object(san);
}

pub(super) fn describe(c:&Chase<'_>,id:&str,local:bool,lines:&mut Vec<String>){
    if !local{
        lines.push(format!("你在当地是残梦事务所的普通成员。残梦明面做账，暗地里替人办危险的差事，老板马尔斯把合同叫誓约。你眼下的理智还剩{}。",sanity(c,id)));
    }
    if c.flag(&format!("stun.{id}")) {
        lines.push("你还没从刚才的惊吓中缓过来，接下来一次检定容易失手。".into());
    }
}
pub(super) fn death(c:&Chase<'_>,who:&str,room:&str)->String{
    match room{
        TOP|ARC|BOARD=>format!("高楼外的风灌进耳机。队里连喊了三遍{who}，对面只剩电流声。"),
        SHIP|BANK|PORT=>format!("浪头打过来。等到水退下去，{who}再也没起来。"),
        _ if c.flag("lost_mind")=>format!("{who}的瞳孔失去了焦点。腕表上，那一行心跳读数也跟着归了零。"),
        _=>format!("{who}倒在{room}。腕表上的脉搏跳了最后一下，再也没动。")
    }
}
pub(super) fn returning(_c:&Chase<'_>,who:&str,room:&str)->String{
    match room{
        SHIP|PORT|BANK=>format!("浪把{who}拍在护栏边。手指动了动，一把抓紧了栏杆。"),
        TOP|ARC|BOARD=>format!("杂音里传来一声急促的呼吸。{who}重新抓住了安全绳。"),
        _=>format!("{who}喉咙里响了一声，终于吸进了一口气。脉搏回来了。")
    }
}
pub(super) fn judgment(c:&Chase<'_>)->&'static str{
    match c.num("ending"){
        2=>"港口最后一盏灯也熄灭了。小队没有阻止灾难，归途关闭。",
        3=>"证词传了出去，城市却没能保住。出战小队无人返回。",
        4=>"黑浪追上了出城的车。到了城界，仍然没有人能离开副本。",
        _=>"誓约没能兑现。主神收回了这支小队的返程资格。"
    }
}
pub(super) fn outro(c:&Chase<'_>)->&'static str{
    match c.num("ending"){
        2=>"结局二 · 最后一班船。那艘船没能驶出布里斯班港。",
        3=>"结局三 · 接线员。二十年后，玛丽的儿子从警局档案柜里取出了那盒录音带。",
        4=>"结局四 · 城界。第二天，从新闻地图上消失的，是整座城市。",
        _ if c.num("hits")>=7=>"结局一 · 无人生还。第七处伤口没有合拢。布里斯班得救了，但小队没能带回一名活人。",
        _ if c.flag("revenge")=>"结局二 · 港口失守。没人接起从海上打来的最后一个电话。",
        _=>"结局五 · 无人履约。残梦没再开门。那张支票过了兑现的日期。"
    }
}

// 公共现场与个人记事
fn intent(c:&mut Chase<'_>,what:&str){
    c.set("intent",what);c.track.props.retain(|k,_|!k.starts_with("focus."));
}
fn aim(c:&mut Chase<'_>,room:&str,what:&str){c.set(&format!("focus.{room}"),what)}
fn stage(c:&mut Chase<'_>,room:&str,npcs:&[&str],why:&str){
    intent(c,why);c.gather(room);c.track.stage.clear();c.present(room,npcs)
}
fn everyone(c:&mut Chase<'_>,room:&str,line:&str){
    for id in c.witnesses(room){c.seal(&id,line)}
}
fn fact(c:&mut Chase<'_>,room:&str,key:&str)->bool{
    let v=c.changed(room,key);c.close(room,key);v
}
fn pick(c:&Chase<'_>,step:usize)->String{
    let ids=c.alive();ids.get(step%ids.len().max(1)).cloned().unwrap_or_default()
}
fn actor(c:&Chase<'_>,key:&str)->String{
    let who=c.get(key);if c.living(&who){who}else{pick(c,c.round() as usize)}
}
fn witness(c:&Chase<'_>,room:&str)->String{
    c.here(room).into_iter().next().unwrap_or_default()
}
fn role(c:&Chase<'_>)->String{pick(c, (c.round()-1) as usize)}
fn adjust(c:&mut Chase<'_>,key:&str,n:i32)->i32{
    let next=c.num(key)+n;c.set(key,next);next
}
fn sanity(c:&Chase<'_>,id:&str)->i32{
    c.track.props.get(&format!("san.{id}")).and_then(Value::as_i64).map(|n|n as i32)
        .unwrap_or_else(||40+c.s.character(id).map_or(0,|p|p.attributes.will)*5)
}
fn shock(c:&mut Chase<'_>,room:&str,key:&str,sides:i32){
    let mut worst=(String::new(),0);
    for id in c.here(room){
        let dmg=1+c.roll(&format!("{key}/{id}"),sides as usize) as i32;
        let n=(sanity(c,&id)-dmg).max(0);
        c.set(&format!("san.{id}"),n);
        if dmg>4{c.set(&format!("stun.{id}"),true)}
        if n==0 {c.set("lost_mind",true);c.shot(room,"horror",&id,"",&format!("{}追着别人听不见的声音往前走，怎么叫都不肯回头。",c.name(&id)));c.fatal(&id)}
        else if dmg>worst.1 {worst=(id,dmg)}
    }
    if worst.1>4{
        let who=&worst.0;
        c.shot(room,"horror",who,"",&format!("{}两手都在抖，攥了几次才把手指收拢。",c.name(who)))
    }
}

#[derive(Clone,Copy)]
enum Test{Nerve,Eye,Hands,Talk}
fn test(c:&mut Chase<'_>,id:&str,key:&str,skill:Test,bonus:i32)->bool{
    let attr=c.s.character(id).map(|p|&p.attributes);
    let a=attr.map_or(2,|a|match skill{Test::Nerve=>a.will,Test::Eye=>a.observation,Test::Hands=>a.body,Test::Talk=>a.social});
    let talent=c.s.character(id).and_then(|p|p.skills.get(if key.contains("车"){"驾驶"}else{match skill{Test::Talk=>"谈判",Test::Eye=>"情报搜集",Test::Hands=>"强袭",Test::Nerve=>"安抚"}})).copied().unwrap_or(0)*6;
    let rattled=format!("stun.{id}");
    let cap=(34+a*10+bonus+talent-if c.flag(&rattled){14}else{0}).clamp(10,95);
    let score=1+c.roll(&format!("{}/{key}/{id}",c.round()),100) as i32;
    c.set(&rattled,false);
    c.set("die",json!({"skill":key,"who":c.name(id),"roll":score,"target":cap}));
    score<=cap
}
// 检定结果只跟结算镜头，不把骰子留到别的现场。
fn checked(c:&mut Chase<'_>,room:&str,motion:&str,id:&str,to:&str,line:&str){
    c.shot(room,motion,id,to,line);
    c.track.props.remove("die");
}
fn hurt(c:&mut Chase<'_>,id:&str,n:i32){
    if !c.living(id){return}
    let room=c.room(id);let hp=c.s.character(id).map_or(0,|p|p.status.hp);
    c.hit(id,n);
    let now=c.s.character(id).map_or(0,|p|p.status.hp).max(0);
    if now<hp&&now>0 {
        c.shot(&room,"hurt",id,"",&format!("{}疼得直不起腰，缓了一阵才勉强站稳。",c.name(id)))
    }
}
fn split(c:&mut Chase<'_>,choice:&BTreeMap<String,usize>,one:&str,two:&str){
    for id in c.alive(){c.move_to(&id,if choice.get(&id)==Some(&0){one}else{two})}
}
fn with_allies(c:&mut Chase<'_>,room:&str,allies:&[&str],why:&str){
    let people=allies.iter().copied().filter(|n|match *n{ANN=>c.flag("saved_ann"),ED=>c.flag("spared")&&!c.flag("ed_dead"),LI=>!c.flag("li_dead"),_=>true}).collect::<Vec<_>>();
    stage(c,room,&people,why)
}
fn chauffeur(c:&Chase<'_>)->String{
    c.alive().into_iter().max_by_key(|id|c.s.character(id).map_or(0,|p|p.skills.get("驾驶").copied().unwrap_or(0)*4+p.attributes.body)).unwrap_or_default()
}
fn road_choice(c:&mut Chase<'_>,id:&str,text:&str)->usize{
    c.ask(id,text,&["赶在转弯前上引桥","沿护栏走外侧，别让车尾被顶住","跟随送货车转向旧路"],c.roll("驾车",3))
}

