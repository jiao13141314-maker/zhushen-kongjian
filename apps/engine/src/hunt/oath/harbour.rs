//! 港口。药瓶是带到现场的实物。每瓶给十次机会，七处绿痕不可逆。
//! 分开后看不到另一边尚未执行的决定。只有海面上的变化会被两处同时看见。
use super::*;
pub(super) fn play(c:&mut Chase<'_>){
    if c.round()>50&&c.num("route")!=0{other(c);return}
    match c.round(){
50=>{
    intent(c,"去港口救人，还是先把证据送出去？只要城还在危险里，谁也回不去。");
    let evidence=c.flag("evidence")||c.flag("testimony");
    c.shot(EXIT,"radio",if c.flag("li_dead"){""}else{LI},"","看护员开着皮卡回来找人了。车载电台里有人报港口的船号。每报完一个，就停一会儿。已经有六条船没答应了。");
    let menu=if evidence{["让看护员带我们去港口，想办法拦住里昂","带上现有证据，开到斯坦福德警局求助","先把幸存者送上出城公路"]}else{["让看护员带我们去港口，想办法拦住里昂","到警局求援，手里没有能取信警方的原件","先把幸存者送上出城公路"]};
    let now=format!("黄亚健已死，里昂变成的东西正在毁掉港口。无线电说舰队拦不住它。你们有{}瓶绿药。看护员的车只来得及去一个地方。警局与公路都在相反方向。",c.num("vials"));
    let votes=c.ask_all(&c.alive(),&now,&menu,0);
    let mut totals=[0u32;3];
    for k in votes.values(){totals[*k]+=1}
    let mut choice=0;for i in 1..3{if totals[i]>totals[choice]{choice=i}}
    let id=c.alive().into_iter().find(|p|votes.get(p)==Some(&choice)).unwrap_or_else(||role(c));
    let route=if choice==0{0}else if choice==1&&evidence{3}else{4};
    c.set("route",route);
    c.shot(EXIT,"drive",&id,"",&format!("{}{}",c.name(&id),match(choice,evidence){(0,_)=>"指向港口。车子沿着里昂留下的脚印开去。每个脚印里都灌满了海水。",(1,true)=>"把证据放在膝盖上。看护员在下一个路口掉了头，开往斯坦福德警局。",(1,false)=>"请求警方接应。接线员听到通缉犯的名字就挂断了，车子被疏散车流裹上了高速。",_=>"伸手扶住伤员。车身一晃，顺着大批车流上了出城公路。"}));
}
51=>{
    with_allies(c,PORT,&[LI,ANN,GUN],"黑浪中心还有一只手，腕上戴着里昂的表。");
    c.shot(PORT,"sirens",GUN,"","码头上，船员正用脚踢开缆绳。一个穿救生衣的人拦住小队。他是岸防的操作员，来找替班的人。");
    c.shot(PORT,"leviathan",GUN,"","操作员指向海上。远远看去，像一排黑楼。探照灯从楼底照到楼顶，几百扇窗户跟着眨了一下。");
    c.shot(PORT,"tentacle",GUN,"","一艘拖船悬在半空，船底的螺旋桨还在转。那只戴表的手松开了。拖船砸进海里，整条栈桥断成两截。");
    let id=role(c);
    c.shot(PORT,"fail_fire",&id,GUN,if c.num("vials")>0{"岸上的炮声震得人耳朵发疼。黑色的伤口一眨眼就合拢了。口袋里的绿瓶还在。"}else{"每次炮响，怪物的身体都被削去一大块。一眨眼，缺口又长好了。白塔里那几支绿瓶，没能跟来。"});
    if !c.flag("li_dead"){c.say(PORT,LI,"船尾停着架直升机。我念了四年飞行，正经的乘客还没载过一个。")}
    shock(c,PORT,"巨物",20);
}
52=>{
    intent(c,"运输船要开了，岸上的操作员快撑不住了。绿药是唯一能留下伤口的东西。");
    let light=fact(c,PORT,"码头探照灯");
    c.set("light",light);
    if light{c.shot(PORT,"beam",GUN,"","灯头终于对准了海面。那只巨手的影子落在白墙上。手一抬，岸上就能看见它要打哪里。")}
    let vials=c.num("vials");c.set("charges",vials*10);c.set("attack",true);
    c.shot(PORT,"count",GUN,"",if vials>0{"操作员看见绿瓶，指给大家看海面的伤口。前六次打散的黑胶又爬了回去。得让七处伤同时合不上，才能把它留在外海。"}else{"操作员数了七个伤口。第七处刚出现，第一处已经合上。普通的炮火来不及拦住它。"});
    if vials==0{
        c.set("ending",2);
        intent(c,"没有绿药，海面上的伤口没能留到下一次齐射。");
        c.shot(PORT,"barrage",GUN,"","操作员又试了一次。整排火光从怪物身上穿过去，照亮对面的船。船还在，伤口却已经看不见了。");
        c.shot(PORT,"rise",GUN,"","堤上的人都停了手。那片海抬了起来，先高过灯塔，又高过远处的山脊。");
        c.shot(PORT,"deluge",GUN,"","潮水盖过港口。最后还亮着的，是水下那几百只眼睛。");
        c.end(false);
        return
    }
    let orders=format!("运输船正在收缆，船上有救援直升机。岸防阵地还剩一名快崩溃的操作员。手里有{vials}瓶绿药，现在可把药分给两处。要留下七处合不上的伤。你可与队友分头或同行。");
    let k=forest::routes(c,&orders,&["登运输船，从海上拦住它","留在岸防阵地，稳住操作员"],0);
    let n_ship=k.values().filter(|a|**a==0).count();
    let n_bank=k.len()-n_ship;
    let solo=n_ship==0||n_bank==0;
    let stock=10*vials;
    let afloat=if n_ship==0{0}else if solo{stock}else{(stock+1)/2};
    c.set("ship_stock",afloat);c.set("bank_stock",stock-afloat);
    if !solo&&stock>0{
        c.shot(PORT,"divide",GUN,"",&format!("趁栈桥还没彻底断开，两边分好了绿药。船上能用{afloat}次，岸上能用{}次。",stock-afloat));
    }
    split(c,&k,SHIP,BANK);
    c.track.stage.clear();
    let mut crew=Vec::new();
    let mut shore=vec![GUN];
    if !c.flag("li_dead") {if n_ship>0{crew.push(LI)}else{shore.push(LI)}}
    if c.flag("saved_ann"){if n_bank==0{crew.push(ANN)}else{shore.push(ANN)}}
    c.present(SHIP,&crew);c.present(BANK,&shore);
    let sea=witness(c,SHIP);
    if !sea.is_empty(){
        aim(c,SHIP,"船舷太低，下一道浪就会灌上甲板。");
        let ok=test(c,&sea,"请求登船",Test::Talk,if c.flag("evidence"){18}else{3});
        c.set("boarded",ok);
        checked(c,SHIP,"board",&sea,"",if ok{"水手伸手把人拉上甲板。船长让出了船头，还给他们腾出了一条救生艇。"}else{"水手不肯搭跳板。最后一道人影翻上栏杆时，船已经离岸十几米。救生艇留在了岸上。"});
    }
    if n_bank>0{
        aim(c,BANK,"守住最后的阵位。先让操作员从水里站起来。");
        c.shot(BANK,"panic",GUN,"","操作员跪在齐膝的水里，喊着一个小女孩的名字。耳机里的指挥员叫了三次他的编号，他一次也没应。");
    }
}
53|54|55=>battle(c),
56=>finish(c),
_=>unreachable!()}
}

/// 每一波先决定，再一起结算。不能因为船先出手，就让另一间屋的提示知道结果。
fn battle(c:&mut Chase<'_>){
    let wave=c.round()-53;
    let sea=witness(c,SHIP);let bank=witness(c,BANK);
    let has_ship=!sea.is_empty();let has_bank=!bank.is_empty();
    let both=has_ship&&has_bank;
    if c.num("hits")>=7{
        if has_ship{c.shot(SHIP,"undertow",&sea,"",if wave==2{"螺旋桨还在拼命转。海水却突然往后退，锈红的船底露了出来。"}else{"船长让大家抓牢栏杆。海面上的黑影停下来了。"})}
        if has_bank{c.shot(BANK,"undertow",&bank,"",if wave==2{"退潮露出了半座码头。倒在岸上的人还来不及站起来，远处就响起了雷声。"}else{"操作员摘下耳机，仰脸看着那团一动不动的东西。"})}
        return
    }
    let mut actions=vec![];
    for (id,room,ammo) in [(&sea,SHIP,"ship_stock"),(&bank,BANK,"bank_stock")]{
        if id.is_empty(){continue}
        let ship=room==SHIP;
        let who=&c.here(room);let id=&who[(wave as usize)%who.len()];
        let left=c.num(ammo);
        let mut aid=if ship{c.flag("boarded")}else{c.flag("steady")};
        if wave==0&&!ship{
            let k=c.local(BANK,GUN,"你是港口岸防操作员。小女儿半小时前已经上了疏散船，你听见海面上传来她的哭声，分不清方向。面前有人来帮忙。",&["闭眼背女儿的电话号码，确认自己还清醒，重新接手","把位置让出来，先指给来人看哪处还能用"],0);
            c.shot(BANK,"steady",GUN,id,if k==0{"操作员背到号码的最后一位，回头看了眼疏散名单。女儿的名字旁边，有个表示已离港的勾。他坐回去了。"}else{"操作员挪开半个身位，指着那排唯一还亮着的指示灯。白沫沿着他的袖口淌了下来。"});
            aid=k==0;c.set("steady",aid);
        }
        let topic=if ship{["第一道浪过去了。船正从怪物伸开的五指间穿过。","甲板开始倾斜。船长喊人把那条横在桅杆上的手臂赶下去。","船头正往下沉。最后一次机会，海上的黑影已经遮住了航标。"]}else{["海水正在倒灌。黑影朝灯塔转过身，露出了表带下面那一圈白肉。","一排吸盘爬上防波堤。操作员脚下的地面正在往海里斜。","身后一排路灯倒下去。浪头已经高过堤顶，再没有下次了。"]};
        aim(c,room,if ship{"保住运输船，让黑影离开港池。"}else{"守住岸防阵地，别让它越过防波堤。"});
        c.shot(room,["target","sweep","breaker"][wave as usize],id,"",topic[wave as usize]);
        if left==0{
            c.shot(room,"empty",id,"",if c.num("charges")==0{"没有绿药。火光散去，黑影连个缺口也没留下。"}else{"这边分到的绿药已经用完了。海风把空瓶吹得满地滚。"});
            if wave==2 {actions.push((room,id.clone(),false,0,0,true,false))}
            continue
        }
        let helicopter=ship&&!c.flag("flight")&&wave<2;
        let menu=if ship{["留在甲板上，趁它转身再打一次","冒险走到船头，多争取几次机会","派人上直升机，拿绿药飞近它，可能回不来"]}else{["和操作员互相照应，等黑影露出来","站到低处引它转向，冒险抢时间","把位置交给操作员，先把人拉离积水"]};
        let now=format!("{}你这边的绿药还够用{left}次。海面上已有{}处绿痕，要让七处伤同时合不上。",topic[wave as usize],c.num("hits"));
        let k=c.ask(id,&now,&menu[..if ship&&!helicopter{2}else{3}],0);
        if helicopter&&k==2{
            actions.push((room,id.clone(),false,0,0,false,true));
            continue
        }
        let cap=if both{2}else{4};
        let n=(cap+if k==1{1}else{0}).min(left);
        let chance=if c.flag("light"){83}else{67}+if aid{10}else{0}+if k==1{-7}else{0};
        let hits=(0..n).filter(|j|c.roll(&format!("海面{room}/{wave}/{j}"),100)<chance as usize).count() as i32;
        let danger=c.roll(&format!("浪{room}/{wave}"),100)<if k==1{72}else if aid{17}else{32};
        actions.push((room,id.clone(),aid,n,hits,danger,false));
    }
    for (room,id,aid,n,hits,danger,flight) in actions{
        if flight{pilot(c,&id);continue}
        let stock=if room==SHIP{"ship_stock"}else{"bank_stock"};
        adjust(c,stock,-n);adjust(c,"charges",-n);
        c.set("vials",(c.num("charges")+9)/10);
        if n>0{
            let total=adjust(c,"hits",hits);
            let pos=if room==SHIP{"船头"}else{"岸边"};
            let actor=if aid&&room==BANK{"和操作员一起"}else{""};
            let result=if hits==0{"黑影及时缩回海里，没留下新的绿痕。".to_owned()}else{format!("又有{hits}道绿痕留在黑影身上。海面上能看见的，一共{total}道。")};
            c.shot(room,"barrage",&id,"",&format!("{}{}守在{pos}。{result}",c.name(&id),actor));
        }
        if danger&&c.num("hits")<7{
            c.shot(room,"wave",&id,"",if room==SHIP{"一条触手擦过甲板。人被浪推得双脚离地，重重撞在缆桩上。"}else{"海水卷着几块断木冲上堤岸。最靠近海的那个人没来得及躲，被拍在了水泥墙上。"});
            hurt(c,&id,if n==0{3}else{2+c.roll(&format!("浪击{wave}{room}"),3) as i32});
        }
    }
}
fn pilot(c:&mut Chase<'_>,id:&str){
    c.set("flight",true);
    let li=!c.flag("li_dead")&&c.people(SHIP).iter().any(|p|p==LI);
    let volunteered=li&&c.local(SHIP,LI,"你是李鸿瑞，曾学过驾驶，受了重伤。甲板上的直升机还能用。里昂救你出了白塔，飞过去很可能回不来。有人准备冒这个险。",&["自己来飞，让他们留在船上","交出飞行图，留在甲板上帮忙"],0)==0;
    let who=if volunteered{LI}else{id};
    let n=c.name(who);
    let spent=c.num("ship_stock").min(10);
    adjust(c,"ship_stock",-spent);adjust(c,"charges",-spent);c.set("vials",(c.num("charges")+9)/10);
    c.shot(SHIP,"rotor",who,"",&format!("{n}带着船上分出的绿药钻进机舱。直升机离开甲板，顺着一道还没合拢的水缝升了起来。"));
    let ok=if volunteered{c.roll("最后一课",100)<76}else{test(c,id,"迎风起飞",Test::Hands,if c.flag("light"){11}else{1})&&c.roll("穿云",100)<83};
    checked(c,SHIP,"flight",who,"",if ok{"几根触手从机尾交叉扫过去。螺旋桨贴着浪尖一闪，黑暗中突然亮起大片的绿光。"}else{"机身只差一点就能钻过去。两条触手合拢，导航灯消失了。海面浮起一片扭曲的旋翼。"});
    if ok{c.set("hits",7.max(c.num("hits")))}
    if volunteered{
        c.set("li_dead",true);
        let p=c.people(SHIP);let keep=p.iter().filter(|p|*p!=LI).map(String::as_str).collect::<Vec<_>>();c.present(SHIP,&keep);
        c.shot(SHIP,"radio",id,"","驾驶舱再没回过话。最后那段呼叫里，李鸿瑞还在给起飞前的自己报学号。");
    }else if ok&&c.flag("boarded"){
        c.shot(SHIP,"rescue",id,"",&format!("船长留下的救生艇赶在大浪前捞回了{n}。人还醒着，手里死死攥着一段扯断的安全带。"));
        hurt(c,id,3)
    }else{
        c.shot(SHIP,"wake",id,"",&format!("海面上只剩下{n}扯断的安全带。岸上和船上同时呼叫，没能等到回答。"));
        c.fatal(id);
    }
}

fn finish(c:&mut Chase<'_>){
    let success=c.num("hits")>=7;
    c.set("ending",if success{1}else{2});
    let sea=witness(c,SHIP);
    let land=witness(c,BANK);
    if !sea.is_empty(){
        aim(c,SHIP,"听最后一声船笛。");
        c.shot(SHIP,"horn",&sea,"",if success{"甲板下响起一声长笛。船头自己抬了起来，像有人在水底轻轻托了一把。"}else{"船长拉响了最后一声汽笛。远处那排灯，大概是岸。接着，连那排灯也看不见了。"});
    }
    if !land.is_empty(){
        aim(c,BANK,"防波堤上最后一班岗。");
        c.shot(BANK,"helmet",GUN,&land,if success{"操作员把耳机递过来。另一头，疏散船上的女孩问，爸爸，刚才是你在放烟花吗？"}else{"操作员放下耳机。他知道女儿那条船的船号。海上没有再报过那个号码。"});
    }
    // 终章转为观众全景。位置仍保留在各自最后一站，不能把船员瞬移至岸上。
    let room=if sea.is_empty(){BANK}else{SHIP};
    if success{
        c.shot(room,"emerald","","","绿色从第七道伤口渗出来，沿着每一条裂缝蔓延。那只戴表的手举到半空，停在了那里。");
        c.shot(room,"watch","","","先落下来的是表。然后整片海面炸开。白光吞掉港口的前一刻，活着的队员听见了召回的铃声。");
        c.shot(room,"news","","","第二天的头版只留了半栏。油轮爆炸，港区封闭。军用生物制药公司从此停业。报纸上找不到一个救过这座城的人的名字。");
        c.shot(room,"epilogue","","",if c.flag("li_dead"){"结局一 · 誓约之血。回到主神空间，衣袋里还有一张毕业照。站在院长身边的男孩，仍然笑得眯着眼。"}else{"结局一 · 誓约之血。后来，三十个家庭各收到了一张明信片。底下有人用左手歪歪扭扭写下三个字，李鸿瑞。"});
    }else{
        c.shot(room,"rise","","","海水还在往那团东西里灌。三十层，五十层。灯已经照不到它的脸。地面一阵发颤，大楼的玻璃同时裂开。");
        c.shot(room,"deluge","","","海岸线上的一切被刮得干干净净。城里最后一部还在接听的电话里，有人问，怎么天黑了？");
    }
    c.end(success);
}
fn other(c:&mut Chase<'_>){
    let doc=c.num("route")==3;
    let id=role(c);
    let who=c.name(&id);
    match (doc,c.round()){
        (true,51)=>{
            with_allies(c,COPS,&[LI,ANN,CHIEF],"警局里有人愿意听。港口还剩下多少时间？");
            c.shot(COPS,"evidence",&id,CHIEF,&format!("{who}把{}摆上值班台。警员认出了通缉令上的脸，犹豫片刻，请来了局长马多里克·哈珀。",if !c.flag("evidence"){"市政厅的现场照片"}else if c.flag("bank_proof")&&c.flag("cases"){"学院汇款凭据和黄亚健签过字的出货单"}else if c.flag("bank_proof"){"飞行学院盖过章的汇款凭据"}else{"黄亚健签过字的出货单"}));
            c.shot(COPS,"dial",CHIEF,"","哈珀看完资料，接通州警察局。接线员自报姓名，玛丽·亚当斯。上司打断了他，要求立刻抓人。");
            let k=c.local(COPS,CHIEF,"你是斯坦福德警局局长哈珀。通缉犯带来的证据与你这几天发现的问题相符，但上头不听。你想借押送的名义带他们进首都。接线员玛丽还在线。",&["请玛丽留着录音，自己押送","先抄下案号，叫通缉犯上自己的车"],0);
            c.shot(COPS,"tape",CHIEF,&id,if k==0{"玛丽让哈珀挂断。桌上的录音键继续亮着。哈珀转过身，叫警员给他备车。"}else{"哈珀在收据背面写下案号，请玛丽帮他记着。然后朝门口的警员扬了扬手里的车钥匙。"});
        }
        (true,52)=>{
            with_allies(c,HWY,&[LI,ANN,CHIEF],"哈珀亲自押车。海面上的动静突然停了。");
            c.shot(HWY,"drive",CHIEF,&id,"警车开上高速。哈珀说，出了城，直接去堪培拉报案。话还没完，车里的后视镜就被海水填满了。");
            c.shot(HWY,"deluge",&id,"","车身腾空，雨刷还在左右摆动。对讲机里，玛丽还在问哈珀，明天要不要来交班。");
            c.set("ending",3);c.end(false);
        }
        (false,51)=>{
            with_allies(c,HWY,&[LI,ANN],"收费站的栏杆就在眼前，海水却已经到了脚下。");
            c.shot(HWY,"traffic",&id,"","同向三排车全堵死了。有人抱着孩子从车缝里往外跑。收费站的牌子上写着「一路平安」。");
            c.shot(HWY,"deluge",&id,"","最前面那辆车先被卷了回来。司机的脚还踩着油门，车轮在水面上飞转。黑浪沿着车顶，一路压向后车。");
            c.set("ending",4);c.end(false);
        }
        _=>{c.error=Some("没有可延后的撤离结局".into())}
    }
}

