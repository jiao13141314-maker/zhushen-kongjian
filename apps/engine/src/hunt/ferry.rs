//! 末班渡船 2.2.0 · 2–4 人 · 南岸码头开场 · 20 轮
//! 许川是救援队的老队员，邵姨在南岸卖票，陈松是私收车钱的船主。被困女孩叫圆圆。
//! O01 从渡船前舱救出被困的孩子。O02 把孩子送上下游老渡口并有队员生还。
//! 可改事实（由 Chase::changed 读取，在相应地点提前改，过了下列轮次不追溯）
//! 南岸码头 / 缆桩       松动 → 焊牢       第 4 轮结算，挡住绳圈拖人
//! 北岸码头 / 液压钳电量 只够一次 → 满电   第 9 轮装艇，多一次剪切
//! 江心趸船 / 检修灯     熄灭 → 亮起       第 12 轮照见舱盖透气孔
//! 下游老渡口 / 吊机     卡死 → 运转       第 18 轮可接住担架
//! 动作：look, reach, knock, pull, pry, cut, grab, drag, fall, lift, run,
//! sail, dock, hide, reveal, light, brace, attack, rescue, escape, leave。
//! 决断在 3、6、9、13、15、18 轮。两人最多 2+2+2+1+1+1 次，普通人由现场行为驱动。
use super::*;

const SOUTH: &str = "南岸码头";
const PLANK: &str = "斜跳板";
const MOTOR: &str = "船尾机舱";
const NORTH: &str = "北岸码头";
const CCTV: &str = "监控室";
const MID: &str = "江心趸船";
const TRUCK: &str = "货车甲板";
const BOW: &str = "船头货舱";
const NET: &str = "拦江网";
const END: &str = "下游老渡口";
const XU: &str = "许川";
const SHAO: &str = "邵姨";
const CHEN: &str = "陈松";
const GIRL: &str = "圆圆";

pub(super) fn step(c: &mut Chase<'_>) -> Result<(), String> {
    if c.alive().is_empty() {
        c.end(false);
        return Ok(());
    }
    match c.round() {
        1..=5 => stern(c),
        6..=10 => pursuit(c),
        11..=15 => hatches(c),
        16..=20 => landing(c),
        _ => return Err("末班渡船超过了第 20 轮".into()),
    }
    Ok(())
}

fn side(c: &Chase<'_>, child: bool) -> &'static str {
    if c.flag("brass") == child { "铜把手" } else { "黑把手" }
}

fn first(c: &Chase<'_>, room: &str, key: &str) -> String {
    let saved = c.get(key);
    if c.living(&saved) && c.room(&saved) == room {
        saved
    } else {
        c.here(room).into_iter().next().unwrap_or_default()
    }
}

fn hurt(c: &mut Chase<'_>, id: &str, damage: i32) {
    c.set(&format!("hand_{id}"), true);
    c.hit(id, damage);
}

fn stern(c: &mut Chase<'_>) {
    match c.round() {
        1 => {
            c.gather(SOUTH);
            c.present(SOUTH, &[XU, SHAO]);
            let brass = c.roll("圆圆避雨的舱", 2) == 0;
            c.set("brass", brass);
            c.shot(SOUTH, "drag", XU, "", "许川两手死死扒着跳板，指甲在木头上划出几条白印。他的右脚已经浸进江里。");
            c.shot(SOUTH, "pull", SHAO, XU, "邵姨抓起绳头往岸上的缆桩上一绕。绳子绷直的那一刻，整根铁桩往江面歪了一下。");
            c.say(SOUTH, SHAO, "我在这儿拉着。你们快下去，许川腰上有刀！");
        }
        2 => {
            c.gather(PLANK);
            c.present(PLANK, &[XU, CHEN]);
            c.shot(PLANK, "reach", XU, CHEN, "跳板底下就是机舱的铁盖。许川腾出一只手去摸腰上的刀，底下有人猛推了一下盖子，刀掉在撬棍旁边。");
            c.say(PLANK, CHEN, "我的手在缝里！你们看得见吗？水到我下巴了！");
            c.shot(PLANK, "look", "", XU, "一只苍白的手从水下冒出来，顺着湿绳摸到了许川的裤腿。许川低头看见那只手，叫了一声，拼命往后蹭。");
        }
        3 => {
            c.gather(MOTOR);
            c.present(MOTOR, &[XU, CHEN]);
            c.shot(MOTOR, "grab", XU, "", "许川的两只手都抓住了舱口。脚下的铁盖又落回去一寸，压住了陈松的指头。");
            // 同一轮所有人的去向都定下来，才结算这几秒里绳子和舱盖两头的受力。
            let team = c.here(MOTOR);
            let salt = c.roll("谁站在铁盖边", 2);
            let mut held = false;
            let mut cut = false;
            let mut open = false;
            let mut signal = false;
            for (i, id) in team.iter().enumerate() {
                let lane = (i + salt) % 2;
                let choice = c.roll(&format!("机舱救援_{id}"), 6);
                let fb = 2 * (if choice == 5 { 1 - lane } else { lane }) + choice % 2;
                let k = c.ask(id, "你脚边有刀和撬棍。许川的脚在往江里滑，船主陈松的手卡在盖缝里。许川说过，敲三下短的、一下长的，陈松听懂了会缩手回敲。你这会儿够做一件事。", &[
                    "抱住许川的腰，往跳板上拖",
                    "捡起刀，割断许川脚下通到江里的绳子",
                    "趁盖子还有一条缝，直接下撬棍救陈松",
                    "在铁盖上敲约好的暗号，听见回敲就撬开盖子",
                ], fb);
                match k {
                    0 => { held = true; c.set("holder",id); }
                    1 => { cut = true; c.set("knife",id); }
                    2 => { open = true; c.set("bar",id); }
                    _ => { signal = true; c.set("tapper",id); }
                }
            }
            c.set("held", held);
            c.set("cut", cut);
            c.set("opened", open || signal);
            if signal {
                let id = c.get("tapper");
                c.shot(MOTOR, "knock", &id, CHEN, &format!("{}敲了三下短的，最后拖长了敲了一下。陈松缩回手，隔着盖子照样敲了一遍。", c.name(&id)));
                c.shot(MOTOR, "reach", "", XU, "许川裤腿上的手松开了。那几根白指头贴住铁板，随着最后一声响，慢慢蜷了起来。");
                c.set("heard", true);
            }
            if open || signal {
                let id = if signal { c.get("tapper") } else { c.get("bar") };
                let action = if signal { "陈松从里面顶了一把，探出头来大口喘气。" }
                    else { "撬棍滑了一下，陈松趁机抽出手来。握撬棍的手却在铁边上划开一道口子。" };
                c.shot(MOTOR, "pry", &id, CHEN, &format!("{}使劲往下一压，铁盖翻开了。{}", c.name(&id), action));
                if !signal { hurt(c,&id,2); }
            }
        }
        4 => {
            let held = c.flag("held");
            let cut = c.flag("cut");
            let post = c.changed(SOUTH,"缆桩");
            // 鬼只在留着整条湿绳时才有机会松手诱人，放掉的人能真正在渡口接应。
            let bait = !cut && !post && (c.flag("heard") || c.roll("水下是否放手", 2)==0);
            let xu = held || cut || post || bait;
            c.set("xu",xu);
            c.set("bait",bait);
            if cut {
                let id=c.get("knife");
                c.shot(MOTOR, "cut", &id, XU, &format!("{}一刀割断湿绳。许川被岸上那头的力道带得仰面摔了回来，江里那只手攥着半截绳子沉了下去。",c.name(&id)));
            } else if bait {
                c.shot(MOTOR, "grab", XU, "", "许川脚踝上的绳结自己散了。他往上爬了两步，见绳子浮在水面上没动，伸手去捞。");
                c.say(MOTOR, XU, "咦，怎么一点劲儿都没了？刚才是不是挂船底下了？");
                c.shot(MOTOR, "hide", "", XU, "他把绳子盘好，挂在了救援艇的船头。最后一圈垂进了水里。");
            } else if post {
                c.shot(MOTOR, "brace", SHAO, XU, "岸上的缆桩稳稳吃住了力。许川把靴子蹬掉，光着右脚爬了回来。");
            } else if held {
                let id=c.get("holder");
                c.shot(MOTOR, "pull", &id, XU, &format!("{}搂住许川，两人一起滚到舱盖旁边。湿绳从{}掌心擦过去，卷走了一层皮。",c.name(&id),c.name(&id)));
                hurt(c,&id,2);
            } else {
                c.shot(MOTOR, "drag", XU, "", "岸上的缆桩连根拔起。许川撞上船沿，整个身子翻进了江里。水面上只剩一只靴子。");
            }
            if c.flag("opened") {
                c.shot(MOTOR, "lift", CHEN, "", "陈松爬出机舱，呛得说不出话。他顾不上擦脸，一直往船头那排货车底下看。");
            } else {
                c.shot(MOTOR, "fall", CHEN, "", "机舱灌满了水。陈松的指头从盖缝里滑了下去，再也没伸出来。");
            }
            c.present(MOTOR,&[]);
        }
        5 => {
            c.gather(SOUTH);
            c.present(SOUTH,&[SHAO]);
            c.shot(SOUTH, "sail", "", "", "大伙刚退上岸，渡船就冲断了系缆。它被水推着往江心漂，撞在一艘用铁链固定在江里的趸船上。");
            if c.flag("opened") {
                c.shot(SOUTH, "run", CHEN, "", "陈松抢了岸边一条小舢板，朝渡船追了过去。他连救生衣都没拿。");
            }
            c.shot(SOUTH, "reveal", SHAO, "", "邵姨追到快艇边，手里攥着一只小孩的雨鞋。乘客都对过票了，她却还在找人。");
            c.say(SOUTH, SHAO, "是我外孙女圆圆。她没买票，我让她上船给她爸送饭。有人看见她钻进船头放救生衣的小舱里躲雨。那儿有两间，求你们都找找！");
            c.shot(SOUTH, "look", "", "", "渡船还在往下游挪。码头上有两条快艇，一条正对着江心，另一条靠着北岸救援站的值班牌。牌上写着站里有破拆工具，能调看船上的录像。");
        }
        _ => unreachable!(),
    }
}

fn pursuit(c: &mut Chase<'_>) {
    match c.round() {
        6 => {
            let team = c.here(SOUTH);
            // 船一靠岸就得干活。按人分配两条船上的差事，不用队长替全队选路。
            let route = c.roll("两艇先后",4);
            let mut direct = Vec::new();
            let mut north = Vec::new();
            for (j,id) in team.iter().enumerate() {
                let fb = if c.roll(&format!("登艇_{id}"),3)==0 { c.roll(&format!("工具_{id}"),4) }
                    else { (route + j * 3) % 4 };
                let k = c.ask(id, "你在南岸。渡船随时会从江心的趸船旁滑走。两条快艇现在都能开，过北岸会晚到一会儿。不管选哪条船，最后都去趸船会合。你上哪条艇，靠岸后去干什么？", &[
                    "直奔江心，用粗缆把渡船拴在趸船边",
                    "直奔江心，割掉甲板上垂进江里的绳子",
                    "绕北岸取液压钳，带去剪卡死的铁盖",
                    "绕北岸调登船录像，查圆圆最后钻进了哪儿",
                ],fb);
                if k < 2 {direct.push(c.name(id));} else {north.push(c.name(id));}
                c.set(&format!("duty_{id}"),k);
                c.seal(id,"许川说救援暗号是三短一长。邵姨的外孙女圆圆躲进了渡船前舱。");
            }
            if !direct.is_empty() {
                c.shot(SOUTH,"sail","","",&format!("{}上了靠江心的快艇。刚开出去，差点撞上水面漂来的一扇车门。",direct.join("、")));
            }
            if !north.is_empty() {
                c.shot(SOUTH,"sail","","",&format!("{}乘另一条艇绕去北岸。邵姨冲着船尾喊，接到人就往下游老渡口送，她去那儿等。",north.join("、")));
            } else {
                c.say(SOUTH,SHAO,"我坐车去下游老渡口等你们。孩子救上来送那儿，岸边能停救护车！");
            }
            c.present(SOUTH,&[]);
        }
        7 => {
            for id in c.alive() {
                let dest=if c.num(&format!("duty_{id}"))<2 { MID } else { NORTH };
                c.move_to(&id,dest);
            }
            if !c.here(MID).is_empty() {
                c.shot(MID,"dock","","","快艇贴着趸船停下。渡船正横过来，一辆没拉手刹的货车在甲板上缓缓后退，后轮已经碾上了拖船用的绳子。");
            }
            if !c.here(NORTH).is_empty() {
                c.shot(NORTH,"dock","","","北岸救援站的门敞着。墙上的液压钳还插着充电线，旁边的楼梯通往二楼监控室。");
            }
        }
        8 => {
            for id in c.here(MID) {c.move_to(&id,TRUCK);}
            if c.flag("opened") {
                c.present(TRUCK,&[CHEN]);
                c.shot(TRUCK,"grab",CHEN,"","陈松把舢板拴在货车边，爬上了渡船。他一把抓住从前舱透气孔里伸出来的红带子。带子上拴着个油布包，卡在里面出不来。");
            }
            if !c.here(TRUCK).is_empty() || c.flag("opened") {
                c.shot(TRUCK,"drag","","","货车一晃，车轮底下的拖绳弹了出来。绳头朝江里一沉，甲板上的绳圈沿着车厢滑向人的脚后跟。");
            }
            let mut video = false;
            for id in c.here(NORTH) {
                if c.num(&format!("duty_{id}"))==3 {
                    c.move_to(&id,CCTV);
                    video=true;
                }
            }
            if video {
                let id=c.here(CCTV)[0].clone();
                c.shot(CCTV,"reveal",&id,"",&format!("{}把录像倒回开船前。一个只穿着一只雨鞋的小女孩掀起了装{}的铁盖，抱着饭盒钻下去，直到撞船都没出来。",c.name(&id),side(c,true)));
                for who in c.here(CCTV) {
                    c.seal(&who,&format!("你在北岸监控室看见圆圆钻进了装{}的舱口。",side(c,true)));
                }
            }
            if !c.here(NORTH).is_empty() {
                c.shot(NORTH,"lift","","","液压钳很沉。墙上的示意图画着怎么用它咬住舱盖的门闩，旁边挂着一条背带。");
            }
        }
        9 => {
            let crew=c.here(TRUCK);
            let binder=crew.iter().find(|i|c.num(&format!("duty_{i}"))==0);
            let cutter=crew.iter().find(|i|c.num(&format!("duty_{i}"))==1);
            if let Some(id)=cutter {
                c.shot(TRUCK,"cut",id,"",&format!("{}追上绳圈，在它套住人脚以前割断了靠水的那头。断口啪地打在车厢上，溅出一片水。",c.name(id)));
                c.set("dry",true);
            }
            if let Some(id)=binder {
                c.shot(TRUCK,"brace",id,"",&format!("{}把货车边的粗缆挂上趸船的铁钩。渡船被拽住，车轮撞上了挡板。",c.name(id)));
                c.set("moored",true);
            }
            if c.flag("opened") {
                captain(c);
            } else if !crew.is_empty() {
                let id=&crew[0];
                let k=c.ask(id,"轮胎边有个绳圈，前面两扇舱盖之间绷着一条红带子，底下有什么在晃。你在货车旁边，只够往一头伸手。",&[
                    "拿车上的铁钩勾起红带子",
                    "用轮挡把绳圈压在车轮下面",
                ],c.roll("钩还是压",2));
                if k==0 {
                    show_bag(c,id);
                } else {
                    c.set("dry",true);
                    c.shot(TRUCK,"brace",id,"",&format!("{}把轮挡楔进轮胎底下，绳圈被车轮压死了。",c.name(id)));
                }
            }
            // 不把北岸的录像、工具和楼下的人混成一份视野。
            if let Some(id)=c.here(NORTH).first() {
                let charge=if c.changed(NORTH,"液压钳电量"){2}else{1};
                c.set("charge",charge);
                c.shot(NORTH,"lift",id,"",&format!("{}背起液压钳。电量表上亮着{}格，按把手上的说明，一格够剪断一根铁闩。",c.name(id),charge));
            }
            c.close(NORTH,"液压钳电量");
            if let Some(id)=c.here(CCTV).first() {
                c.set("film",id);
                c.shot(CCTV,"look",id,"",&format!("{}用手机拍下女孩进舱的画面，揣好手机沿楼梯跑回快艇。",c.name(id)));
            }
            if !c.flag("dry") && !crew.is_empty() {
                let id=&crew[0];
                c.shot(TRUCK,"attack","",id,&format!("绳子一下套住{}的膝窝，拖着人撞上了车轮。等绳圈从脚上滑出去，裤腿已经叫铁皮豁开了。",c.name(id)));
                hurt(c,id,if crew.len()>1 {2}else{5});
            }
        }
        10 => {
            c.gather(MID);
            if c.flag("captain") {c.present(MID,&[CHEN]);}
            let dock=if c.flag("moored") { "粗缆吃住了力，渡船贴着趸船没再往下滑。" }
                else { "两条船只靠一截断栏杆勾着。渡船每往下游挪一点，栏杆就往外弯一点。" };
            c.shot(MID,"dock","","",&format!("还在搜救的人都到了江心趸船。{dock}从这儿跨一步，就能够着渡船的前舱。"));
            if c.flag("captain") && c.flag("lie") {
                c.shot(MID,"reach",CHEN,"",&format!("陈松朝装{}的舱盖一指。他把露出来的红带子往鞋底下塞了塞。",side(c,false)));
                c.say(MID,CHEN,"我刚才听见小姑娘在这边喊外婆！帮我撬开，我手伸不进去！");
            }
            if c.flag("bag") {
                c.shot(MID,"reveal","","",&format!("红带子从装{}的舱里伸出来。带子上挂的油布包破了，露出一叠钞票和车费账。账上今天多收了六辆货车的钱。",side(c,false)));
            }
            let film=c.get("film");
            if c.living(&film) {
                c.shot(MID,"reveal",&film,"",&format!("{}打开手机给大伙看。画面里，圆圆爬进了装{}的舱口。她把那只掉了的雨鞋留在了外面。",c.name(&film),side(c,true)));
                for id in c.here(MID) {c.seal(&id,&format!("录像拍到圆圆进了装{}的舱。",side(c,true)));}
            }
        }
        _ => unreachable!(),
    }
}

fn show_bag(c: &mut Chase<'_>, id:&str) {
    c.set("bag",true);
    c.shot(TRUCK,"pull",id,"",&format!("{}钩住了红带子。油布包的角被铁皮刮破了，几张湿钞票顺着甲板飘到车轮底下。",c.name(id)));
}

fn captain(c: &mut Chase<'_>) {
    let room=TRUCK;
    let empty=side(c,false);
    let now=format!("你是船主陈松。你把私收的超载车钱和账本藏在装{empty}的救生衣舱里。你只知道钱在哪，没看见孩子去了哪。油布包卡在孔里，离你几步远的货车还在晃，船边就是水。你需要有人帮着开盖，也怕钱被发现。");
    let choice=c.local(room,CHEN,&now,&[
        "用脚压住红带子，到趸船上谎称在这扇盖子底下听见了孩子",
        "拿车上的铁钩硬扯油布包，冒险毁掉账本",
        "松手，去帮忙稳住渡船，包留在原处",
    ],c.roll("船主保钱还是保命",3));
    c.set("captain",true);
    match choice {
        0 => {
            c.set("lie",true);
            c.shot(room,"hide",CHEN,"","陈松把红带子藏在鞋底下。他低头贴着舱盖听了一阵，眼睛却盯着卡在孔里的包。");
        }
        1 => {
            show_bag(c,CHEN);
            if !c.flag("dry") && !c.flag("moored") {
                c.set("captain",false);
                c.shot(room,"drag",CHEN,"","陈松弯腰去捞钱，一圈湿绳缠上了他的脖子。他翻过船沿，水下那只手连着绳子把他按了下去。");
                c.present(room,&[]);
            }
        }
        _ => {
            c.set("moored",true);
            c.shot(room,"brace",CHEN,"","陈松把带子一扔，抓起舢板上的缆绳，绕着趸船上的铁柱结结实实捆了三圈。");
        }
    }
}
