//! 别墅里的决定会一路跟到大学和市政厅。陌生人说出的承诺不自动成为事实。
use super::*;
pub(super) fn play(c:&mut Chase<'_>){
match c.round(){
13=>{
    stage(c,OFF,&[BOSS,LI,ANN,KEV],"行动失败了。另一个雇主拉里突然发来求救。");
    c.shot(OFF,"phone",BOSS,LI,"快到半夜，马尔斯把手机推过桌面。纳米公司的老板拉里刚刚发来一条消息。");
    c.shot(OFF,"message",BOSS,KEV,"屏幕上的字停在半句话。救命，他在我家。这个怪物会变……再往下，只有四条撤回记录。");
    c.say(OFF,BOSS,"大楼一炸，我就让拉里想别的办法找黄亚健。他说要请个老朋友来家里。");
    c.shot(OFF,"pack",LI,BOSS,"胖子抓起车钥匙。李鸿瑞已经站在门口，马尔斯伸手要拦，这回却被他推开了。");
    let k=c.local(OFF,LI,"你是李鸿瑞，读过飞行学院，后来服过两年兵役。黄亚健卷走学费，父母追债后遇害。你要亲口问他为何这么做。老板打算再把你留在这儿。",&["用解约逼他同意你跟车","说明你服过役，能帮忙照顾伤员","摊开同学的名单，坚持自己去认人"],0);
    c.set("client",k);
    c.shot(OFF,"keys",LI,BOSS,["李鸿瑞压住合同的签字栏，作势要撕。马尔斯叹了口气，给他让了路。","听说李鸿瑞服过役，马尔斯把急救包塞进他怀里，交代他跟紧小队。","三十个名字递到马尔斯眼前。他没再拦，只说别一个人行动。"][k]);
    everyone(c,OFF,"老板马尔斯留守残梦。拉里家出了事，李鸿瑞这次坚持跟车。大师兄里昂仍在外面查案。");
    stage(c,HALL,&[LI,KEV,ANN],"拉里的别墅停电了。得看清门后是谁。");
    c.shot(HALL,"arrive",LI,KEV,"车到门口，门铃没人答。李鸿瑞试了一下玄关的开关，灯没亮。");
}
14=>{
    let id=role(c);
    c.shot(HALL,"door",&id,ANN,"富人区整条街都停了电。拉里家的钢门比银行金库还厚，轻轻一推却开了。锁舌完好。");
    c.say(HALL,ANN,"先别进。门上有十几个摄像头，拉里看得见来的是谁。");
    let lit=fact(c,HALL,"玄关照明");
    let a=c.ask(&id,"门锁上没留下破坏的痕迹。门缝下有暗红色的水。你先看哪里？",&["从侧面照亮门后","先认门口的访客登记","听房子里面还有没有人"],1);
    let ok=lit||a==0;
    c.set("guestbook",a==1);
    c.track.memories.remove(GUARD);
    c.present(HALL,&[LI,KEV,ANN,GUARD]);
    c.shot(HALL,"fall",GUARD,&id,if ok{"一道光扫过门背。小队及时避开，倒下来的保安砸碎了门口的花盆。"}else{"门刚开到一半，一名保安就从里面倒了出来。制服还扣得整整齐齐，领口上面却什么也没有。"});
    c.present(HALL,&[LI,KEV,ANN]);
    if a==1{c.shot(HALL,"ledger",&id,LI,"登记簿上最后一个访客叫艾瑞克·托普。备注栏里是拉里自己写的两个字，老友。");everyone(c,HALL,"你看见拉里的来访登记。最后进门的人是艾瑞克·托普。")}
    if !ok{shock(c,HALL,"门后",6)}
    c.shot(HALL,"stairs",KEV,ANN,"厨房的汤还在冒热气。唱片跳针的声音从二楼传来，每隔几秒，都是同一个小节。");
}
15=>{
    stage(c,BED,&[LI,KEV,ANN],"拉里没能等到救援。凶手可能还在这间卧室里。");
    let id=role(c);let n=c.name(&id);
    c.shot(BED,"lamp",ANN,KEV,"黑水仙掀起床罩。拉里和妻子并排躺着，两人脖子上都有一圈勒痕。胖子摸了摸他们的手，还是暖的。");
    c.say(BED,KEV,"窗户从里面插着。上来的路就一条，咱们没碰见别人。");
    let a=c.ask(&id,"地上的血只有我们刚才踩出的脚印。窗内插销没开，床头上方有滴水声。",&["抬头看床正上方的天花板","检查床边的唱机和访客遗物","叫所有人背靠背站住"],2);
    let seen=a==0||a==2&&c.flag("guestbook");c.set("seen",seen);
    c.shot(BED,if seen{"ceiling"}else{"drip"},&id,ANN, &if seen{format!("{n}抬高了手电。整片天花板都在往下垂。光柱一碰到它，几十只眼睛同时合上。")}else if a==1{format!("{n}刚从唱机旁拿起一张大学教工证，一团黑胶就滴到了黑水仙的肩上。")}else{"房间里又响了一声。胖子抹掉脖子上的一滴水，张开掌心，水里竟然有一只眼睛。".into()});
    c.shot(BED,"control",ANN,KEV,"黑水仙举枪瞄准天花板。她突然说了声「别」，枪口却一点点转向了身边的胖子。");
    shock(c,BED,"天花板",6);
    c.say(BED,ANN,"凯文，趴下！我的手不听使唤了！");
}
16=>{
    intent(c,"黑水仙的手被控制了。她想放下枪，却做不到。");
    let id=role(c);let n=c.name(&id);
    let a=c.ask(&id,"黑水仙明明在喊凯文趴下，手指却扣在扳机上。胖子凯文正要伸手拦她。",&["扑向胖子，把他撞开","按住黑水仙的手，喊她的本名艾妮","退到床后，等她一转身就还击"],c.roll("枪口",3));
    let rescue=c.flag("seen")&&a==0&&test(c,&id,"抢在枪响之前",Test::Hands,-23);
    c.set("kev_saved",rescue);
    if rescue{
        checked(c,BED,"push",&id,KEV,&format!("{n}早看见了头顶的东西，撞开胖子。枪声震得窗框发响。胖子的肩膀全是血，胸口还在起伏。"));
    }else{
        checked(c,BED,"friendly",ANN,KEV,"枪比人快。胖子倒在黑水仙脚下，嘴动了两下。她刚才替他扶正的那副眼镜，滚到了床底。");
        c.shot(BED,"loss",ANN,KEV,"胖子没了呼吸。黑水仙的眼泪落到了枪托上，枪口却还在找下一个人。");
        c.present(BED,&[LI,ANN]);shock(c,BED,"误杀",6);
    }
    let save=a==1||rescue||a==0&&c.flag("seen");c.set("saved_ann",save);
    if save{
        c.shot(BED,"restrain",&id,ANN,&format!("{n}扣住她的手腕，一声一声叫她艾妮。她的食指终于松了，整个人倒在床边。"));
    }else{
        c.shot(BED,"crossfire",&id,ANN,&format!("第二声枪响。{n}还活着，黑水仙却倒下了。直到最后一刻，她都在用左手把枪口往上抬。"));
        c.present(BED,&[LI]);hurt(c,&id,2);
    }
    let story=if rescue{format!("{n}撞开了胖子。有人操纵黑水仙开枪，胖子受了伤。")}else{"有东西强迫黑水仙向她的男友胖子开枪。胖子死了。".into()};
    everyone(c,BED,&story);
    if save{c.shot(BED,"kneel",LI,ANN,if rescue{"李鸿瑞把昏过去的两个人拖到了衣柜后面。胖子的血已经浸透了外套。"}else{"李鸿瑞把昏过去的黑水仙拖到衣柜后面，拿床单盖住了胖子的脸。"})}
}
17=>{
    intent(c,"天花板上的东西变回了人。李鸿瑞还在往前走。");
    c.present(BED,&[LI,ED]);
    c.shot(BED,"form",ED,LI,"天花板上的黑胶落到地上，聚成一个白发老人。一副细框眼镜最后才从脸上长出来。");
    c.say(BED,ED,"我让她停手，没想过她会扣扳机。听我一句，别去找黄亚健。");
    c.shot(BED,"command",ED,LI,"老人抬手。屋里的人像被钉住了一样，只有李鸿瑞还能往前走。老人连说了三遍「停下」。一步也没拦住。");
    c.shot(BED,"slash",LI,ED,"李鸿瑞一刀刺进老人肩膀。那只手垂了下来，小队终于又能动了。老人的血顺着袖口往上爬。");
    c.say(BED,LI,"你在拉里家里，到底干了什么？");
    c.say(BED,ED,"是我杀的。有人能借我的手杀人，就像刚才我借了她的手。我叫埃德加。");
    if c.flag("alumni")||c.flag("guestbook"){
        c.shot(BED,"compare",ED,LI,"李鸿瑞捡起掉在地上的教工证。照片上的老人就是埃德加，证件上印的却是托普教授。");
    }
    everyone(c,BED,"杀拉里的埃德加能够操纵人的身体，但李鸿瑞不受影响。");
}
18=>{
    intent(c,"杀害拉里的凶手知道黄亚健的秘密。带走他，还是在这里了结？");
    let id=role(c);
    let k=c.local(BED,ED,"你是埃德加，假名托普。你杀了拉里，想摆脱强迫你杀人的东西。只有大学的密室能隔绝它的偷听，走出这里前不能说幕后身份。李鸿瑞能伤到你，你已重伤，只求他们留你一命。",&["交出大学的门卡，求他们带你去那里","把卡给不怕你控制的李鸿瑞","先承认拉里请你来对付黄亚健，再谈条件"],1);
    c.shot(BED,"card",ED,LI,["埃德加把一张绿色门卡推到床沿，李鸿瑞伸手接住。卡上写着布里斯班大学，背面刻着一行小字，电梯里刷。","埃德加把绿色门卡塞进李鸿瑞手里，指着上面印的大学校徽。","拉里没等到他请的帮手。帮手正是杀他的人。埃德加拿出大学门卡，递给了李鸿瑞。"][k]);
    c.say(BED,ED,"去大学。在中间那部电梯里刷卡。在这儿我说什么，它们都听得见。");
    let a=c.ask(&id,"他承认杀了拉里，能够控制人。李鸿瑞是唯一不受影响的人。楼下有警车。这是去找黄亚健的唯一一个活口。",&["让李鸿瑞押他上车，去核实说法","把人捆住带上，先把门卡分开保管","杀了他，只拿走门卡"],0);
    c.set("spared",a!=2);
    c.shot(BED,if a==2{"loss"}else{"bind"},&id,ED,&format!("{}{}",c.name(&id),["收了刀，示意李鸿瑞看紧埃德加。","把老人双腕捆在一起，门卡交给李鸿瑞。","没给老人再开口的机会。枪声过后，老人化成一摊黑胶。李鸿瑞攥紧了先前递来的绿卡。"][a]));
    if a==2{c.present(BED,&[LI]);c.set("ed_dead",true)}
    c.shot(BED,"siren",LI,"","蓝光打在窗帘上。李鸿瑞往外看了一眼。五辆警车，没人喊话，所有人都仰着头盯着这扇窗。");
}
19=>{
    with_allies(c,GAR,&[LI,ANN,ED],"残梦失联。外出查案的大师兄让小队去钻石赌场。");
    if c.flag("kev_saved"){c.shot(GAR,"phone",LI,"","车库后面有家私立诊所。李鸿瑞刚把胖子交给急诊医生，医生就让人腾出了手术室。")}
    c.shot(GAR,"message",LI,"","没人接事务所的电话。传呼机却亮了。发信的是残梦派出去查案的里昂，大家都叫他大师兄。");
    c.shot(GAR,"phone",LI,"","里昂发来了两句话。警察里有假货，别回公司。去钻石赌场，人多，五号包间见。");
    if c.flag("saved_ann"){
        c.shot(GAR,"breath",ANN,LI,"颠下最后一级台阶时，黑水仙醒了。她摸了摸自己的右手，又去看左手。两只手都能动。");
        let k=c.local(GAR,ANN,if c.flag("kev_saved"){"你是黑水仙艾妮。你刚被人控制，开枪打伤了男友凯文。他在诊所接受救治。你还能行动，恐惧再次失控。"}else{"你是黑水仙艾妮。你失去手的控制，亲手打死男友凯文。你怕再次失控，也想报仇。"},&["把枪交给同伴，留下来帮他们开车","留在后街，把证据寄给凯文的家人"],0);
        if k==1 {c.shot(GAR,"paper",ANN,LI,"黑水仙摘下耳机，把它仔细放好。她留在了后街。");c.set("saved_ann",false);c.set("ann_post",true);c.present(GAR,if c.flag("spared"){&[LI,ED]}else{&[LI]})}
        else{c.shot(GAR,"keys",ANN,LI,"黑水仙交出了枪，接过车钥匙。她握方向盘的时候，两只手还在抖。")}
    }
    let id=role(c);
    let a=c.ask(&id,"老板没接电话。里昂叫你直接去赌场。来接应的大师兄本人还没露面。",&["听里昂的，直接赶往赌场","担心老板，先绕回事务所确认他的安危"],c.roll("回头",2));
    c.set("returning",a==1);
    c.shot(GAR,"drive",&id,LI,if a==1{"车子在院门外掉了个头。小队得先知道为什么老板没接电话。"}else{"车灯没开，车子慢慢滑过后院的铁门。前门那五辆警车还停在原地。"});
}
20=>{
    let id=role(c);
    if c.flag("returning"){
        with_allies(c,OFF,&[LI,ANN,ED,BOSS],"门里的人长着老板的脸。先听听他还记不记得早上的事。");
        c.shot(OFF,"wrong",BOSS,LI,"马尔斯坐在老位置。领带换了条新的，旧领带从桌子底下露出一截，沾着血。");
        c.say(OFF,BOSS,"都进来。小伙子，你是来谈生意的？先把名字写在这儿。");
        let a=c.ask(&id,"眼前的人跟老板一模一样，可他居然不认得早上来签约的李鸿瑞。",&["问他早上是怎么跟李鸿瑞签的","示意李鸿瑞别说话，退到楼道","绕到桌边看桌子底下"],0);
        c.shot(OFF,"contract",&id,BOSS,&format!("{}{}。桌上的合同还是早上那张，马尔斯亲笔写了{}。",c.name(&id),["指了指桌上签过字的合同","带着李鸿瑞往门边退","绕到桌后，踩住了地上那条带血的领带"][a],["拉里负责接应","核实三十笔汇款","必须把李鸿瑞活着送回家"][c.num("terms") as usize]));
        c.shot(OFF,"mask",BOSS,LI,"桌下那截领带动了一下。马尔斯从桌下抬起头，喉咙已经说不出话。他朝门外使了个眼色，咽了气。坐着的那一个，脸开始往下淌。");
        c.shot(OFF,"escape",LI,&id,"李鸿瑞猛地带上门。下一秒，爪子从门板里穿了出来。等人冲到街上，整层楼的灯都灭了。");
        if a==2{hurt(c,&id,3)}
        shock(c,OFF,"假面",6);
        c.set("saw_boss",true);
    }else{
        intent(c,"屋里有人装成自己人，别替他开门。");
        c.shot(GAR,"radio",LI,"","车后的小窗里，后门慢慢打开了。一名穿警服的人在院子里接电话。车里的电话也在响，来电显示是马尔斯。");
        c.shot(GAR,"echo",LI,"","电话里的人说，回来签字。车外那名警察隔着一排铁栏杆，跟电话里的人一字不差地动着嘴。");
        c.say(GAR,LI,"别回话。他在等我们出声。");
    }
    if !c.alive().is_empty(){
        with_allies(c,CAS,&[LI,ANN,ED],"里昂约在五号包间。先混过门口的安保。");
        if c.flag("saved_ann"){c.shot(CAS,"keys",ANN,"","停车场里，黑水仙伸手去拔钥匙。手抖得拔了两次。她把钥匙交给队员，自己退到后座。")}
        c.shot(CAS,"arrive",LI,"","河对岸，钻石赌场仍然灯火通明。正门排着长队。两名保安守着员工门，旁边一架检修梯通向二层。");
    }
}
21=>{
    let id=role(c);let n=c.name(&id);
    let open=fact(c,CAS,"员工门");
    if open {c.shot(CAS,"door",LI,"","换班的铃响过一遍。保安拉开护栏，员工门亮起了绿灯。")}
    let a=c.ask(&id,if open{"员工门临时放行，保安在给正门客人验身份。你们刚逃过追兵，要去五号包间。"}else{"一辆警车停在赌场外。正门需要验身份，员工门正在查证，侧面可以从检修梯上二层。你带大家走哪儿？"},&["排进正门的人群，用包间预订入场","跟着换班的服务生走员工门","带人上检修梯，从通风口进"],c.roll("进门",3));
    let clean=open&&a==1||test(c,&id,["报出预订人","冒充换班员工","翻进通风口"][a],if a==2{Test::Hands}else{Test::Talk},if a==1{-9}else{4});
    c.set("tailed",!clean);
    let line=if clean{["把里昂的预订短信亮给接待。对方一看包间号，赶紧让开了。","接过一摞空酒盘。队伍跟在换班的服务生后面穿过了员工门。","领头爬进通风口，轻轻挪开盖板。正下方是一间空更衣室。"][a]}else{["拿到了入场券。身后的女人也亮出了五号包间的订单。","带人进了后厨，回头一看，保安正指着他们对着耳机说话。","跳下通风口，带倒了一排空瓶。楼下有人朝这边照了照。"][a]};
    checked(c,CAS,["pass","tray","duct"][a],&id,LI,&format!("{n}{line}"));
    if !clean&&a==2{hurt(c,&id,1)}
    c.shot(CAS,"message",LI,"","里昂又发来一条消息。「先别来找我。在下面待一会儿，看看有没有人只盯着你们，不看牌。」");
}
22=>{
    intent(c,"甩掉尾巴，再去找里昂。");
    let id=role(c);let n=c.name(&id);
    let a=c.ask(&id,"五号包间正对一尊金像，金像的翅膀像镜子一样亮。附近有玩骰子的客人和自助餐台。",&["借金像的反光盯住身后的人","坐到骰桌前假装玩一局，看谁跟过来","去餐台找冰，把同伴的伤处理一下"],c.roll("场内",3));
    if a==1{
        dice(c,&id);
    }else if a==2{
        let worst=c.alive().into_iter().min_by_key(|p|c.s.character(p).map_or(0,|p|p.status.hp)).unwrap_or_else(||id.clone());
        c.set("ice",&worst);
        c.shot(CAS,"tend",&id,&worst,&format!("{n}在餐台后翻到医药箱。{}换了干净的绷带，口袋里还多了一卷纱布。",c.name(&worst)));
    }else{
        let ok=test(c,&id,"借倒影认人",Test::Eye,15);
        if ok{c.set("watch",true)}
        checked(c,CAS,"reflect",&id,"",if ok{"金翅膀里映出一个女人。她穿着便衣，左手腕上扣着一副手铐。别人都在看骰子，她盯着李鸿瑞。"}else{"金翅膀上全是花花绿绿的倒影。等人群散开，刚才站在门边的女人已经走了。"});
    }
    c.shot(CAS,"lift",LI,"","包间的门开了一道缝。一只手伸出来，食指敲了两下门框。是残梦自己人的暗号。");
}
23=>{
    with_allies(c,VIP,&[LEO,LI,ED,ANN],"大师兄一直在追查黄亚健的货。两路人终于见了面。");
    c.shot(VIP,"meet",LEO,LI,"五号包间里，里昂把酒杯推开，挨个数进来的人。数完了，他探出头，又往走廊看了一眼。");
    c.say(VIP,LEO,"胖子呢？");
    if c.flag("kev_saved"){c.say(VIP,LI,"肩膀挨了一枪，送到后街去了。医生在救他。")}
    else{c.say(VIP,LI,"没能带出来。他死在拉里家了。")}
    c.shot(VIP,"paper",LEO,LI,if c.flag("saw_boss"){"听完事务所发生的事，里昂把桌上的酒倒在地上，给马尔斯送行。然后他摊开一叠货单。"}else{"里昂调出事务所最后一帧录像。马尔斯倒在桌子下面，还有一个马尔斯在接电话。里昂按灭了屏幕，摊开一叠货单。"});
    let k=c.local(VIP,LEO,"你是里昂，残梦的人喊你大师兄。你追查军用生物的货单时发现老板马尔斯已死。有人拿着你的脸进了门。你知道运货的车驶向龙柳国家公园，单子上还有大学的校徽，但还不知具体地址。",&["指给大家看货单的收货地址","先告诉大家有人冒充自己骗老板开门","问队里谁知道校徽的来历"],0);
    c.shot(VIP,"waybill",LEO,LI,["里昂在龙柳国家公园下面画了一道线。货成车往里送，收货地址却只写到林区。","录像里，马尔斯亲手给凶手开的门。来的人长着里昂的脸。里昂指着手里的货单。出事时，他还在龙柳国家公园追这批货。","货单左上角的校徽和绿卡上的一模一样。发货人是军用生物，收货地址只填了一个大得没法找的龙柳国家公园。"][k]);
    if c.flag("spared"){c.shot(VIP,"aim",LEO,ED,"一听说埃德加就是杀拉里的人，里昂把枪顶在了他的额头。");c.say(VIP,ED,"你开枪吧。我死了，你们也得去一趟大学。答案就在电梯底下。")}
    else{c.shot(VIP,"card",LI,LEO,"李鸿瑞递过去一张绿卡。大学的校徽，和货单上的印章一样。埃德加死前说过，要在电梯里刷。")}
    everyone(c,VIP,"里昂查到黄亚健的货车进了龙柳国家公园。要查具体位置，先去大学追查绿卡。");
    if c.flag("spared"){c.shot(VIP,"hide",LEO,ED,"里昂把枪收回外套。李鸿瑞拉好拉链，把绿卡藏在上衣里面。")}
    else{c.shot(VIP,"hide",LI,LEO,"李鸿瑞收回绿卡，放进上衣里袋。里昂把手伸进外套，一直没再拿出来。")}
    c.shot(VIP,"knock",LI,LEO,"门外三声轻敲。有人从门底下推进来一张警官证，证件照上是个年轻女人。");
}
24=>{
    let mut p=c.people(VIP);p.push(COP.into());c.present(VIP,&p.iter().map(String::as_str).collect::<Vec<_>>());
    intent(c,"有个女警要进来。里昂让大家先别出声。");
    c.shot(VIP,"badge",COP,LI,if c.flag("watch")||c.flag("win_dice"){"女警一抬手，手腕上的铐子碰响了。正是刚才盯着李鸿瑞的那个女人。"}else{"女警侧身挤进门，证件还躺在地上，她却连看都没看。"});
    let reason="你穿着警服，自称刑事调查局警员。你要借富人区别墅的命案逼李鸿瑞交出上衣里的东西。同事在门外。只按查案的口吻说，不知道口袋里是什么，别猜测证物。";
    let k=c.local(VIP,COP,reason,&["以调查别墅命案的名义，要求交出证物","拿手铐去铐李鸿瑞，逼他自己过来"],0);
    c.shot(VIP,"cuff",COP,LI,if k==0{"女警指向李鸿瑞的外套，隔着两层布，手指恰好点在放绿卡的口袋上。"}else{"冰凉的手铐碰到了李鸿瑞的手。水顺着女警的袖子往上淌。"});
    let id=role(c);let a=c.ask(&id,if k==0{"她伸手就点中了藏绿卡的口袋，里昂的手还在外套里。"}else{"女警要把李鸿瑞带走。水在她袖子上倒着流，里昂的手还在外套里。"},&["先把李鸿瑞拉到身后","借口请律师，试她认不认识马尔斯","假装递出卡，等她低头时抢回手铐"],0);
    let safe=a==0||c.flag("watch")||c.flag("win_dice")||test(c,&id,"忍住不露声色",Test::Nerve,0);
    checked(c,VIP,"reveal",COP,&id,&format!("{}{}。女警一把扯弯了手铐，耳后的鳃猛地张开。",c.name(&id),["把李鸿瑞拉开","刚报出马尔斯的名字","把手伸向口袋"][a]));
    c.shot(VIP,"duel",LEO,COP,if safe{"枪声响了。女警倒下去，流出的黑绿色液体在地毯上烧出一圈洞。大家都躲开了。"}else{"里昂一枪打倒女警。她喷出的黑血溅到最近的人身上，布料冒起白烟。"});
    if !safe{hurt(c,&id,3)}
    c.shot(VIP,"alarm",LEO,LI,"走廊里的客人全都跑了。只剩下四名警察。他们同时抬手，拧了拧自己的脖子。");
}
25=>{
    with_allies(c,CLUB,&[LI,LEO,ANN,ED,DEEP],"出口被假警察堵住。舞池里还有来不及逃走的人。");
    c.shot(CLUB,"crowd",LEO,LI,"舞曲还没停。舞池里的人跟着拍子跺脚，没人听见第一声枪响。吊灯的玻璃突然撒了一地。");
    c.shot(CLUB,"fire",DEEP,LEO,"警服底下钻出一张鱼脸，直冲吧台开火。里昂推倒酒柜。吧台后的服务生被灯架压住了脚。逃生门远在舞池另一头。");
    let id=role(c);
    let a=c.ask(&id,"灯架下的服务生正用力往外爬。后门要刷员工证，看不清舞池上空的出口灯。",&["顶着碎玻璃把服务生拉出来","上台掐断音乐，指人去后门","守住里昂的侧面，给他留退路"],c.roll("舞池",3));
    c.set("floor",a);c.set("floor_actor",&id);
    c.shot(CLUB,["rescue","stage","cover"][a],&id,LEO,&format!("{}{}",c.name(&id),["钻到吧台背后，用肩膀顶起灯架。服务生咬着牙抽出脚，举起了员工证。","翻上台扯掉电线。音乐一断，尖叫声一下子盖住了枪声。","守住侧门。里昂趁机从酒柜后撤了回来，顺手捞走一串门钥匙。"][a]));
}
26=>{
    let id=actor(c,"floor_actor");let clear=fact(c,CLUB,"应急广播");let crowd=c.num("floor");
    if clear {c.shot(CLUB,"signal",&id,LI,"广播响了。出口旁的灯带依次亮起，两列客人顺着灯带跑进疏散梯。")}
    let pass=clear||crowd==0||test(c,&id,"穿过舞池",Test::Hands,if crowd==2{4}else{12});
    checked(c,CLUB,"escape",&id,LEO,if crowd==0{"服务生刷开小门，拉着救他的人进了后巷。里昂殿后，最后一个冲出来。"}else if pass{"里昂带人推开了后门。几名客人抬起灯架，架着受伤的服务生跟了出来。"}else{"几个人挤在门口动弹不得。里昂一把拉开小门，掩护队员冲出去。最后那人背上已经全是血。"});
    if !pass{c.set("bruise",&id);c.set("bruise_round",true)}
    if c.alive().is_empty(){return}
    with_allies(c,BR,&[LI,LEO,ANN,ED],"甩开最后一辆警车，赶往布里斯班大学。");
    let driver=chauffeur(c);
    let chase=c.flag("tailed");
    if c.flag("bruise_round"){let back=c.get("bruise"); c.shot(BR,"tend",&back,LI,"刚从舞池里逃出来的人背上全是碎玻璃，衣服已经黏住了。李鸿瑞伸手替他撑住车门。");}
    c.shot(BR,"pursuit",&driver,LEO,if chase{"刚上大桥，赌场门口那辆车又咬了上来。副驾驶座上，一张扁平的鱼脸贴住了车窗。"}else{"警车从匝道冲上来。它没开车灯，只有红蓝两色在车尾的玻璃上交替闪动。"});
    let a=road_choice(c,&driver,"前面的引桥上有货车，桥下是去大学的路。后车在顶你们的车尾。");
    let ok=test(c,&driver,"摆脱追车",Test::Hands,if c.flag("saved_ann"){17}else if chase{-9}else{2}+if (chase&&a==2)||(!chase&&a==0){14}else{0});
    checked(c,BR,"skid",&driver,LI,&format!("{}{}",["车头拐进引桥","车子紧贴着护栏转向","车子跟着送货车驶上旧路"][a],if ok{"。警车追过了头，撞上桥墩。"}else{"。后车擦着车门撞上护栏，车窗碎了，血顺着驾驶座往下淌。"}));
    if !ok{hurt(c,&driver,3)}
    if c.flag("bruise_round"){let back=c.get("bruise");hurt(c,&back,4);}
    if !c.alive().is_empty(){c.say(BR,LEO,"先在桥下等一等。对面那两辆巡逻车走了再去大学。")}
}
_=>unreachable!()}
}

fn dice(c:&mut Chase<'_>,id:&str){
    let a:Vec<usize>=(0..6).map(|i|1+c.roll(&format!("骰子{i}"),6)).collect();
    c.shot(CAS,"dice",id,"",&format!("荷官把三颗明骰推到桌心。{}、{}、{}。{}拿起自己的骰盅，用亮面照了一下身后。",a[0],a[1],a[2],c.name(id)));
    let mut v=a.clone();v.sort_unstable();v.dedup();
    let run=if v.len()==6{6}else if v.len()==5&&(v[4]-v[0]==4){5}else{0};
    let score=a.iter().sum::<usize>()+10*(6-v.len())+if run==5{25}else{0};
    let win=v.len()==1||run==6||score>=36;
    c.set("win_dice",win);
    c.shot(CAS,"reveal_dice",id,"",&format!("暗骰是{}和{}，最后一颗停在{}。{}",a[3],a[4],a[5],if win{"周围的人都在叫好，只有一个女人盯着李鸿瑞。她袖子里露出半截手铐。"}else{"荷官收走筹码。身后传来一声轻响，像有什么东西扣在了一起。"}));
}

