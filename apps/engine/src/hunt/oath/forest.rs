//! 禁猎区和白塔。分路时说过的话、看过的灯号只属于那间屋的人。
//! 真正被同伴带回来的物件允许合并，不把另一组看见的事追记到个人履历。
use super::*;
pub(super) fn play(c:&mut Chase<'_>){
match c.round(){
38=>{
    with_allies(c,WOOD,&[LI,LEO,WARD,ANN],"白塔不在游客地图上。只有公园看护员见过它的屋顶。");
    c.shot(WOOD,"gate",WARD,LEO,"天黑后，里昂找来一个穿防雨服的老朋友。他是龙柳国家公园的看护员。他把车停在铁栅栏外，没熄火。");
    let k=c.local(WOOD,WARD,"你是龙柳国家公园的看护员，里昂认识你。你认得卫星图里的白色圆楼。昨晚一群袋鼠淌过河往外逃，路标像从土里被拔了出来。有人从禁猎区出来后失踪了。你有家人，不肯过门。",&["指给里昂看白楼，借他巡护灯","带到栅栏为止，把折断的路标指给他们看"],0);
    c.set("torch",k==0);
    c.shot(WOOD,"map",WARD,LI,if k==0{"看护员在卫星图上圈出一块白斑。进了禁猎区，沿河往上找。他把灯递给李鸿瑞，双手一直没离开铁门。"}else{"铁门里面，路标倒在泥里。看护员用手电朝河的上游晃了两下。白塔就在那里。"});
    c.shot(WOOD,"lock",WARD,LEO,"最后一个人刚过铁门，锁就在身后咔哒一声扣上。车灯迅速退远，草里只剩一地被踩扁的蛾子。");
    let mut p=vec![LEO,LI];if c.flag("saved_ann"){p.push(ANN)}c.present(WOOD,&p);
    c.shot(WOOD,"deer",LI,"","一只小鹿躺在河边。有什么蹲在旁边啃它，听见脚步，慢慢直起身。两只长耳朵竖了起来。");
}
39=>{
    let id=role(c);
    let sign=fact(c,WOOD,"巡护路标");
    intent(c,"红眼袋鼠堵住了河岸。还有东西正从树上下来。");
    c.shot(WOOD,"roo",LEO,LI,"袋鼠的眼睛在发红光。它拿前爪抹了一把嘴，露出两排又长又尖的牙。里昂举起枪，枪管上沾了一根银丝。");
    c.shot(WOOD,"web",LI,&id,if sign{"歪倒的路标立了起来，扯断一大片蛛网。树冠抖动，一只红背蜘蛛摔在路中央。"}else{"银丝在往上收。紧接着，八条长着倒钩的腿从树冠里一条条垂了下来。"});
    let a=c.ask(&id,"变异的袋鼠堵住河岸，头顶有大蜘蛛。退路的栅栏上了锁。",&["从路标底下翻过去，钻进河沟","退到树后让两个东西撞在一起","推开同伴，迎着袋鼠冲过去"],c.roll("林道",3));
    let ok=sign&&a==0||test(c,&id,"冲出蛛网",if a==1{Test::Eye}else{Test::Hands},if c.flag("torch"){13}else if a==2{-14}else{0});
    checked(c,WOOD,["roll","bait","rush"][a],&id,LI,&format!("{}{}{}",c.name(&id),["贴地滑进水沟。","猛一回身，闪到了树后。","一把推开李鸿瑞，直奔那对红眼睛。"][a],if ok{"袋鼠扑了个空，撞进蛛网。"}else{"脚下缠了几道蛛丝。带钩的长腿扫过来，衣服一下就红了。"}));
    c.shot(WOOD,"burst",LEO,"","蛛丝把两只怪物绞在了一起。袋鼠的肚子鼓得像只皮球，啪的一声炸开。树叶哗啦啦往下掉。");
    if !ok{hurt(c,&id,4)}
    shock(c,WOOD,"林中",4);
    if !c.alive().is_empty(){c.shot(WOOD,"tower",LI,LEO,"穿过最后一排树，一座白色的圆楼贴着河岸露了出来。门口有人换岗。水面上还露着半截排水口。")}
}
40=>{
    intent(c,"白塔有两条路。上面有人看守，水下那条不知通到哪一层。");
    c.shot(WOOD,"uniform",LEO,LI,"三名刚下班的守卫把外套搭在围栏上，转身进了更衣室。河边的排水口正往外吐泡。");
    c.say(WOOD,LEO,"我跟小李走地面。你们自己选。下面没信号，在里面碰头。");
    let opts=["穿上外套，跟着里昂走正门","涉水进下层，先摸清白塔的地下部分"];
    let k=routes(c,"三件守卫外套在门边，里昂和李鸿瑞准备走地面。你们可以分开，进楼后无法隔层通话。",&opts,0);
    split(c,&k,GATE,DUCT);
    c.track.stage.clear();
    let gate=witness(c,GATE);let low=witness(c,DUCT);c.set("under",!low.is_empty());
    let mut up=vec![LEO,LI,GUARD];if c.flag("saved_ann"){up.push(ANN)}
    c.track.memories.remove(GUARD);c.present(GATE,&up);
    if !gate.is_empty(){
        aim(c,GATE,"白塔的门卫在逐个清点进门的人。");
        c.shot(GATE,"pass",&gate,GUARD,"白色圆楼上没有一扇窗。刷卡机每响一声，值班室里的人就在表上画一个圈。");
        c.set("uniforms",c.here(GATE).len() as u32);
    }
    if !low.is_empty(){
        aim(c,DUCT,"跟着地下的水声，寻找楼内的通道。");
        c.shot(DUCT,"wade",&low,"","水没到膝盖。头顶传来规整的撞击声，每隔三秒一下。墙上画着箭头，朝地下二层。");
    }
}
41=>{
    let gate=witness(c,GATE);let low=witness(c,DUCT);
    if !gate.is_empty(){
        let many=c.num("uniforms")>3;
        let a=c.ask(&gate,if many{"外套只有三件，后面还有人没穿制服。保安开始清点。"}else{"门卫正在看着人头画圈。有辆运货车停在门边。"},&["表明押送伤员，要找值班医生","跟运货车进去，留意他们把东西送往哪里"],1);
        let ok=test(c,&gate,"骗过门岗",Test::Talk,if many{-25}else{12});
        c.set("gate_quiet",ok);
        if a==1{c.set("saw_tray",true)}
        checked(c,GATE,if a==1{"tray"}else{"pass"},&gate,GUARD,&format!("{}{}{}",c.name(&gate),["扶着里昂假装求医。","从货车上捧起一只银盘，顺着黄线推门。门上写着「随身物品送样本室」。"][a],if ok{"门卫头也没抬，抬起了栏杆。"}else{"栏杆抬起了。门卫却把表反过来，用笔尖压住了一个红点。"}));
        if a==1{everyone(c,GATE,"你见过门上的字。被收走的随身物品运到样本室。")}
    }
    if !low.is_empty(){
        let a=c.ask(&low,"管道尽头，铁梯通向一层。一道玻璃隔断后是地下二层的发光水池，有黑影在撞玻璃。",&["先看清黑影和玻璃上的告示","沿梯子往上，去找同伴"],0);
        c.set("pit",a==0);
        c.shot(DUCT,if a==0{"tank"}else{"ladder"},&low,"",if a==0{"黑影贴到玻璃上。一只人的手在水里长出了十几根手指。旁边有张推车转运单，随身物品送样本室。"}else{"梯子一共十一级。爬到第七级，头顶的铁盖自己开了。有人刚走，地上留下两行水脚印。"});
        if a==0{everyone(c,DUCT,"你在池子旁看到转运单，随身物品送样本室。");shock(c,DUCT,"隔断",4)}
    }
}
42=>{
    with_allies(c,TUBE,&[LI,LEO,ANN],"里昂在地下一层认出了董事长办公室。门虚掩着。");
    let id=role(c);
    c.shot(TUBE,"snore",LEO,LI,if c.num("uniforms")>0&&c.flag("under"){"两路人在试验大厅碰头。隔着一堵玻璃墙，董事长室里有人打鼾，连墙上的指针都跟着轻轻震。"}else{"里昂先到了试验大厅。玻璃墙另一边，门牌写着董事长办公室。里面有人在打鼾。"});
    c.shot(TUBE,"loop",LI,&id,"呼噜打到第五声，里面响起一声汽车喇叭。再过五声，还是那一声喇叭。这里是地下一层。");
    let a=c.ask(&id,"鼾声和喇叭声总在重复。大厅里有一排空玻璃筒。身后的门在自己合拢。",&["先跑到出口，看看能不能把门顶住","藏好绿卡，护住李鸿瑞","隔着玻璃看清椅子上到底是谁"],1);
    c.set("trap_choice",a);
    c.shot(TUBE,["brace","hide","loop"][a],&id,LI,&format!("{}{}",c.name(&id),["把金属推车卡在门缝里。铁门还在往下压，推车发出一声脆响，弯了。","把大学绿卡塞进李鸿瑞的鞋里。两人刚蹲下，门就贴着后背落了地。","望进办公室。转椅上的录音机正转着，整排玻璃筒里亮出了小队每个人的照片。"][a]));
    c.shot(TUBE,"dark",LI,LEO,"天花板传来一声轻响。李鸿瑞先扶住了墙。里昂刚喊了半个字，灯就黑了。");
}
43=>{
    with_allies(c,TUBE,&[LI,LEO,HU,ANN],"所有人醒来时都被关进了玻璃筒。门外站着李鸿瑞找了五年的人。");
    c.set("captured",true);
    c.shot(TUBE,"tube",LI,HU,"李鸿瑞睁开眼，隔着玻璃看见了黄亚健，拼命用拳头捶筒壁。隔壁的里昂看得见，听不见。");
    c.shot(TUBE,"tray",HU,LI,"所有人的随身物品都在外面的推车上。黄亚健只捡起一张毕业照。照片里，一个还没长胡子的男生站在他身边，笑得眼睛都眯起来了。");
    c.shot(TUBE,"speaker",HU,LEO,"黄亚健把照片扔回去，打开大厅广播。所有人都听得见他的声音。玻璃筒上，只有里昂的话筒被接通了。");
    let k=c.local(TUBE,HU,"你是黄亚健，也叫托尼·黄。威廉出事前通知你，他们会来。你认出里昂跟踪过自己的货车，没认出旁边留着胡茬的年轻人。你想在众人面前羞辱里昂。",&["告诉里昂，从他追货车那天起就认得他的车","拿昨晚的爆炸嘲弄他，问他这回收了多少钱"],0);
    c.shot(TUBE,"monitor",HU,LEO,if k==0{"黄亚健调出林区路口的照片。里昂的车跟在货车后面，车牌让人用红笔圈了起来。"}else{"黄亚健把昨晚大厦爆炸的画面放给里昂看。屏幕角落还有一行小字，欢迎里昂先生。"});
    if c.num("trap_choice")==2{c.shot(TUBE,"loop",LEO,HU,"里昂拿指甲刮去玻璃上的霜。他的姓名下面印着一行时间，就在一小时前。")}
    c.say(TUBE,HU,"威廉临死前还给我报了信。你们闹这么大动静，我总得备点见面礼。");
}
44=>{
    intent(c,"黄亚健只打开了里昂的玻璃筒。李鸿瑞喊破了嗓子，院长却不认识他。");
    c.shot(TUBE,"mist",HU,LEO,"红雾从里昂头顶喷下来。他撑住玻璃，朝李鸿瑞指了指喉咙。那张嘴还在动，喇叭里只剩下像吸空汽水瓶的声音。");
    let k=c.local(TUBE,LEO,"你是里昂。红雾进了自己的玻璃筒。你不能出声，保持沉默，你想趁自己还有力气，让旁边的人活下来。李鸿瑞就在隔壁。",&["用手指写下趴下两字，自己撞开外壁","把手按在靠近李鸿瑞的那一边，让他退开"],0);
    c.set("sign",k);
    c.shot(TUBE,"fog",LEO,LI,if k==0{"里昂用指头在玻璃上写了两个字，趴下。写完最后一笔，他的脸贴着那两个字慢慢滑了下去。"}else{"里昂的掌心贴上玻璃，朝外用力推了两次。李鸿瑞往后退。他的手沿着玻璃滑到了底。"});
    c.shot(TUBE,"flat",LI,LEO,"屏幕上的心电图拉成一条直线。黄亚健做了个记号，转身准备看下一筒。李鸿瑞的喇叭终于亮了。");
    c.say(TUBE,LI,"黄院长，你把脸转过来！飞行学院，二班，你看看我是谁！");
    c.say(TUBE,HU,"我带过多少学生，你叫什么名字？");
    shock(c,TUBE,"直线",8);
}
45=>{
    let id=role(c);
    intent(c,"心电图没动。里昂在长大。");
    let free=fact(c,TUBE,"应急释锁")||c.num("trap_choice")==0;
    if free{c.shot(TUBE,"release",&id,LI,if c.num("trap_choice")==0{"先前卡在门下的推车终于整个挤进滑轨。楼里响起故障警报，玻璃罩底下出现了一条缝。"}else{"应急灯逐盏转绿。玻璃罩刚升起一个手掌的高度，旁边就传来一声巨响。"})}
    c.shot(TUBE,"grow",LEO,LI,"里昂的头碰到了筒顶。人还躺在底下，脖子却一直往上长。玻璃从他额头贴着的地方裂开，密密麻麻爬满白纹。");
    let a=c.ask(&id,if free{"玻璃罩松了，刚好可以往外爬。里昂的头顶着筒壁，玻璃快碎了。"}else if c.num("sign")==0{"玻璃罩没开，筒壁就要炸裂。里昂最后在玻璃上写了趴下。"}else{"玻璃罩没开，里昂的筒壁就要炸裂。他最后的手势是让人退开。"},if free{&["趴到筒底，从缝里钻出去","等李鸿瑞先出来，替他挡一下","顶住罩子，看看能不能多撑一会儿"]}else{&["趴到筒底，用袖子护住脸","对隔壁的李鸿瑞打手势，让他趴下","背过身，等玻璃一碎就往外跑"]},0);
    c.set("shielded",a==1);
    c.shot(TUBE,"shatter",LEO,&id,"第一下，里昂撞碎了自己的玻璃。第二下，他绕过正往外跑的黄亚健，把那排关着同伴的玻璃筒全砸开了。");
    c.say(TUBE,LEO,"走！我还认得你们。快！");
    c.shot(TUBE,"breakout",LEO,LI,"第三下他没再撞人。半边墙跟着他的背一起倒了。墙外的警灯照在一张越来越大的脸上。那张脸已经认不出来了。");
    for r in c.here(TUBE) {
        let dmg=1+c.roll(&format!("玻璃/{r}"),3) as i32;
        if !free||r==id&&a==1{hurt(c,&r,(dmg-if free||r==id&&a==0{1}else{0}).max(0))}
    }
    let mut left=vec![LI];if c.flag("saved_ann"){left.push(ANN)}
    c.present(TUBE,&left);
    everyone(c,TUBE,"里昂吸入红雾后巨大化。他先砸开了所有人的玻璃，随后冲出白塔。");
}
46=>{
    intent(c,"追黄亚健前，还有时间搜一处。人手够就能分头走。");
    c.shot(TUBE,"crossroad",LI,"","黄亚健顺着红色的出口灯逃走了。左边是证物库，右边是样本室。两扇防火门都在往下落。");
    if c.flag("saw_tray")||c.flag("pit"){
        let knows=if c.flag("saw_tray"){LI}else{""};
        if !knows.is_empty(){c.say(TUBE,LI,"门口写着，收来的东西全往样本室送。咱们的药肯定也在那儿。")}
    }
    c.say(TUBE,LI,"我去挡住出口。找到东西就来，别管我！");
    let item=if c.num("vials")>0{"进样本室，找回绿瓶和随身物件"}else{"去样本室翻找是否还有备用的绿药"};
    let k=routes(c,"左边证物库堆着董事长的文件，右边样本室还有银色托盘在转。只能赶去一边，可以和同伴分头走。李鸿瑞在前面追黄亚健。",&[item,"抢出证物库的原始账册，给死去的人一个交代"],0);
    split(c,&k,SAMPLE,FILES);
    c.track.stage.clear();c.present(EXIT,&[LI]);

    let left=witness(c,FILES);
    if !left.is_empty(){
        aim(c,FILES,"把能证明黄亚健罪行的账册带出去。");
        c.shot(FILES,"files",&left,"","倒下的铁柜底下，露出那三十笔学费的原始汇款单。墙角一台碎纸机还在吞最后一摞纸。");
    }
    let right=witness(c,SAMPLE);
    if !right.is_empty(){
        aim(c,SAMPLE,"辨认装着小队物品的那只托盘。");
        c.shot(SAMPLE,"carousel",&right,"","一排排银盘还在转。角落一只破笼子动了动，伸出半截长满倒钩的腿。");
    }
}
47=>{
    let left=witness(c,FILES);let right=witness(c,SAMPLE);
    if !left.is_empty(){
        let a=c.ask(&left,"柜下有三十笔学费的汇款单，另一头的碎纸机正在销毁军用生物的运货账。一边是旧案，一边是今晚的罪证。",&["先救出柜下的学生汇款单","拉回运货账最后那页","冒险两样都拿"],2);
        let ok=a<2||test(c,&left,"带走两份证据",Test::Hands,if c.flag("receipt"){9}else{-6});
        c.set("evidence",true);c.set("bank_proof",a==0||a==2&&ok);c.set("cases",a!=0);
        checked(c,FILES,"ledger",&left,"",if a==0{"从铁柜下抢出一张纸。上面是飞行学院三十笔学费的去向，收款账户在黄亚健个人名下。"}else if a==1{"最后一张出货单还剩大半页，签字和送货日期都在。原件被塞进了衣服里。"}else if ok{"旧汇款单和新货单一起落进了背包。铁门擦着鞋跟砸到了地面。"}else{"汇款单来不及抽走，货单还在手里。那人挤过门缝，肩头留下一道血印。"});
        if !ok{hurt(c,&left,2)}
    }
    if !right.is_empty(){
        let a=c.ask(&right,"自己的物品就在银盘里。红背蜘蛛正从角落爬出来。传送带通向门外。",&["找准自己的盘子再动，别惊动蜘蛛","冲过去，抱起最近的几只盘子","先关上笼门，再叫传送带停下"],0);
        let quick=c.track.anchors.get(&right).is_some_and(|a|a.iter().any(|s|s.contains("样本室")))||c.flag("saw_tray");
        let ok=test(c,&right,"抢回物品",if a==0{Test::Eye}else{Test::Hands},if quick&&a==0{13}else if a==1{-9}else{3});
        c.set("recovered",true);
        let cracked=!ok&&a==1&&c.num("vials")>1;
        if cracked{adjust(c,"vials",-1);}
        let line=if c.num("vials")==0{"银盘里只找到手表和压皱的毕业照。备用的药柜已经被搬空。"}else if ok{"毕业照压在一只银盘下面。整只盘子被人端了回来，绿药一瓶没少。"}else if cracked{"一只银盘翻在了地上。绿药碎了一瓶。蜘蛛的长腿从头顶擦过去，剩下的药抢回来了。"}else{"绿药拿到手了。蜘蛛落到人背上，等它被甩开，地上已经多了一排血点。"};
        checked(c,SAMPLE,"recover",&right,"",line);
        if !ok{hurt(c,&right,if cracked{1}else{3})}
    }
    // 东西得有人带出那扇门，不能把一个空房间里的物件直接送到会合点。
    c.set("porter",&right);c.set("clerk",&left);
}
48=>{
    let files=!witness(c,FILES).is_empty()&&c.flag("evidence");
    let haul=!witness(c,SAMPLE).is_empty()&&c.flag("recovered");
    if files{c.set("clerk",witness(c,FILES))}
    if haul{c.set("porter",witness(c,SAMPLE))}
    c.set("evidence",files);c.set("recovered",haul);
    with_allies(c,EXIT,&[LI,HU,ANN],"出口只剩最后一道门。李鸿瑞终于追上了黄亚健。");
    if files{
        let clerk=actor(c,"clerk");
        c.shot(EXIT,"paper",&clerk,LI,&format!("{}从衣服里取出{}，交到李鸿瑞手里。",c.name(&clerk),match(c.flag("bank_proof"),c.flag("cases")){(true,true)=>"学费凭据和军用生物的货单",(true,false)=>"盖着学院公章的汇款凭据",_=>"黄亚健亲笔签过的出货单"}));
    }
    if haul&&c.num("vials")>0{
        let who=actor(c,"porter");
        c.shot(EXIT,"vials",&who,LI,&format!("{}把带回来的绿瓶一支支放进防水袋。一共{}瓶。",c.name(&who),c.num("vials")));
    }else if c.flag("saved_ann")&&c.num("vials")>0{
        c.set("recovered",true);c.set("vials",1);
        c.shot(EXIT,"vials",ANN,LI,"黑水仙最后一个赶到。别人忙着拿证据，她一个人去了样本室。手心攥得通红，松开时，里面有一瓶绿药。");
    }else{
        c.set("vials",0);c.set("recovered",true);
        c.shot(EXIT,"empty",LI,"","灯从远处一盏接一盏灭下来。没有人带出绿瓶。身后通往样本室的防火门落了锁。");
    }
    c.shot(EXIT,"feign",LI,HU,"铁门下横着一具穿白大褂的身体。李鸿瑞一步一步挪过来。那具身体的右手慢慢往衣襟里收。");
    let id=role(c);
    let a=c.ask(&id,"李鸿瑞背对着你，黄亚健倒在他脚边，右手在动。出口的铁门还开着。",&["冲过去把李鸿瑞拉回来","叫李鸿瑞小心，盯住黄亚健的右手","去关门，断了黄亚健的后路"],0);
    c.set("protect",a);
    c.set("rescuer",&id);
    c.shot(EXIT,["rush","warn","gate"][a],&id,LI,&format!("{}{}",c.name(&id),["朝李鸿瑞扑过去，指头已经搭上了他的肩。","刚喊出一个「李」字，白大褂里露出了半截枪管。","伸手按下门边的开关，老旧的马达响了一声。"][a]));
}
49=>{
    let id=actor(c,"rescuer");
    let protected=fact(c,EXIT,"铁门")||c.num("protect")==2;
    let mild=protected||c.num("protect")==0&&c.flag("shielded");
    if protected{c.shot(EXIT,"slam",LI,HU,"铁门猛地砸下。黄亚健缩回脚，手里的枪跟着偏了一下。")}
    c.shot(EXIT,"betray",HU,LI,if mild{"三声枪响。头两发打在门框，第三发打中了李鸿瑞。黄亚健愣住了，那个年轻人还在往前走。"}else{"一枪，两枪，三枪。每响一声，李鸿瑞的身子就抖一下。他硬是走到了黄亚健跟前。"});
    c.shot(EXIT,"grip",LI,HU,"李鸿瑞踢掉地上的枪，把护照翻到贴照片的那页，按在黄亚健眼前。护照上的男孩还没长胡子。");
    c.say(EXIT,LI,"你说我家没钱，不必飞了。后来你亲手把奖学金发给我，还记得吗？");
    let k=c.local(EXIT,HU,"你是黄亚健。你终于认出飞行二班那个靠奖学金上学的穷学生李鸿瑞。你当年卷走学费时还没接触大地之血。你想活命，让他怪到别人头上。",&["认出学生，拿当年给他的奖学金求情","推给教团，说如今这一切都是被逼的"],1);
    c.shot(EXIT,"portrait",HU,LI,if k==0{"黄亚健的目光停在那张旧照上，颤抖着用手指比出一个二。飞行二班。他总算想起来了。"}else{"黄亚健伸手指向塔顶的血滴徽记，连连摇头，刚才那副认不出人的神气全没了。"});
    c.say(EXIT,LI,"我爸妈来找你要钱的那年，你还没见过它们。那时候是谁逼你的？");
    c.shot(EXIT,"vengeance",LI,HU,"黄亚健把嘴张了几次，没说出一个名字。最后一声枪响过后，李鸿瑞忽然跪了下去。");
    c.set("revenge",true);c.goal("O01");
    let mut group=vec![LI];if c.flag("saved_ann"){group.push(ANN)}c.present(EXIT,&group);
    intent(c,"誓约兑现了。李鸿瑞还在流血。远处的警报声正朝港口移动。");
    let medic=c.alive().into_iter().max_by_key(|r|c.s.character(r).map_or(0,|v|v.skills.get("医疗").copied().unwrap_or(0)*3+v.attributes.observation)).unwrap_or(id);
    let a=c.ask(&medic,"李鸿瑞失血严重，还在摸口袋。眼下只有带出来的东西可以用。",&["立刻放下手头的东西救他","托住他，先听清他最后想说的话"],0);
    let bonus=if mild{13}else{-26}+if c.num("client")==1{7}else{0}+if c.num("terms")==2{6}else{0}+if c.get("ice")==medic{6}else{0};
    let save=a==0&&test(c,&medic,"紧急救护",Test::Eye,bonus);
    c.set("li_dead",!save);
    checked(c,EXIT,"tend",&medic,LI,&format!("{}{}",c.name(&medic),if save{"把他从血泊里抱起来。李鸿瑞攥住那人的手，第一句问的是，同学们的收据还在吗？"}else if a==0{"一直守在李鸿瑞身边。怀里那个人把一张沾血的银行卡推了出来，慢慢松开了手。"}else{"俯下身，听见李鸿瑞说「剩下的钱在卡里，收好」。他又轻轻喊了一声妈。"}));
    if !save{
        c.shot(EXIT,"loss",LI,&medic,"李鸿瑞的手落到地上。露在护照外面的半张返程票，被风吹得轻轻响。");
        c.present(EXIT,if c.flag("saved_ann"){&[ANN]}else{&[]});
    }
    c.shot(EXIT,"wake",&medic,"","远处一道黑影从树林里站了起来，肩膀擦断了高压线。那只手背上还有里昂的表，表带已经勒进肉里。");
    everyone(c,EXIT,"黄亚健死了。里昂变成的巨大怪物正朝港口去。");
}
_=>unreachable!()}
}
/// 第一位只公开已经说出口的打算。其余队员仍可独立同路或分开。
pub(super) fn routes(c:&mut Chase<'_>,why:&str,opts:&[&str],fallback:usize)->BTreeMap<String,usize>{
    let who=c.alive();
    let mut out=BTreeMap::new();
    if let Some((leader,rest))=who.split_first(){
        let pick=c.ask(leader,why,opts,fallback);
        out.insert(leader.clone(),pick);
        if !rest.is_empty(){out.extend(c.ask_all(rest,why,opts,1-fallback));}
    }
    out
}

