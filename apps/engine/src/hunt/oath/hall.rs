//! 大学、秘书与第一任市长。证人的死只会切断对谈，不会凭空补齐他的亲口供述。
use super::*;
pub(super) fn play(c:&mut Chase<'_>){
match c.round(){
27=>{
    with_allies(c,UNI,&[LEO,ED,LI,ANN],"绿卡上没印楼层。埃德加说过，要在中间那部电梯里刷。");
    let id=role(c);
    c.shot(UNI,"night",LI,LEO,if c.flag("alumni"){"凌晨三点，河畔大学。昨天见过的捐赠照片还在原处。李鸿瑞朝相框里那个白发老人的脸看了好久。"}else{"凌晨三点，布里斯班大学。空走廊里亮着三盏灯，正对三部电梯。李鸿瑞拿出那张绿色门卡。"});
    if c.flag("spared"){
        let act=c.ask(&id,"埃德加能操纵人。电梯里除了按钮还有一格读卡槽。他说只有楼下安全，你信他几分？",&["由李鸿瑞拿卡，让埃德加先进","把他的手捆好，自己跟进去刷卡","让埃德加留在楼上，带走门卡"],0);
        c.set("left_ed",act==2);
        c.shot(UNI,"bind",&id,ED,&format!("{}{}",c.name(&id),["扶住电梯门，让李鸿瑞押着埃德加先进去。","把绳子又紧了一圈，自己挨着刷卡槽站好。","把埃德加留在楼上的器材室，锁好门，把钥匙交给了里昂。"][act]));
    }else{
        c.shot(UNI,"portrait",&id,LI,"斜对电梯的讲师名录里，托普教授的照片边贴了一排学生的留言。有人约他周一打球。那一栏还没打勾。");
    }
    c.shot(UNI,"lift",LI,"","绿卡划过，面板上所有的楼层都灭了。电梯往下走了五分钟。最后那一点动静停下来时，有人在门外翻书。");
}
28=>{
    let person=c.flag("spared")&&!c.flag("left_ed");
    let guest=if person {ED}else{LEO};
    with_allies(c,LAB,if person{&[LI,LEO,ED,ANN]}else{&[LI,LEO,ANN]},"埃德加在地下藏了一间书房。这里能隔开窥探他念头的东西。");
    c.shot(LAB,"pages",LI,guest,"电梯开了。桌上一架老录音机转个不停。翻书声来自磁带。桌旁一张单人床，枕头套洗得已经透明了。");
    if person{
        let k=c.local(LAB,ED,"你是埃德加，别名托普教授。终于回到自己建的屏蔽室。你和哥哥威廉供奉大地之血，对方能窥探你一部分念头。你被迫杀了拉里。你喜欢教书，想救学生。李鸿瑞和里昂在听，得拿出他们能亲眼核实的东西。",&["先给他们看旧日的兄弟合照","拿录音机演示自己不在这里时会怎样","从你的学生名册说起，承认你怕他们遇害"],0);
        c.shot(LAB,"free",ED,LI,["埃德加摊开一本相簿。第一张照片的背面，兄弟俩各签了自己的名字。","埃德加倒回磁带。录音里有人命令他去拉里家。老人一遍遍地说不，直到录音里只剩关门声。","埃德加从枕头底下取出两本花名册。新的一本上周才发，旧的那本已经有一百多年了。"][k]);
        c.say(LAB,ED,"在楼上，连我心里想的事都得瞒着它们。只有进了这扇门，我才敢想一想怎么救人。");
    }else{
        c.shot(LAB,"recording",LEO,LI,"里昂按下回放。磁带开头是一个老人的自述。「如果我已经拦不住自己的手，请把桌上的东西带给我的学生。」");
    }
    c.shot(LAB,"portrait",guest,LI,"相册翻到一八五五年。河边只有几幢矮房子。年轻些的埃德加身旁，站着布里斯班第一任市长。题字写着「和哥哥威廉在一起」。");
    c.shot(LAB,"seal",LI,guest,"兄弟俩在一张誓词上按了手印。纸头那滴血长出了藤蔓，底下是他们效忠的名字，大地之血。");
    if person{c.say(LAB,ED,"哥哥到今天还坐在那个位子上。换张脸，就能再当一届市长。")}
    else{c.shot(LAB,"recording",LEO,"","磁带里的埃德加说，哥哥至今还当着市长。相框里历任市长的脸，没有两张是一样的。")}
    everyone(c,LAB,"你见过埃德加的相册和誓词。他哥哥威廉是首任市长。兄弟俩的誓词上有血滴和藤蔓。");
}
29=>{
    let id=role(c);
    let person=c.flag("spared")&&!c.flag("left_ed");
    intent(c,"黄亚健替谁办事？埃德加和他在争着把什么东西带上岸？");
    c.shot(LAB,"tide",LEO,LI,"里昂打开一卷没有标签的胶片。海面升起一片黑色，覆住半截防波堤。堤上走来一个人，脚还留在岸上，人已经没了。");
    c.shot(LAB,"reel",LEO,LI,"镜头移到黑浪的边缘。一团胶质贴着礁石往上爬。爬到没有水的地方，几百只眼睛一齐干瘪下去。");
    c.shot(LAB,"ledger",LI,LEO,"胶片盒里有张批条。让这种叫修格斯的东西活着爬上陆地。下方两行承办人，一行埃德加，一行黄亚健。");
    let a=c.ask(&id,"这片黑水吞得下一个人，却上不了岸。桌上有军用生物的账本、给市长的信和一摞学生档案。你要确认哪件事？",&["找黄亚健基地的具体地址","看谁给了第一笔钱，谁能叫停","追查埃德加在拿什么做实验"],c.num("file_choice") as usize);
    c.set("research",a);
    c.shot(LAB,["map","ledger","pages"][a],&id,LI,["账本里有一处被墨水涂掉的地点。透光看，能辨出龙柳林区，后半截被撕走了。","拨款单是市长签的。黄亚健领走了最后一笔。早在他出生以前，账本上就有同样一笔开销。","那些学生每人都交过一张离校申请。埃德加批得很快，还替他们付了去外地的车票。"][a]);
    if person{c.say(LAB,ED,"我们俩谁先办成，它们就从海里上来。黄亚健躲在哪里，只有我哥哥知道。")}
    else{c.shot(LAB,"recording",LEO,LI,"磁带末尾，老人留下一个去处。去市政厅找威廉，黄亚健把基地的地址只给了他。")}
    c.shot(LAB,"vials",LI,guest_name(person),"李鸿瑞揭开桌上一只保温箱。丝绒垫子里有三支绿瓶，标签让人用红笔划掉了。");
    everyone(c,LAB,"亲眼看过胶片。修格斯会吞人，还不能在陆地上存活。黄亚健正在替它们想办法。");
}
30=>{
    let person=c.flag("spared")&&!c.flag("left_ed");
    intent(c,"三瓶药的真用途。带走多少，也决定了最后还有几次机会。");
    if person{
        c.say(LAB,ED,"交给他们的是假报告。这才是我这两百年里，唯一一样拿得出手的东西。");
        c.shot(LAB,"drop",ED,LI,"一点绿色的药液沾上老人的手背。那只手立刻塌了下去。老人疼得俯下身，过了好一阵才把手藏进口袋。");
    }else{
        c.shot(LAB,"drop",LEO,LI,"里昂找到另一截胶片。绿瓶里的一滴药液落下，一整团修格斯缩成了桌上的一块黑痂。盒盖上写着「给岸上的人」。");
    }
    let id=role(c);
    let a=c.ask(&id,"绿瓶里的药能伤到那些会变形的怪物。一共三瓶。你们正要去市政厅找第一个市长。",&["三瓶全带走，分开包好","两瓶随身，一瓶留在大学做证据","只带一瓶，其余封在这里"],0);
    c.set("dispensed",true);c.set("vials",3-a as i32);
    c.shot(LAB,"pack",&id,LI,&format!("{}{}。李鸿瑞在纸上写下威廉的名字，收进护照。",c.name(&id),["把三支绿瓶逐个裹好","带上两瓶，留了一瓶和相册放在一起","只拿一瓶，锁上了保温箱"][a]));
    everyone(c,LAB,"埃德加留下的绿色药液能伤到修格斯。");
    if c.flag("left_ed"){
        c.shot(LAB,"phone",LEO,LI,"电梯上传来响声。里昂拿起通往器材室的电话。里面的老人连说两次，别自己去见我哥哥，带上我。");
    }
    c.shot(LAB,"morning",LI,LEO,"等到天亮，里昂给每人分了一杯咖啡。谁都没合过眼。楼上第一班校车正好进站。");
}
31=>{
    if c.flag("left_ed"){
        with_allies(c,UNI,&[LI,LEO,ANN,ED],"天亮了。埃德加能带人进市政厅。");
        c.shot(UNI,"enter",ED,LI,"临走前，李鸿瑞放出了器材室里的埃德加。老人一路催着快走，生怕哥哥离开市政厅。");
    }
    with_allies(c,MAY,&[LI,LEO,ED,MR,SEC,ANN],"埃德加把首任市长叫作哥哥。今天这位市长认得他吗？");
    c.shot(MAY,"enter",LI,MR,"市政厅门口停满军车。卫兵认得托普教授的绿卡，把人带进了办公室。市长让秘书放下窗帘，自己走过来握手。");
    if c.flag("spared"){
        c.shot(MAY,"silence",ED,LI,"埃德加的手抖了一下，抓住李鸿瑞的袖口。他说脑子里那群声音不见了。两百年来，头一次这么静。");
        c.say(MAY,ED,"哥哥，够了。把黄亚健交出来吧。你总认得我吧？");
    }else{
        c.shot(MAY,"portrait",LI,MR,"李鸿瑞递上从相册里抽出的老照片，指着第一任市长的脸，叫了一声威廉。");
    }
    let mayor=c.local(MAY,MR,if c.flag("spared"){"你是民选市长。来访的托普教授从前常来汇报，今天却叫你哥哥，还指控你包庇黄亚健。你不认识这个姓黄的人。昨天城里刚爆炸过。"}else{"你是民选市长。来访的年轻人拿着第一任市长的旧照，把你叫成了威廉。城里昨晚出过爆炸。你害怕他发难。"},&["澄清威廉是首任市长，询问缘故","叫秘书去请门外的卫兵"],0);
    c.shot(MAY,"flinch",MR,SEC,if mayor==0{"市长摘下眼镜，低头核对照片上的年份。纸边在他手里抖个不停。"}else{"市长转向秘书。她没有动，也没抬头，仍在用指甲一点点刮着桌上的蜡。"});
    let id=role(c);
    let a=c.ask(&id,"站在你面前的市长很紧张。秘书把窗帘合得严严实实，手指一直没停。外头有卫兵。",&["看市长有没有变形的迹象","把注意力转到秘书的手上","靠门站，留心外面的动静"],1);
    c.set("suspect",a);
    c.shot(MAY,["pulse","inspect","cover"][a],&id,if a==1{SEC}else{MR},["市长的胸口一起一伏。他用手擦汗，袖口露出了湿疹和一块普通的创可贴。","秘书把桌蜡捻成一条极细的线，指尖一收，线竟钻进了掌心。","门外的卫兵正扭门把手。锁扣没扣上，可门就是拉不开。"][a]);
}
32=>{
    intent(c,"办公室里有人在操纵这场会面。");
    let id=role(c);
    let spare=c.flag("spared");
    let threat=if spare{ED}else{SEC};
    if spare{
        c.shot(MAY,"seize",ED,MR,"埃德加还想解释。下巴忽然一歪，黑胶从嘴里涌出，把桌上的文件全粘在了一起。接着，老人两只手掐住了市长。");
        c.say(MAY,ED,"小李，我还醒着。你帮我，松开他……");
    }else{
        c.shot(MAY,"seize",SEC,MR,"秘书给市长倒了一杯水。玻璃杯里，一根黑线沿着杯壁爬出来，绕上了市长的脖子。秘书仍在倒水。");
    }
    let use_it=c.num("vials")>0;
    let opts=&["扑过去救市长，想办法把他拖开","盯住秘书，叫李鸿瑞动手","用一瓶绿药截住那团黑胶"];
    let a=c.ask(&id,if spare{"埃德加一边求救一边在掐市长。秘书坐在桌子另一边，手还在动。门快被撞开了。"}else{"市长呼吸不畅，秘书正背对着你。那根线连着她的杯子。"},&opts[..if use_it{3}else{2}],c.roll("救市长",2));
    let window=fact(c,MAY,"办公室窗帘");
    let reveal=window||c.num("suspect")==1||a==1;
    if a==2{adjust(c,"vials",-1);}
    let saved=a==2||test(c,&id,"抢回市长",Test::Hands,if a==0{13}else if reveal{0}else{-23});
    c.set("mayor_saved",saved);
    checked(c,MAY,["rescue","rush","dose"][a],&id,threat,&format!("{}{}。{}",c.name(&id),["抓住市长的肩膀拼命往后拉","叫李鸿瑞扑向秘书","将一瓶绿药泼向黑胶"][a],if saved{"黑胶松开了。市长跪在地毯上，咳出了第一口气。"}else{"黑胶松开时已经晚了。市长慢慢滑到地上，眼睛还望着门口。"}));
    if spare{
        c.track.memories.remove(GUARD);
        let mut p=c.people(MAY);p.push(GUARD.into());c.present(MAY,&p.iter().map(String::as_str).collect::<Vec<_>>());
        c.shot(MAY,"breach",GUARD,ED,"门被撞开。卫兵对着那团越来越大的黑影开了火。老人的眼镜掉在地上。一只手摸索着找了两下，摊开了。");
        c.set("ed_dead",true);
    }
    let mut keep=vec![LI,LEO,SEC,GUARD];if saved{keep.push(MR)}
    if c.flag("saved_ann"){keep.push(ANN)}
    if !spare{c.track.memories.remove(GUARD);c.shot(MAY,"breach",LI,MR,"玻璃窗外响起一阵哨声。门一下撞开，几名卫兵冲了进来。")}
    c.present(MAY,&keep);
    c.shot(MAY,"mark",LI,SEC,if window{"风把窗帘卷了起来。阳光照亮秘书的手背。李鸿瑞看见了那道从血里长出来的藤。"}else if reveal{"秘书抬手挡了一下。李鸿瑞看清她腕上的纹身。一滴血里长出了一根藤，和大学那纸誓词一样。"}else{"李鸿瑞把地上的纸翻了过来。秘书踩住那张誓词时，脚腕露出一根一模一样的藤。"});
    c.set("fast",reveal||c.flag("history")||c.num("file_choice")==1);
    shock(c,MAY,"失控",6);
}
33=>{
    intent(c,"秘书的纹身，和桌上那道誓记一模一样。");
    c.say(MAY,LI,"当年和埃德加一起按手印的是谁？");
    let k=c.local(MAY,SEC,"你是威廉，第一任市长，刚借秘书的身份让人错认市长。李鸿瑞已经看到了你身上的誓记。你以为自己能命令所有人。窗外有车。",&["承认自己换了身份，下令在场的人跪下","指控小队行凶，命令卫兵抓人，再溜到窗边"],0);
    c.shot(MAY,"mask",SEC,LI,if k==0{"秘书站起来，脸上的皮往两边分开。相册里那位首任市长的脸，从下面露了出来。"}else{"卫兵齐刷刷转身。秘书退到窗边。玻璃里映出的却是相册里那个男人的脸。"});
    if let Some(mem)=c.track.memories.remove(SEC){c.track.memories.insert(WILL.into(),mem);}
    if let Some(mem)=c.track.anchors.remove(SEC){c.track.anchors.insert(WILL.into(),mem);}
    c.seal(WILL,"你就是刚才那名秘书。");
    intent(c,"威廉装成了秘书。坐在市长位置上的只是个普通人。");
    let mut keep=vec![LI,LEO,WILL,GUARD];if c.flag("saved_ann"){keep.push(ANN)} if c.flag("mayor_saved"){keep.push(MR)}
    c.present(MAY,&keep);
    c.shot(MAY,"command",WILL,LI,"威廉一抬手，卫兵和小队一起跪了下去。李鸿瑞站在一屋子人中间，低着头，偷偷往前挪了两步。");
    let id=role(c);
    let a=c.ask(&id,"你膝盖动不了。威廉正盯着还站着的李鸿瑞。你还能说话，手还能动。",&["用喊声把威廉的视线引过来","把地上掉的刀推给李鸿瑞","忍住，等李鸿瑞靠过去再出手"],1);
    c.shot(MAY,["call","slide","cover"][a],&id,LI,&format!("{}{}",c.name(&id),["大喊了一声威廉，他果然回过头来。","把脚边的刀推到李鸿瑞鞋尖。","伏在桌旁。李鸿瑞的手慢慢摸到了腰间。"][a]));
    c.shot(MAY,"slash",LI,WILL,"威廉命令他跪下。李鸿瑞倒真弯了腰，顺势往他腿上捅了一刀。压住所有人的力气一下子没了。");
    if a==0&&!c.flag("fast"){c.shot(MAY,"whip",WILL,&id,"威廉一甩手，黑色的长鞭连人带椅子一起抽翻。");hurt(c,&id,3)}
    if c.alive().is_empty(){return}
    c.shot(MAY,"window",WILL,LEO,"窗框整个向外飞了出去。威廉跳进楼下等候的黑车，车门缝里还在往外漏血。");
    keep.retain(|&who|who!=WILL);c.present(MAY,&keep);
    everyone(c,MAY,"市长是普通人。秘书才是威廉。他被李鸿瑞刺伤，坐车逃了。");
}
34=>{
    let id=role(c);
    intent(c,"楼下那道黑血正往桥头去。丢了这辆车，就找不到黄亚健。");
    let a=c.ask(&id,"窗台往下有两层雨棚，门外有持枪卫兵。威廉刚逃走。",&["从窗台落到雨棚，追上去","叫里昂给卫兵看那张威廉的照片，走楼梯","先拍下桌上的誓词和黑血再追"],c.roll("离开市政厅",3));
    let ok=a==1&&c.flag("mayor_saved")||test(c,&id,"冲出市政厅",if a==0{Test::Hands}else{Test::Talk},if c.flag("fast"){14}else{0});
    c.set("trail",ok);c.set("testimony",a==2);
    checked(c,MAY,if a==0{"jump"}else{"stairs"},&id,LEO,&format!("{}{}{}",c.name(&id),["撑上窗台，顺着雨棚往下跳。","把威廉的照片亮给门口的卫兵，直奔楼梯。","拍下桌上的证据，跟在里昂身后往外跑。"][a],if ok{"车子还在视线里。"}else{"后面有人开枪。等小队冲出门，车子已经看不见了。"}));
    if !c.alive().is_empty(){
        with_allies(c,BR,&[LI,LEO,ANN],"血迹朝工业区去。桥上有警车接应威廉。");
        c.shot(BR,"trail",LEO,LI,"桥上车流正密。里昂用手指着路面。每隔十几米，灰白的水泥上就有一摊发亮的黑血。");
        if !ok{hurt(c,&id,2)}
    }
}
35=>{
    let id=chauffeur(c);
    let green=fact(c,BR,"桥面信号灯");
    c.shot(BR,"pursuit",&id,LEO,if green{"前方信号灯一路转绿。两辆警车并排冲过路口，把其他车堵在了后面。"}else{"红灯把车流拦住了。后面两辆警车越靠越近，副驾驶的两张鱼脸一左一右挤在车窗上。"});
    let a=road_choice(c,&id,"黑血一直拖到桥的另一头。左边的引桥通码头，旧路上有辆货车。后面两辆车想把你们夹在中间。");
    let ok=green||test(c,&id,"车流脱险",Test::Hands,if c.flag("trail"){11}else{-6}+if a==1{-6}else{6});
    checked(c,BR,"skid",&id,LEO,&format!("{}{}",["车子冲上了引桥。","车身贴着护栏蹭出一串火星。","车子跟着货车打上旧路。"][a],if ok{"后面的警车没来得及转弯，撞在了一起。"}else{"一辆警车顶上后轮。车横着滑了十几米，撞掉半扇车门才停。"}));
    if !ok{hurt(c,&id,4)}
    if !c.alive().is_empty(){c.shot(BR,"wreck",LI,"","远处一声闷响。威廉的车爆了胎，冲断铁丝网，一头扎进成排的集装箱。")}
}
36=>{
    with_allies(c,YARD,&[LI,LEO,ANN,WILL],"威廉的车翻了。趁他还开得了口，问出基地的位置。");
    let id=role(c);let n=c.name(&id);
    c.shot(YARD,"unfold",WILL,LEO,"变形的车门从里面鼓了起来。先钻出来一只手，接着又是十几条手臂。它们把车撑了起来。车底下，威廉正用秘书的声音喊救命。");
    let a=if c.num("vials")>0{
        c.ask(&id,&format!("集装箱之间很窄。威廉正把车举过头顶。手里还有{}瓶绿药，一瓶就能伤到他。",c.num("vials")),&["用一瓶绿药逼他停手","冒险把他引到悬吊的空箱下面","跟里昂分头夹击，尽量留下绿药"],c.roll("货场",3))
    }else{
        1+c.ask(&id,"威廉把车举过头顶。手里没有绿药，头顶有一个悬吊的空箱。",&["引他到吊箱下面","跟里昂分头夹击"],0)
    };
    if a==0{adjust(c,"vials",-1);}
    let ok=a==0||test(c,&id,"从车下脱身",if a==1{Test::Eye}else{Test::Hands},if c.num("research")==2{9}else{-8});
    c.set("corner",ok);
    checked(c,YARD,["dose","crane","flank"][a],&id,WILL,&format!("{n}{}",if ok{["把绿瓶砸在那些手臂当中。车轰然落地，威廉缩得只剩人那么大，贴着铁皮求饶。","闪到吊箱后面。威廉举着车追来，车顶撞上箱底，反把他自己压在了地上。","绕到车后和里昂同时出手。两排手臂一起折断，威廉被压在车底。"][a]}else{"刚要绕过去，车已经砸到了跟前。里昂追着它开火，直到车底下伸出一只求饶的手。"}));
    if !ok{hurt(c,&id,5)}
    shock(c,YARD,"举车",6);
}
37=>{
    intent(c,"听清地址。威廉一只手举了起来，另外几只手去了哪儿？");
    let id=role(c);
    let k=c.local(YARD,WILL,"你是威廉，刚被人从市长办公室追到这里。你知道黄亚健的基地在龙柳国家公园东侧的白塔。你为活命必须告诉他们地点，但你想把所有罪都推给黄，趁他们放松时抓个人质。",&["先报出白塔位置，再把责任推给黄亚健","把车里通往白塔的图交出去，谎称黄能命令你"],1);
    c.shot(YARD,"map",WILL,LI,if k==0{"威廉指向天边一条山脊。龙柳国家公园东侧，林子里唯一的白塔。黄亚健就在塔下。"}else{"李鸿瑞捡起从车底递出来的地图。红笔圈住了龙柳国家公园东侧的一座白塔，旁边签着黄亚健的名字。"});
    c.say(YARD,WILL,"是他叫我干的。你们要找的人从来就只有他。");
    let aware=c.num("research")==1||c.flag("history");
    if c.num("research")==1{c.say(YARD,LI,"他还没生出来，你就给这件事拨过钱。你听他的？")}else if aware{c.say(YARD,LI,"那滴血在你签名的老图上就有了。你听他的？")}
    c.shot(YARD,"snare",WILL,&id,&format!("一只细得像铁丝的手臂从排水沟里钻出来，缠上了{}的脖子。威廉要所有人退后。",c.name(&id)));
    let a=c.ask(&id,"威廉正掐住你的脖子。里昂拿着两把枪等你让出角度。你还能动一只脚。",&["往下蹲，让出一点空隙","往后仰，靠在车身上撑住","不动，等他谈条件"],0);
    let safe=a==0||aware||c.flag("corner");
    c.shot(YARD,"double",LEO,&id,&format!("{}里昂的两把枪先后响了。第一枪打断了威廉的话，第二枪才打断了那只始终不肯松开的手。",["人质猛一矮身。","人质贴住翻倒的车身。","人质一动不动。"][a]));
    if !safe{hurt(c,&id,3)}
    c.shot(YARD,"ash",LI,LEO,"铁皮上贴着一小块人形的黑痂。李鸿瑞用鞋尖拨了拨。里面掉出来一颗纽扣，上面刻着一八五五。");
    c.present(YARD,if c.flag("saved_ann"){&[LI,LEO,ANN]}else{&[LI,LEO]});
    c.shot(YARD,"bulletin",LEO,LI,if c.flag("mayor_saved"){"车载广播里，市长还在医院抢救。警方正通缉闯入办公室的这群人。里昂扔掉车钥匙，决定躲到天黑。"}else{"广播里反复播报市长的死讯。警方公布了小队的照片。里昂拉下卷帘门，决定躲到天黑。"});
    everyone(c,YARD,"威廉死在堆场。黄亚健的基地藏在龙柳国家公园东侧的白塔下。");
}
_=>unreachable!()}
}
fn guest_name(person:bool)->&'static str{if person{ED}else{LEO}}

