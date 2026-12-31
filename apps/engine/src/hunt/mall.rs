//! 一个人只有站在边上，才能把别人从里面拉回来。
//! 画面、房间和可接触的物体是判定的前提。鬼看不见人打了什么主意。
use super::*;

const E: &str = "中庭扶梯";
const SHOP: &str = "鞋店橱窗";
const FOOD: &str = "美食街";
const STEP: &str = "消防楼梯";
const TV: &str = "监控室";
const PUMP: &str = "卷帘机房";
const WALK: &str = "玻璃连廊";
const BED: &str = "床品区";
const STORE: &str = "仓库";
const LIFT: &str = "货梯";
const CAR: &str = "地下车库";
const WASH: &str = "洗车房";
const RAMP: &str = "卸货坡道";
const OUT: &str = "东门外";
const HAN: &str = "韩队长";
const KANG: &str = "小康";
const LIU: &str = "老刘";
const JUN: &str = "小军";

pub(super) fn step(c: &mut Chase<'_>) -> Result<(), String> {
    if c.alive().is_empty() {
        return Ok(());
    }
    match c.round() {
        1..=6 => glass(c),
        7..=14 => flood(c),
        15..=20 => exchange(c),
        21..=27 => dawn(c),
        _ => return Err("东门已关".into()),
    }
    Ok(())
}

fn lead(c: &Chase<'_>, salt: &str) -> String {
    let ids = c.alive();
    ids[c.roll(salt, ids.len())].clone()
}
fn second(c: &Chase<'_>, except: &str) -> String {
    c.alive()
        .into_iter()
        .find(|p| p != except)
        .unwrap_or_else(|| except.into())
}
fn find(c: &Chase<'_>, key: &str) -> String {
    let id = c.get(key);
    if c.living(&id) {
        id
    } else {
        lead(c, key)
    }
}
fn company(c: &mut Chase<'_>, room: &str, captain: bool) {
    let mut present = vec![];
    if !c.flag("lost_l") {
        present.push(LIU)
    }
    if !c.flag("lost_k") {
        present.push(KANG)
    }
    if captain && !c.flag("lost_h") {
        present.push(HAN)
    }
    c.present(room, &present);
}
fn kin(c: &Chase<'_>) -> &'static str {
    if c.flag("lost_l") {
        KANG
    } else {
        LIU
    }
}
fn log_all(c: &mut Chase<'_>, room: &str, note: &str) {
    for id in c.witnesses(room) {
        c.seal(&id, note)
    }
}
// 只有镜面照到救人那一刻，才记下它下一次能演的是谁、哪只手或哪件东西。
fn copy_grip(c: &mut Chase<'_>, id: &str, method: usize) {
    c.set("copied", id);
    c.set("grip", method);
    c.seal(
        id,
        [
            "你在鞋店抓住过老刘的手腕。",
            "你把一条皮带递给老刘，把他拖了出来。",
            "你把鞋架撞进了橱窗。",
        ][method],
    );
}

fn glass(c: &mut Chase<'_>) {
    match c.round() {
        1 => {
            c.present(E, &[KANG, LIU, HAN]);
            let id = lead(c, "谁离急停最近");
            c.set("front", &id);
            c.shot(
                E,
                "teeth",
                LIU,
                "",
                "老刘趴在下行扶梯的尽头。钢齿咬住了他的工装，正一寸寸把领口往他喉咙上勒。",
            );
            c.shot(
                E,
                "catch",
                KANG,
                LIU,
                "小康翻过扶手，搂住父亲。两条膝盖磕上铁板，咚的一声。",
            );
            c.say(E, KANG, "快！谁帮我按一下红的！");
            c.shot(
                E,
                "button",
                &id,
                KANG,
                &format!(
                    "急停钮就在{}腿边，红帽歪在铁圈里。老刘腰上的裁纸刀也摔了过来。",
                    c.name(&id)
                ),
            );
        }
        2 => {
            let id = c.get("front");
            let name = c.name(&id);
            let ok = c.changed(E, "扶梯急停");
            c.close(E, "扶梯急停");
            if ok {
                c.shot(E, "reset", &id, "", "歪掉的红帽咔的一响，自己弹正了。")
            }
            let a = c.ask(
                &id,
                "你离老刘和急停钮最近。小康已经有点抱不住了。",
                &[
                    "用掌根朝红钮上拍下去",
                    "捡起裁纸刀割开绷紧的衣领",
                    "从小康身后揪住老刘的肩膀，两人硬往外扯",
                ],
                c.roll("手先碰到什么", 3),
            );
            let hurt = match a {
                0 if ok => {
                    c.shot(
                        E,
                        "brake",
                        &id,
                        LIU,
                        &format!(
                            "{name}一掌拍下去。扶梯停了。小康挑开衣扣，把父亲从工装里剥了出来。"
                        ),
                    );
                    false
                }
                0 => {
                    c.shot(
                        E,
                        "jam",
                        &id,
                        LIU,
                        &format!("{name}拍了两下，按钮纹丝不动。老刘的脸一下子涨得发紫。"),
                    );
                    c.shot(E,"tear",KANG,LIU,"小康把手指插进领口，朝自己这边一扯。纽扣崩了一地。他的小指也跟着翻到了手背上。");
                    true
                }
                1 => {
                    c.shot(
                        E,
                        "cut_collar",
                        &id,
                        LIU,
                        &format!("{name}把刀尖挑进衣领。布一断，老刘整个人砸进了儿子怀里。"),
                    );
                    false
                }
                _ => {
                    c.shot(E,"tear",&id,LIU,&format!("{name}往后一坐，连人带衣服扯了出来。小康的右手还夹在里头，小指弯到了手背上。"));
                    c.hit(&id, 2);
                    true
                }
            };
            c.set("hand", hurt);
            c.goal("O01");
            c.shot(
                E,
                "rub",
                KANG,
                LIU,
                if hurt {
                    "小康抱着右手直吸凉气。老刘挣扎着坐起来，拿自己的衣摆裹住儿子的手。"
                } else {
                    "小康松开父亲，右手揉着磕青的膝盖。老刘摸了半天脖子，终于咳出一口气。"
                },
            );
            c.shot(
                E,
                "delay",
                KANG,
                LIU,
                "扶梯边有块广告玻璃。玻璃里面，小康的两只手还死死搂着他爸。",
            );
            log_all(
                c,
                E,
                if hurt {
                    "小康的右小指折了，老刘给他包住了。"
                } else {
                    "小康磕伤了右膝，走路有点跛。"
                },
            );
        }
        3 => {
            c.gather(SHOP);
            c.present(SHOP, &[KANG, LIU, HAN]);
            c.shot(
                SHOP,
                "kit_out",
                KANG,
                LIU,
                "老刘靠在试鞋凳上喘气。小康套上刚捡回来的鞋，一瘸一拐地去服务台拿药箱。",
            );
            c.present(SHOP, &[LIU, HAN]);
            c.shot(
                SHOP,
                "copy",
                LIU,
                KANG,
                "“爸！”隔着橱窗，小康跪在鞋架后，右手五根手指张得开开的。",
            );
            c.shot(
                SHOP,
                "touch",
                LIU,
                KANG,
                "老刘慌忙站起来，去拉儿子。玻璃还隔在中间，两只手居然握上了。",
            );
            c.shot(
                SHOP,
                "swallow",
                LIU,
                KANG,
                "砰。老刘的鼻梁撞上橱窗，血从玻璃里面流了下来。他半个人已经栽进去了。",
            );
        }
        4 => {
            let id = second(c, &c.get("front"));
            let other = second(c, &id);
            let n = c.name(&id);
            let m = c.name(&other);
            let shade = c.changed(SHOP, "防晒帘");
            c.close(SHOP, "防晒帘");
            if shade {
                c.shot(
                    SHOP,
                    "shade",
                    LIU,
                    "",
                    "防晒帘落下来，盖住了那张脸。老刘的肩膀卡在了帘子底下。",
                )
            }
            let a=c.ask(&id,"老刘后腰还露在外面，手在外头乱抓。脚边有一条搭在试鞋凳上的皮带，旁边一排带脚轮的铁鞋架。",&[
                "握住老刘的手腕，蹬住窗框往外拽","把皮带递到他手里，隔着皮带往后跑","用铁鞋架去撞他身旁那块玻璃"],c.roll("伸出去的手",3));
            match a {
                0 => c.shot(
                    SHOP,
                    "bare",
                    &id,
                    LIU,
                    &format!("{n}一把扣住老刘的手腕。隔着他薄薄的一层皮，有根指头也扣住了{n}。"),
                ),
                1 => c.shot(
                    SHOP,
                    "belt",
                    &id,
                    LIU,
                    &format!("{n}把皮带一头塞进老刘手里。往后一拉，铜搭扣深深陷进了他的手心。"),
                ),
                _ => c.shot(
                    SHOP,
                    "ram",
                    &id,
                    LIU,
                    &format!("{n}把铁架推得飞快。老刘偏过头，架子擦着他耳朵撞上了橱窗。"),
                ),
            }
            let b = c.ask(
                &other,
                &format!(
                    "{n}忙着救老刘。你身后是韩队长，左边有张长凳，货架后面还有条能侧身挤过去的缝。"
                ),
                &[
                    if a == 2 {
                        "拽住同伴的腰带，别让人跟着撞上去"
                    } else {
                        "搂住同伴的腰往后拔"
                    },
                    "用面前的长凳卡住老刘的膝弯",
                    "绕到玻璃侧面，推倒挡住视线的陈列架",
                ],
                c.roll("后边的人", 3),
            );
            let witnessed = b == 2 && !shade;
            c.set("saw_exit", witnessed);
            if witnessed {
                c.glimpse(SHOP,&other,"withdraw",LIU,&format!("{m}推开了货架。"),&format!("只有{m}站的这个角度看得见。老刘还没脱身，玻璃里面那五根指头就已经自己松开了。"));
            } else {
                c.shot(
                    SHOP,
                    ["back", "block", "shade_watch"][b],
                    &other,
                    &id,
                    &match b {
                        0 => format!("{m}搂住{n}的腰，使劲往后一拔。"),
                        1 => format!("{m}把试鞋凳塞进老刘膝弯，拿两条腿抵住。"),
                        _ => format!("{m}绕过货架，帘子后面只剩下个空架子。"),
                    },
                );
            }
            // 鬼主动放弃单次机会。遮帘或砸碎成像区能让它错过刚才的手法。
            if !shade && a < 2 {
                copy_grip(c, &id, a)
            } else if a == 2 {
                c.set("broken", true);
                if b != 2 {
                    c.hit(&id, 2)
                }
            }
            c.set("rescuer", &id);
            c.shot(
                SHOP,
                "release",
                LIU,
                &id,
                if a == 2 {
                    "蛛网似的裂纹爬满玻璃。老刘从裂纹正中跌出来，和鞋架一起翻倒在地。"
                } else {
                    "老刘一下子轻了。他滚回地面，鼻子上还挂着血，两手忙着摸自己的腿。"
                },
            );
            c.present(SHOP, &[KANG, LIU, HAN]);
            c.shot(
                SHOP,
                "kit_in",
                KANG,
                LIU,
                "一只白药箱摔在地上。小康从服务台跑回来了。",
            );
            c.say(SHOP, KANG, "爸？我才走了多大会儿，你怎么又摔了？");
        }
        5 => {
            c.shot(
                SHOP,
                "print",
                HAN,
                LIU,
                if c.flag("broken") || c.changed(SHOP, "防晒帘") {
                    "韩队长挨着窗框跪下，把手掌贴上旁边那块完好的玻璃。里面有只手也贴了上来。"
                } else {
                    "韩队长跪在老刘跌出来的地方，把手掌贴上去。隔着玻璃，有只手也贴了过来。"
                },
            );
            c.shot(
                SHOP,
                "badge",
                HAN,
                "",
                "他钥匙串上有两张工牌。韩勇，韩军。照片里，两个人长得一模一样。",
            );
            c.shot(
                SHOP,
                "offer",
                HAN,
                JUN,
                "穿旧保安服的男人站在玻璃里面，光着脚。韩队长从喉咙里挤出两个字。",
            );
            c.say(SHOP, HAN, "小军……");
            c.shot(SHOP,"point_water",HAN,JUN,"那人指指地上的水，又指指远处的货梯。地砖上有一小摊水。他的脚跟刚到水边，就不往前走了。");
        }
        6 => {
            let trusted=c.local(SHOP,HAN,"你是韩勇，保安队长。弟弟小军去年冬天在货梯值班时失踪。你坐了一冬天的夜班，头一次看见人从玻璃里活着回来。你偷偷在附近接好了试水阀，钥匙还在手里。弟弟脚下那点水只够走一步。你也看到了老刘流的血。",&[
                "拧开试水阀，让水一直淌到货梯，给弟弟铺条路","先倒半桶水，看看他能不能跟出来","锁住试水阀，砸开柜门去拿消防斧"],c.roll("韩勇拿钥匙",3));
            c.set("valve", trusted);
            c.seal(
                HAN,
                [
                    "你亲手拧开了试水阀，让整层楼的喷头喷水。",
                    "你倒水试了试，整桶水都被拖翻了。",
                    "你锁住了试水阀，拿过一把斧子。",
                ][trusted],
            );
            match trusted {
                0 => c.shot(
                    SHOP,
                    "turn_water",
                    HAN,
                    "",
                    "韩队长用肩膀挡住了消防箱。柜子里咔哒一响，天花板上的喷头一齐朝下喷水。",
                ),
                1 => c.shot(
                    SHOP,
                    "pour",
                    HAN,
                    JUN,
                    "韩队长把拖布桶往前一倾。水流过第二块地砖，那双赤脚便跟着往前走了一步。",
                ),
                _ => c.shot(
                    SHOP,
                    "axe",
                    HAN,
                    JUN,
                    "韩队长锁了试水阀，抡起消防斧。玻璃里的人突然跪了下来。斧头劈在鞋架上。",
                ),
            }
            if trusted == 1 {
                c.shot(
                    SHOP,
                    "spill",
                    HAN,
                    "",
                    "半桶水还没倒完，桶底突然一沉。有人从桶里攥住了提手。剩下的水全泼了。",
                )
            }
            c.shot(SHOP,"edge",JUN,HAN,if trusted==0{"顶灯的倒影在地上接成一条白线。赤脚男人低头钻进白线，贴着地面飞快地爬了出去。"}else if trusted==1{"那双脚到了水印尽头就停下了。韩队长捧起清洁车上的钢盘，小心翼翼地把那摊水舀了进去。"}else{"斧头砍破了柜子后面的水管。细细一股水，顺着瓷砖缝流向摆满了长桌的美食街。那张脸跟上去了。"});
            log_all(c, SHOP, "玻璃里的男人没穿鞋，水淌到哪里，他就能走到哪里。");
        }
        _ => {}
    }
}

fn flood(c: &mut Chase<'_>) {
    match c.round() {
        7 => {
            c.gather(FOOD);
            company(c, FOOD, true);
            let wide = c.num("valve") == 0;
            c.shot(FOOD,"diner",HAN,KANG,if c.num("valve")==2{"水从桌腿下面溜了进来，一股扎进洗地机下的积水里。片刻功夫，地砖上就照出了一个完整的人形。"}else if wide{"小康架起老刘，沿着收了摊的美食街往外跑。水从桌脚间追来，赶在他们前面淹过了楼梯口。"}else{"韩队长落在最后。老刘洗地的车也让他推了过来。车上端端正正放着一盘水。"});
            if c.num("valve") == 1 {
                c.shot(
                    FOOD,
                    "tray",
                    HAN,
                    JUN,
                    "盘子里有张脸，鼻尖贴着水面。车轮轧上一根电线，整盘水都泼在了桌子底下。",
                );
            }
            let marked = c.get("copied");
            let rescuer = c.get("rescuer");
            let watcher = second(c, &rescuer);
            let plan = if marked.is_empty() {
                1
            } else {
                let tool = if c.num("grip") == 1 { "皮带" } else { "手" };
                let way = if c.num("valve") == 1 {
                    "清洁车上的水打翻了，你已到了桌下的水面。"
                } else {
                    "水流把两处地面的倒影连到一起，你从鞋店追到桌下。"
                };
                c.stalk(&format!("隔着鞋店玻璃，你见一个保安用{tool}把人拖了回去，另一个在侧边搭手。你故意放人，带队的男人上了钩。{way}洗地机的吸水管通到水里。那两个保安正在经过，救人的那个在前，另一个跟在后面。"),&[
                    "照着救人的手势绊倒前面的人，等后面的人伸手","绕到桌脚后面，趁后一个落了单勾住袜子","绊倒救人的那个，悄悄把另一只手送进吸水管。有人开动洗地机就换个人抓"],c.roll("水下的手",3))
            };
            c.set("played_back", plan != 1);
            c.set("pipe_trap", plan == 2);
            let victim = if plan != 1 { rescuer } else { watcher };
            let v = c.name(&victim);
            c.set("first_target", &victim);

            if plan == 1 {
                c.shot(FOOD,"heel",&victim,"",&format!("{v}一脚踩进桌下的水里，再抬脚时鞋没跟上来。鞋里有根细长的手指，勾住了袜口。"));
            } else if c.num("grip") == 1 {
                c.shot(FOOD,"lasso",&victim,"",&format!("桌下传来铜搭扣磕地的声音。{v}低头一看，刚才救老刘那条皮带，已经在自己脚脖子上绕了一圈。"));
            } else {
                c.shot(FOOD,"wrist",&victim,"",&format!("桌子底下，一只手扣住了{v}的脚腕。拇指往里，四指朝外。跟刚才{v}抓老刘的手势一模一样。"));
            }
            c.shot(
                FOOD,
                "sink",
                &victim,
                "",
                &format!("{v}猛地仰倒。水刚没过鞋面，一条腿却已经陷到了大腿根。"),
            );
            if plan == 2 {
                c.shot(
                    FOOD,
                    "hose",
                    "",
                    "",
                    "旁边的洗地机还没通电，透明的吸水管里，就有四个指节挨个儿弯了起来。",
                );
            }
        }
        8 => {
            let id = c.get("first_target");
            let ally = second(c, &id);
            let v = c.name(&id);
            let a = c.name(&ally);
            let k = c.ask(
                &id,
                "你的一条腿沉进了水里。手边只有一张能折叠的桌子、一根桌布，和小康朝你递来的手。",
                &[
                    "抱紧铁桌腿，把身子横过来",
                    "用手边的桌布包住水下那条腿，往脚下塞",
                    "抓住小康的手，让他往后拽",
                ],
                c.roll("倒地", 3),
            );
            c.shot(
                FOOD,
                ["table", "cloth", "chain"][k],
                &id,
                if k == 2 { KANG } else { "" },
                &match k {
                    0 => format!("{v}死死抱住桌腿。桌底的折叠扣一弹，半张桌面朝脸上拍了下来。"),
                    1 => format!("{v}扯下桌布往腿边塞。布沿一浸湿，里面露出一小截干燥的地砖。"),
                    _ => format!("{v}握住小康的手。小康往后一坐，鞋底在水里打了个滑。"),
                },
            );
            let b = c.ask(
                &ally,
                &format!("你在{v}身边。洗地机后头带着吸水扒，钥匙还插着。水下的东西还在拽人。"),
                &[
                    "扑过去，把人从水边拉开",
                    "倒开洗地机，让吸水扒刮过那片水",
                    "踢断桌脚，把桌面整个压向水里的手",
                ],
                c.roll("来拉的人", 3),
            );
            let trapped = c.flag("played_back");
            let hose = c.flag("pipe_trap");
            let rescue =
                b == 1 || k == 1 || (k == 0 && b == 2) || (b == 0 && (!trapped || hose) && k == 0);
            match b {
                0 => c.shot(
                    FOOD,
                    "hold",
                    &ally,
                    &id,
                    &format!("{a}扑过去抱住{v}。脚下那点水顺着两个人的衣服往上爬。"),
                ),
                1 => c.shot(
                    FOOD,
                    "scrub",
                    &ally,
                    &id,
                    &format!("{a}拧动钥匙，洗地机倒着撞了过来。橡皮刮条过处，水光一分为二。"),
                ),
                _ => c.shot(
                    FOOD,
                    "fold",
                    &ally,
                    &id,
                    &format!("{a}一脚踹掉活扣，整张桌面砸进水里。汤碗碎了一地。"),
                ),
            }
            if rescue {
                let severed = b == 1 || k == 1;
                c.shot(
                    FOOD,
                    "haul",
                    &ally,
                    &id,
                    &format!(
                        "{}{v}的小腿在干地上狠狠磕了一下。",
                        if severed {
                            "水里那只手还在往下拽，五根指头却捏了个空。"
                        } else {
                            "连人带桌翻了个个儿，水里那只手失了准，抓住了桌脚。"
                        }
                    ),
                );
                c.hit(&id, if b == 1 { 2 } else { 4 });
                c.set("swept", severed);
                if severed {
                    log_all(c, FOOD, "水一断开，拖人的手就够不到了。");
                }
                if b == 1 && hose {
                    c.shot(
                        FOOD,
                        "hose_grip",
                        &ally,
                        "",
                        &format!(
                            "钥匙回了位，马达还在转。吸水管绕着{a}的脖子拧了一圈，猛地往下缩。"
                        ),
                    );
                    if k == 1 {
                        c.shot(
                            FOOD,
                            "cloth",
                            &id,
                            &ally,
                            &format!("{v}把桌布往吸水口里一塞。马达尖叫着停了，{a}这才喘上气。"),
                        );
                        c.hit(&ally, 4);
                    } else {
                        c.shot(FOOD,"drown",&ally,"",&format!("{a}双膝跪地，整张脸扣进了水里。刚捞上来一个，水里已经又有了一个人。"));
                        c.fatal(&ally);
                    }
                }
            } else {
                if k == 2 {
                    c.shot(
                        FOOD,
                        "part",
                        KANG,
                        &id,
                        if c.flag("hand") {
                            "小康那根折了的小指受不住劲。他急得拿牙咬住衣袖，布却从线缝撕开了。"
                        } else {
                            "小康两脚往后蹬，磕青的膝盖刚一受力就软了。两只手就这么滑开了。"
                        },
                    );
                }
                c.shot(FOOD,"drown",&id,&ally,&format!("{v}的脑袋沉了下去。隔着一层水，嘴还张着。最后一串气泡从嘴里冒出来，把水上那张脸搅碎了。"));
                c.fatal(&id);
                if b == 0 {
                    c.hit(&ally, 3)
                }
            }
        }
        9 => {
            c.gather(STEP);
            company(c, STEP, true);
            c.shot(
                STEP,
                "mat",
                KANG,
                LIU,
                "小康把门口的黑胶垫翻了个面，干的一面朝上。几只湿脚踩上去，底下那张脸没跟上来。",
            );
            c.shot(
                STEP,
                "wedge",
                HAN,
                "",
                "韩队长的鞋跟带掉了门楔。铁门朝落在最后的人弹了回来。",
            );
            c.shot(STEP,"fork","","","楼上的防火卷帘正在往下落。左边是监控室，墙上有通话器。右边是机房，能管水泵和卷帘。两条路都通往四楼连廊。");
            log_all(c, STEP, "黑胶垫翻到干的一面，水里的脸过不来。");
        }
        10 => {
            let pack = c.alive();
            let wedged = c.changed(STEP, "消防门");
            c.close(STEP, "消防门");
            let tail = pack.last().unwrap();
            if wedged {
                c.shot(
                    STEP,
                    "wedged",
                    tail,
                    "",
                    "地上的门楔滚进门缝，正好把门顶住。",
                )
            } else {
                c.shot(
                    STEP,
                    "pin",
                    tail,
                    "",
                    &format!(
                        "{}侧身挤进门缝，肩膀让门框夹了个正着。痛得半边手都抬不起来。",
                        c.name(tail)
                    ),
                );
                c.set("limp", tail);
                c.hit(tail, 2);
            }
            // 脱险先分路。所有人可自己选去向，按第一人喊出的公开话接续，不共享编号。
            let mut routes = vec![];
            c.shot(
                STEP,
                "stairs",
                KANG,
                LIU,
                "小康背起父亲往连廊跑。楼上传来铁门反锁的声音。韩队长先一步上去了。",
            );
            c.present(STEP, &[]);
            company(c, WALK, true);
            for (n, id) in c.alive().iter().enumerate() {
                let choice=c.ask(id,if pack.len()==1{"只剩你一个。父子俩已经往桥上走了，你只赶得及跑一边。"}else{"父子俩先去连廊。你和其他保安可以分开，也可结伴。机房能停泵，监控室能提醒桥上的人。只赶得及一处。"} ,&[
                    "去监控室找人，接走廊通话器","钻进卷帘机房找水泵和电闸"],(n+c.roll("岔口",2))%2);
                routes.push((id.clone(), if choice == 0 { TV } else { PUMP }));
            }
            for (id, r) in routes {
                c.move_to(&id, r)
            }
            let tv = c.here(TV);
            let pump = c.here(PUMP);
            c.set("split", !tv.is_empty() && !pump.is_empty());
            if let Some(id) = tv.first() {
                c.shot(
                    TV,
                    "cctv",
                    id,
                    "",
                    "屏幕上，韩队长扯掉连廊口的防滑垫，把一双崭新的白球鞋摆在货梯前面。",
                );
                c.shot(TV,"watch",id,HAN,if pump.is_empty(){"隔壁机房里没有人。水正沿着地面的排水槽往连廊流，卷帘已经降到半人高。"}else{"另一幅画面上，机房里的人背后的卷帘正在降。旁边的排水槽里，有个人贴着槽底往那双鞋爬。"});
                log_all(c, TV, "从监控看见韩队长亲手撤掉防滑垫，摆了双新鞋。");
            }
            if let Some(id) = pump.first() {
                c.shot(
                    PUMP,
                    "pump",
                    id,
                    "",
                    "有水顺着排水槽往连廊流。总闸下贴着张发黄的纸，写着断电时卷帘停在原处。",
                );
                c.shot(
                    PUMP,
                    "closing",
                    id,
                    "",
                    "水泵的手轮藏在机柜后面。要够着它，得把半边身子探进正往下落的卷帘底下。",
                );
                log_all(c, PUMP, "机房总闸会断电，卷帘停在原处。");
            }
        }
        11 => controls(c),
        12 => {
            let meet = !c.here(TV).is_empty() && !c.here(PUMP).is_empty();
            c.gather(WALK);
            company(c, WALK, true);
            let first = lead(c, "跑上连廊");
            let wet = c.flag("bridge_wet");
            c.shot(WALK,"meet",&first,KANG,if meet{"两扇门同时被撞开。监控室和机房出来的人在连廊碰了头。小康背着父亲，已经跑到桥心。"}else{"通道尽头是横跨天井的玻璃桥。小康背着老刘，正走到桥心。"});
            if c.flag("alert") {
                c.shot(
                    WALK,
                    "floor_mat",
                    KANG,
                    "",
                    "刚才听到喇叭响，小康就把丢在栏杆边的胶垫捡了回来。一直拖在身后。",
                );
            }
            if wet {
                c.shot(
                    WALK,
                    "track",
                    KANG,
                    LIU,
                    "水爬上连廊，追到了小康脚底下。有双赤脚倒挂在玻璃桥底，跟他一步一步地走。",
                );
            } else {
                c.shot(
                    WALK,
                    "dry_bridge",
                    KANG,
                    LIU,
                    "水停在走廊尽头。一张男人的脸贴着水边来回游了两次，没能上桥。",
                );
            }
            c.shot(
                WALK,
                "fracture",
                KANG,
                LIU,
                "咔。小康背上的老刘突然不动了。脚底那道裂缝正从螺栓孔往桥边跑。",
            );
            c.shot(
                WALK,
                "edge_hang",
                LIU,
                KANG,
                "小康一跤扑倒。老刘翻过断口，两手抓着儿子的腰带，悬在了四层楼高的天井里。",
            );
        }
        13 => bridge(c),
        14 => {
            c.gather(BED);
            company(c, BED, false);
            let person = kin(c);
            c.shot(BED,"run_beds",person,"",if c.flag("lost_l"){"小康跑过两排床，裤兜里的手机响了。他拿出来看了一眼，扶着床头慢慢蹲了下去。屏幕上，来电人是“爸”。"}else{"床品区的门虚掩着。老刘一头撞进去，连人带枕头滚下了样板床。小康回身去拴门。"});
            c.present(
                BED,
                if c.flag("lost_l") {
                    &[KANG, HAN]
                } else {
                    &[KANG, LIU, HAN]
                },
            );
            c.shot(
                BED,
                "sneak",
                HAN,
                "",
                "门后有人压低嗓子在打电话。是韩队长。",
            );
            c.say(BED, HAN, "妈，今天别插门。小军也回家吃早饭。");
            c.shot(
                BED,
                "locker",
                HAN,
                JUN,
                "他把手机塞回兜里。床尾的穿衣镜里，一个跟他一模一样的男人赤着脚，朝他伸出了手。",
            );
        }
        _ => {}
    }
}

fn controls(c: &mut Chase<'_>) {
    let tv = c.here(TV);
    let pump = c.here(PUMP);
    let cell = c.changed(TV, "应急电池");
    let drain = c.changed(PUMP, "泄水口");
    c.close(TV, "应急电池");
    c.close(PUMP, "泄水口");
    let mut observe = 3;
    if let Some(id) = tv.first() {
        if c.num("valve") == 0 {
            c.shot(TV,"rewind",id,HAN,"刚才鞋店的画面还留在角落里。这个角度能看清，韩队长朝左拧了两圈试水阀，才抬头去看喷头。");
        }
        if cell {
            c.shot(
                TV,
                "cell",
                id,
                "",
                "备用电池的指示灯亮起来，墙上喇叭里响了一声电流杂音。",
            )
        }
        observe = c.ask(
            id,
            if pump.is_empty() {
                "眼下你只够碰一个键。机房空着，连廊那头小康正背着父亲往前赶。"
            } else {
                "监控只有画面，听不见机房的人说话。指示灯每灭一盏，卷帘就往下落一截。"
            },
            &[
                "拿起通话器，让小康先把防滑垫捡回来",
                "用远控把机房出口的卷帘倒着升起来",
                "放下连廊入口的挡水板，堵住排水槽",
            ],
            c.roll("屏幕", 3),
        );
    }
    let mut action = 3;
    if let Some(id) = pump.first() {
        if drain {
            c.shot(
                PUMP,
                "drain",
                id,
                "",
                "泄水口的锈皮绷裂了。槽里的水打着旋往下漏。",
            )
        }
        action = c.ask(
            id,
            "卷帘还在下落，手轮能关泵，总闸同时管卷帘、水泵和隔壁的电。墙角有把铁扳手。",
            &[
                "拉下总闸，让卷帘停在半空",
                "钻进机柜后面，直接拧死水泵手轮",
                "把扳手卡进卷帘滑轨，先把路留出来",
            ],
            c.roll("机柜", 3),
        );
    }
    let current = action != 0 || cell;
    c.set("power", action != 0);
    c.set("alert", current && observe == 0);
    let lifted = observe == 1 && current;
    // 断泵不能消掉已经淌到脚下的水。只有排空或截断才破坏连续水路。
    let wide = c.num("valve") == 0;
    let wet = !drain && !(current && observe == 2) && (wide || action >= 2);
    c.set("bridge_wet", wet);
    if let Some(id) = pump.first() {
        c.shot(
            PUMP,
            ["blackout", "wheel", "bar"][action],
            id,
            "",
            [
                if cell {
                    "总闸落下。水泵的嗡鸣断了，卷帘悬在了半腰。门缝里还透着隔壁的蓝光。"
                } else {
                    "总闸拉到底。泵停了，卷帘卡在半腰，连隔壁的灯也灭了。"
                },
                "水泵停了。伸出去的手还没抽回来，门底的铁条已经压住了后颈。",
                "扳手咬住滑轨。卷帘往下一沉，手柄弯成了弓。",
            ][action],
        );
    }
    if let Some(id) = tv.first() {
        if current {
            c.shot(
                TV,
                ["speaker", "reverse", "sluice"][observe],
                id,
                "",
                [
                    "喇叭把声音送到了桥头。小康停下，回身去找那块胶垫。",
                    "卷帘倒着升了起来。藏在门后那道影子忽地缩到了下面。",
                    "一排矮铁板从地面翻起来，水被拦在桥头。",
                ][observe],
            );
        } else {
            c.shot(
                TV,
                "dark",
                id,
                "",
                "没等按键亮起来，六块屏幕一齐黑了。屋里突然只剩自己的呼吸声。",
            );
            c.shot(
                TV,
                "black_hand",
                id,
                "",
                &format!(
                    "最下面那块黑屏里，{}的倒影朝前探了一下头。屏幕的一个尖角划开了眉骨。",
                    c.name(id)
                ),
            );
            c.hit(id, 3);
        }
    }
    if let Some(id) = pump.first() {
        if action == 1 {
            if lifted || pump.len() > 1 || drain {
                let other = if !lifted && pump.len() > 1 {
                    pump[1].as_str()
                } else {
                    ""
                };
                let how = if lifted {
                    "卷帘突然往回升。"
                } else if !other.is_empty() {
                    "身后的同伴插进一肩，顶住了卷帘。"
                } else {
                    "积水一退，露出一截检修坑。"
                };
                c.shot(
                    PUMP,
                    "neck",
                    id,
                    other,
                    &format!("{how}{}低头往前一滚，擦着铁条钻了出来。", c.name(id)),
                );
                c.hit(id, 2);
            } else {
                c.shot(
                    PUMP,
                    "crush",
                    id,
                    "",
                    &format!(
                        "{}用手掌顶着铁条往外挪。卷帘一顿，猛地砸到了底。",
                        c.name(id)
                    ),
                );
                c.fatal(id);
            }
        } else {
            c.shot(
                PUMP,
                "duck",
                id,
                "",
                &format!(
                    "{}从门下滚了出来。隔着一道铁皮，头顶响起指甲抓挠的声音。",
                    c.name(id)
                ),
            );
            if action == 2 && !lifted {
                c.hit(id, 2)
            }
        }
    }
}

fn bridge(c: &mut Chase<'_>) {
    let ids = c.alive();
    let id = ids[0].clone();
    let helper = second(c, &id);
    let alone = ids.len() == 1;
    let wet = c.flag("bridge_wet");
    let mat = c.flag("alert");
    let lift = c.changed(WALK, "清洁吊篮");
    c.close(WALK, "清洁吊篮");
    if lift {
        c.shot(
            WALK,
            "basket",
            LIU,
            KANG,
            "一只清洁吊篮从桥底升了起来，停在老刘脚下半臂远的地方。",
        )
    }
    let dad=c.local(WALK,LIU,"你是老刘。你悬在四楼，手腕快断了。你儿子小康的腰带正往外滑。你能摸到嵌在水泥梁上的一枚粗螺栓。",&[
        "松开一只手抓螺栓，给儿子卸一点力","先抓牢皮带，等上面的人搭把手","把皮带往上一送，两手都去攀梁"],c.roll("做父亲的",3));
    if dad == 0 {
        c.shot(
            WALK,
            "bolt_grip",
            LIU,
            KANG,
            "老刘左手扣住梁底的螺栓，右手还钩着儿子的腰带。",
        )
    }
    if dad == 2 {
        c.shot(
            WALK,
            "beam",
            LIU,
            KANG,
            "老刘把皮带往上一送，整个身子朝梁上荡过去。儿子猛地一扑，又抓住了他一只袖子。",
        )
    }
    let approach = c.ask(
        &id,
        "你离小康最近。老刘悬在断口下，玻璃裂口还在往两边裂。旁边是固定在水泥柱上的不锈钢栏杆。",
        &[
            "一手抱栏杆，一手去够老刘",
            "趴下压住小康的腿，给他支撑",
            "跨过裂口，去拖老刘的胳膊",
        ],
        c.roll("桥上", 3),
    );
    let n = c.name(&id);
    c.shot(
        WALK,
        ["rail", "legs", "leap"][approach],
        &id,
        if approach == 1 { KANG } else { LIU },
        &match approach {
            0 => format!("{n}勾住栏杆，把身子探出去。老刘腾出一只手往上够，手指还差一截。"),
            1 => format!("{n}扑到小康脚边，用身体压住他的两条腿。小康整个人猛地往下一沉。"),
            _ => format!("{n}跨上那块裂开的玻璃，手指插进老刘的后领。裂纹顺着鞋底爬了过来。"),
        },
    );
    let support = if alone {
        3
    } else {
        c.ask(
            &helper,
            "有人已经扑到断口边。桥头有一根保洁用的伸缩杆。你面前的铝合金窗框可以用来搭桥。",
            &[
                "用伸缩杆的弯钩去勾老刘的裤带",
                "把窗框放倒，压在裂口两边",
                "扑上去从后面抱住同伴",
            ],
            c.roll("桥边", 3),
        )
    };
    if !alone {
        c.shot(
            WALK,
            ["pole", "frame", "back"][support],
            &helper,
            if support == 0 { LIU } else { &id },
            &format!(
                "{}{}",
                c.name(&helper),
                [
                    "扳开伸缩杆，弯头刚好挂住老刘的裤带。",
                    "把拆下的铝窗框横搭在裂口上。",
                    "从背后一把搂住同伴的腰。"
                ][support]
            ),
        );
    }
    let risky = wet && !mat;
    if risky {
        c.shot(
            WALK,
            "under",
            KANG,
            "",
            "一只赤脚从桥底踩了上来，隔着水光，踩上小康撑在玻璃上的手。",
        )
    }
    let heavy = approach == 2 && support != 1;
    let saved = lift
        || support == 0
        || (approach == 2 && support == 1)
        || (dad == 0 && approach == 0 && !risky)
        || (!risky && dad != 2 && (support == 2 || approach == 1));
    if saved {
        c.shot(
            WALK,
            if lift { "net" } else { "bridge_pull" },
            LIU,
            KANG,
            if lift {
                "吊篮擦过桥沿。老刘双脚一落地，小康立刻把他拽了上来。"
            } else {
                "老刘一肘撑在水泥沿上，儿子抱住他的头，硬把他拖了上来。"
            },
        );
    } else {
        c.shot(WALK,"drop",LIU,KANG,"小康两只手往下一捞，只碰到了父亲的指尖。老刘掉了下去。四楼底下传来一声巨响，中庭的雨棚塌了一块。");
        c.set("lost_l", true);
        company(c, WALK, true);
        c.shot(
            WALK,
            "empty",
            KANG,
            "",
            "小康趴在断口上。两只手还在往上捞。",
        );
    }
    if heavy || risky && approach == 0 && support == 0 {
        if lift || support == 2 || ids.len() >= 3 {
            let helper = if ids.len() >= 3 { &ids[2] } else { &helper };
            c.shot(
                WALK,
                "rescue",
                helper,
                &id,
                &format!(
                    "{n}一脚踩空，半边身子磕在{}",
                    if lift {
                        "清洁吊篮的钢索上。"
                    } else {
                        "断口上。身后有人扯住衣领，把人拽了回来。"
                    }
                ),
            );
            c.hit(&id, 4);
        } else {
            c.shot(
                WALK,
                "fall",
                &id,
                "",
                &format!("又一块玻璃翻了下去。{n}的手在栏杆上滑了一下，没抓住。"),
            );
            c.fatal(&id);
        }
    } else if approach == 1 && risky {
        c.hit(&id, 3);
    }
    if wet && !c.alive().is_empty() {
        c.shot(
            WALK,
            "ghost_pass",
            HAN,
            JUN,
            "那双赤脚离开断口，沿水迹跑到了对面。韩队长就等在那里。",
        )
    } else if !c.alive().is_empty() {
        c.shot(WALK,"cart_mirror",HAN,JUN,"一面穿衣镜从对面滑来，下沿刚碰到水，赤脚的人影就站了起来。一根尼龙绳绷紧了。桥那头，韩队长正拼命往回拽。")
    }
}

fn exchange(c: &mut Chase<'_>) {
    match c.round() {
        15 => {
            c.say(BED,HAN,"小军去年冬天值班，在这楼的货梯口丢的。那天也有人听见他喊。我找了一晚上，连他一只鞋都没找到。");
            c.shot(
                BED,
                "price",
                JUN,
                KANG,
                "镜里的男人张开嘴，拿一根手指指着小康。手指朝里一勾，再指指自己，朝外一勾。",
            );
            c.shot(BED,"worry",HAN,JUN,"韩队长往前挪了一步，镜子里的弟弟却往后让。他又拿出一只白球鞋。那个人连看也没看一眼。");
            c.say(BED, HAN, "妈给你纳的鞋垫，你不看一眼？");
            match c.roll("弟弟的回信", 3) {
                0 => c.glimpse(
                    BED,
                    HAN,
                    "sign",
                    JUN,
                    "韩队长突然把手背到了身后。",
                    "镜里那人的小指勾着无名指。小时候弟弟挨了欺负，就偷偷这样向他求救。",
                ),
                1 => c.glimpse(
                    BED,
                    HAN,
                    "sign",
                    JUN,
                    "韩队长盯着弟弟的嘴。",
                    "里面那两颗门牙都是好的。小军八岁时磕掉了半颗门牙，再也没补过。",
                ),
                _ => c.seal(
                    HAN,
                    "他不肯穿家里带来的鞋。你曾向母亲发誓，只要能把弟弟带回来，你拿命换都行。",
                ),
            }
            let mut responders = c.alive();
            responders.sort_by_key(|p| {
                !c.track
                    .anchors
                    .get(p)
                    .is_some_and(|f| f.iter().any(|v| v.contains("防滑垫")))
            });
            let id = responders[0].clone();
            let n = c.name(&id);
            let act = c.ask(
                &id,
                "穿衣镜立在带轮子的底座上。韩队长盯着小康。你手里攥着床单，旁边还有把消防锤。",
                &[
                    "扯开大床单把镜子整个蒙住",
                    "朝镜子正中央砸一锤",
                    "先把小康拉到自己身后，隔开他和韩队长",
                ],
                c.roll("旧工牌", 3),
            );
            let easy = c.changed(BED, "样板床");
            c.close(BED, "样板床");
            c.set("glass", act);
            match act {
                0 => c.shot(
                    BED,
                    "sheet",
                    &id,
                    JUN,
                    &format!("{n}一抖床单，盖了个严实。白布底下，五个指头朝外撑了两下。"),
                ),
                1 => c.shot(
                    BED,
                    "smash",
                    &id,
                    JUN,
                    &format!("锤子落下去，{n}面前全是碎片。每一片里都有一张张开的嘴。"),
                ),
                _ => c.shot(
                    BED,
                    "shield",
                    &id,
                    KANG,
                    &format!("{n}拽开小康，挡在他前头。镜子里那根手指也跟着移了过来。"),
                ),
            }
            if easy {
                c.shot(
                    BED,
                    "push_bed",
                    &id,
                    HAN,
                    "样板床的轮子松了。韩队长扶了把床头，一下滑开两米，跟小康隔了张床。",
                )
            }
            let plan=c.local(BED,HAN,"你是韩勇。你亲眼见过老刘从玻璃里出来。你找了弟弟一年，刚许诺带他回家吃早饭。镜子里的弟弟指着小康跟你比画了一进一出。离开这里只能坐货梯。",&[
                "先骗小康跟你走，进货梯再拉他去换弟弟","拿自己去跟弟弟换，放其他人走","不信了，抓起备用钥匙，带人从货梯逃出去"],c.roll("一命抵一命",3));
            c.set("bargain", plan);
            c.set("delay", easy || act == 2);
            c.seal(
                HAN,
                [
                    "你在床品区打算拿小康换弟弟，藏了腕带。",
                    "你在床品区决定自己去换弟弟，把工牌交给了小康。",
                    "你把货梯钥匙交给小康，打算带人逃出去。",
                ][plan],
            );
            match plan{
                0=>c.glimpse(BED,HAN,"hook",KANG,"韩队长摸出货梯钥匙，朝小康招招手。","他把另一只手藏在背后，悄悄把腕带绕了个活扣。"),
                1=>c.shot(BED,"substitute",HAN,"","韩队长把自己那张工牌摘下来，放进小康手里。他看了一眼货梯的方向，把弟弟的工牌攥进掌心。"),
                _=>c.shot(BED,"keys",HAN,KANG,"韩队长一把扯断钥匙圈，把货梯钥匙塞给小康。走的时候，他用鞋跟碾碎了弟弟的工牌。"),
            }
        }
        16 => {
            c.gather(STORE);
            company(c, STORE, true);
            let who = c.get("rescuer");
            let keeper = if c.num("bargain") == 2 { KANG } else { HAN };
            if c.num("glass") == 0 {
                c.shot(
                    STORE,
                    "covered",
                    HAN,
                    "",
                    "一角白床单从后面拖了出来。蒙着穿衣镜，谁也看不见仓库里的人。",
                );
            } else if c.num("glass") == 1 {
                c.shot(
                    STORE,
                    "chip",
                    HAN,
                    "",
                    "韩队长鞋底粘了片碎玻璃。每迈一步，底下就传来一声轻轻的“哥”。",
                );
            } else {
                c.shot(
                    STORE,
                    "rolling",
                    KANG,
                    HAN,
                    if c.num("bargain") == 0 {
                        "穿衣镜跟着滑过门槛。小康把镜框推到门后，盯着韩队长藏在身后的手。"
                    } else {
                        "穿衣镜跟着滑过门槛。小康把镜框推到门后。仓库深处响起一阵急促的车轮声。"
                    },
                );
            }
            c.shot(STORE,"cart",keeper,KANG,&format!("仓库的货梯亮着绿灯。{keeper}弯腰去开门，旁边一辆装满退货的铁笼车，突然朝小康滑了过来。"));
            if c.living(&who) && c.get("copied") == who && c.num("glass") == 2 {
                let txt = if c.num("grip") == 1 {
                    "一条带铜搭扣的皮带从车底甩出来。正好能让人一把牵住。"
                } else {
                    "车门的铁网里，一只手伸到外面，腕子上五道指印。"
                };
                c.shot(
                    STORE,
                    "bait",
                    &who,
                    "",
                    &format!("{}{txt}", format!("{}离车最近。", c.name(&who))),
                );
            } else {
                c.shot(
                    STORE,
                    "rack",
                    KANG,
                    "",
                    "小康退到货架边。货梯栅栏还没开，车轮已经碾上了他的鞋带。",
                )
            }
            c.shot(
                STORE,
                "mirror_cart",
                HAN,
                "",
                match c.num("glass") {
                    0 => "防尘布从箱顶滑下来，露出一摞穿衣镜。镜子里只有滑动的天花板。",
                    1 => "鞋底那片碎玻璃扎入了脚掌。韩队长一个趔趄，铁笼车擦着他的腿过去了。",
                    _ => "车上摞着十几面打包退回的穿衣镜。第一面擦过门边的镜框，里面便多了一双脚。",
                },
            );
        }
        17 => {
            let id = find(c, "rescuer");
            let name = c.name(&id);
            let can = c.changed(STORE, "货架插销");
            c.close(STORE, "货架插销");
            if can {
                c.shot(
                    STORE,
                    "pin_out",
                    KANG,
                    "",
                    "货架上的插销啪嗒一声掉下来。铁架自己往外转开，空出一条过道。",
                )
            }
            let copied = c.get("copied") == id && c.num("glass") == 2;
            let grab = if !copied {
                "扳住车把，使劲拖住笼车"
            } else if c.num("grip") == 1 {
                "拽住甩出来的皮带去拖住车"
            } else {
                "拉住伸出铁网的手，往反方向使劲"
            };
            let a = c.ask(
                &id,
                if can {
                    "车还在下坡，货架转开了，旁边有条窄缝可以躲人。墙边有根撬棒。"
                } else {
                    "车还在下坡。小康的退路被堵在货架跟前。墙边有根卸货用的撬棒。"
                },
                &[grab, "把撬棒塞进最近的车轮", "推小康从笼车和铁架之间挤过去"],
                c.roll("下坡", 3),
            );
            if a == 2 {
                c.shot(
                    STORE,
                    "shove",
                    &id,
                    KANG,
                    &format!("{name}照着小康的后背推了一把。小康侧身一缩，车头蹭过他的肚皮。"),
                );
            }
            let k=c.local(STORE,KANG,if c.flag("lost_l"){"你是小康。你爸在连廊掉了下去。铁笼车还在滚，韩队长攥住了货梯门边的铁链。"}else{"你是小康。爸爸还在身后，你不敢往后躲，怕车撞上他。韩队长在货梯门边，手边有条链子。"},&[
                "先攀上货架","抓韩队长手里那条链子，让他拖你过去","扑向货梯，用脚踢开栅门"],c.roll("货梯钥匙",3));
            c.set(
                "caught",
                k == 1 && c.num("bargain") == 0 && !c.flag("delay"),
            );
            match k {
                0 => c.shot(
                    STORE,
                    "shelf",
                    KANG,
                    HAN,
                    "小康攀住货架，翻到另一边。韩队长递过来的链子落了个空。",
                ),
                1 => c.shot(
                    STORE,
                    "chain_pull",
                    HAN,
                    KANG,
                    if c.flag("caught") {
                        "小康一抓铁链，韩队长就把腕带套上了他的手。韩队长用力往货梯里一收。"
                    } else {
                        "小康揪住铁链，一脚蹬住门框，窜进货梯。"
                    },
                ),
                _ => c.shot(
                    STORE,
                    "kick",
                    KANG,
                    "",
                    "小康蹬开栅门。门后的银色铁皮上，有一对黑乎乎的脚印，从轿顶一路走到地上。",
                ),
            }
            if a == 0 && copied {
                let what = if c.num("grip") == 1 {
                    "握紧了铜搭扣。皮带套住了手腕"
                } else {
                    "握住伸出来的手。那只手也扣紧了手腕"
                };
                c.shot(
                    STORE,
                    "trap",
                    &id,
                    "",
                    &format!("{name}{what}。铁网后面，一张和{name}一模一样的脸咧嘴笑了。"),
                );
                if !can && k != 2 {
                    c.shot(STORE,"rack_crush",&id,"",&format!("笼车没有停。{name}让车带着跑了两步，脊背重重撞上了货架。下一声闷响很轻。"));
                    c.fatal(&id);
                } else {
                    c.shot(
                        STORE,
                        "cart_clear",
                        &id,
                        "",
                        &format!(
                            "{}车从{name}身边擦了过去，拖掉半截袖子。",
                            if k == 2 {
                                "弹开的门把笼车撞偏。"
                            } else {
                                "货架让开了一条缝。"
                            }
                        ),
                    );
                    c.hit(&id, 5)
                }
            } else if a == 1 {
                c.set("cart_broken", true);
                c.shot(
                    STORE,
                    "lever",
                    &id,
                    KANG,
                    &format!(
                        "{name}把撬棒插进轮辐。笼车当场横了过来，镜子从箱顶滑出去，碎在栅门前。"
                    ),
                );
                c.shot(
                    STORE,
                    "recover_bar",
                    &id,
                    "",
                    &format!("{name}等车轮卡死，拔出撬棒，带进轿厢。"),
                );
                c.set("lever_owner", &id);
            } else {
                if a == 0 {
                    c.shot(
                        STORE,
                        "shove",
                        &id,
                        "",
                        &format!("{name}扳着车头往墙上一送。车把贴着自己的肚皮蹭了过去。"),
                    );
                }
                if !can {
                    c.hit(&id, 3)
                }
            }
        }
        18 => {
            c.gather(LIFT);
            company(c, LIFT, true);
            c.shot(
                LIFT,
                "pair",
                HAN,
                JUN,
                "门一合，轿厢就往下沉。韩队长拿进来的那双白球鞋摆得齐齐整整，就在不锈钢墙前。",
            );
            c.shot(LIFT,"cross",HAN,JUN,match c.num("glass"){
                0=>if c.flag("cart_broken"){"门外的床单钩在栅栏上，让轿厢扯掉了。最早那面穿衣镜里有张脸，贴着铁皮鼓了出来。"}else{"门外的床单钩在栅栏上，让下降的轿厢扯掉了。穿衣镜里的脸贴上铁皮，慢慢鼓了出来。"},
                1=>"韩队长把碎片从鞋底拔出来，扔到脚边。碎片一路滑到镜面钢板底下。里面那只眼睛睁开了。",
                _=>if c.flag("cart_broken"){"又一面镜子从车上滑下来，碰到内壁。铁皮上多了两个湿脚印。"}else{"车上有面穿衣镜滑到门槛上，镜面碰上内壁。映在上面的两只脚往前跨了一步。"},
            });
            c.shot(
                LIFT,
                "twins",
                JUN,
                HAN,
                "铁皮里，韩队长的弟弟坐在地上系鞋带。每拉紧一次，外面那双空鞋的鞋舌也跟着动一下。",
            );
            let replace = c.num("bargain") == 0;
            let captive = if replace && c.flag("caught") {
                KANG.to_string()
            } else if c.num("bargain") == 1 {
                HAN.to_string()
            } else if replace {
                if c.flag("lost_l") {
                    KANG.into()
                } else {
                    LIU.into()
                }
            } else {
                find(c, "rescuer")
            };
            let n = c.name(&captive);
            c.set("hostage", &captive);
            if replace {
                let act = if c.flag("caught") {
                    "把腕带收紧"
                } else {
                    "一把揽住身边的人"
                };
                c.shot(
                    LIFT,
                    "sell",
                    HAN,
                    &captive,
                    &format!("韩队长{act}，把{n}的脸往铁皮上按。他的弟弟在里面笑着张开了嘴。"),
                );
            } else if captive == HAN {
                c.shot(
                    LIFT,
                    "trade",
                    HAN,
                    JUN,
                    "韩队长把额头抵在不锈钢板上，伸出一只手。里面的弟弟抱住了他的头，慢慢往里拔。",
                );
            } else {
                c.shot(
                    LIFT,
                    "handprint",
                    &captive,
                    JUN,
                    &format!("货梯猛地一颠。{n}下意识扶了把墙，手掌陷进了铁皮。鞋尖开始离地。"),
                );
            }
            c.shot(
                LIFT,
                "snare",
                &captive,
                "",
                &format!("一根白鞋带绕上了{n}的脚踝，另一头扎在钢板的接缝里。"),
            );
            let trick=c.stalk("你从镜面贴进货梯内壁，已经按住一个人。外面有双刚送到的白球鞋，鞋带一头连着钢板，另一头缠住那人的脚踝。货梯往下坠，来救人的一定会分心。要把人拽进来，必须有一样东西继续拉得住他。",&[
                "让墙里那张脸拼命挣扎，真正收紧白鞋带，诱他们浪费时间救上半身",
                "把白鞋带放松，吸住手掌，等外头的人把它往外拔",
                "只咬住那个人在铁皮上的倒影，等他们碰自己的同伴"],c.roll("内外",3));
            c.set("snare", trick);
            c.shot(
                LIFT,
                ["lace", "steel", "double"][trick],
                &captive,
                JUN,
                &match trick {
                    0 => format!(
                        "墙上那只手已经松了。白鞋带却还在往墙缝里走。{n}的脚后跟让它提了起来。"
                    ),
                    1 => format!("白鞋带松了。{n}用手一撑，那只手却陷进了铁皮，连手腕都看不见了。"),
                    _ => format!("{n}贴着墙没动。铁皮里的影子先跪下了。{n}的膝盖也跟着一弯。"),
                },
            );
            c.shot(
                LIFT,
                "weight",
                &captive,
                "",
                "楼层数从四跳到一。电梯还在往下掉，顶上的检修口已经震开了。",
            );
        }
        19 => elevator(c),
        20 => {
            c.gather(CAR);
            company(c, CAR, !c.flag("lost_h"));
            let key = if c.flag("lost_k") { LIU } else { KANG };

            if c.flag("lost_l") && c.flag("lost_k") {
                c.shot(
                    CAR,
                    "phone_floor",
                    "",
                    "",
                    "门开了，老刘的手机从轿厢门缝里滑出来。屏上两个字，老婆。铃声响了很久。",
                );
                c.end(false);
                return;
            }
            c.shot(
                CAR,
                "underground",
                key,
                "",
                "栅门朝两边弹开。外面是车库。一辆白色厢车横在积水里，车钥匙还挂在点火孔上。",
            );
            let line = if c.flag("lost_k") {
                "老刘把儿子掉的那只鞋抱在怀里。每走几步就回头看一眼。"
            } else if c.flag("lost_l") {
                "小康的手机又响了。这回来电的是妈妈。她问早饭要不要多买一个鸡蛋。"
            } else {
                "小康扶着父亲走到厢车前。老刘用袖口给儿子擦了擦脸，越擦越脏。"
            };
            c.shot(CAR, "seat", key, "", line);
            if !c.flag("lost_l") && !c.flag("lost_k") {
                c.shot(
                    CAR,
                    "phone_floor",
                    KANG,
                    LIU,
                    "父亲口袋里响起铃声。小康替他接了，才叫了一声妈，车灯亮了。",
                );
            }
            c.shot(
                CAR,
                "reflection",
                key,
                "",
                "发动机一响，水里也亮起一对车灯。两辆车，一辆朝东门，一辆正冲着人开过来。",
            );
        }
        _ => {}
    }
}

fn elevator(c: &mut Chase<'_>) {
    let captive = c.get("hostage");
    let ids = c.alive();
    let mut who = ids[0].clone();
    if who == captive {
        who = second(c, &captive)
    }
    let alone = ids.len() == 1;
    let name = c.name(&captive);
    let n = c.name(&who);
    let shock = c.changed(LIFT, "底层缓冲器");
    c.close(LIFT, "底层缓冲器");
    let self_rescue = who == captive;
    let lace_binds = c.num("snare") == 0;
    let a = c.ask(
        &who,
        &format!(
            "{name}贴在不锈钢内壁上，货梯在坠落。脚边有把维修扳手，栅门旁有块吸油用的厚毡。{}",
            if self_rescue {
                "你就是被困住的人。"
            } else {
                ""
            }
        ),
        &[
            if self_rescue && lace_binds {
                "俯身扯开缠在脚踝上的白鞋带"
            } else if self_rescue {
                "扳住墙边的扶手，用力往外挣"
            } else {
                "抱紧被困者，用力往后拖"
            },
            "用扳手砸凹映出人脸的铁皮",
            "把厚毡盖住铁皮，使劲往下抹",
        ],
        c.roll("镜内", 3),
    );
    let act = if self_rescue && a == 0 {
        if lace_binds {
            format!("{n}弯下腰，抠住脚踝上的绳结，使劲一扯。")
        } else {
            format!("{n}扳住扶手，猛地往外一挣。")
        }
    } else {
        match a {
            0 => format!("{n}紧紧抱住{name}，两条腿蹬在墙上。铁皮里面也伸出来两条胳膊。"),
            1 => format!("{n}抡圆扳手，砸得整面铁皮往里凹了一块。里面那张嘴一下子长到了耳朵边。"),
            _ => format!("{n}把厚毡压上去。被盖住的那半张脸发出一声短促的尖叫。"),
        }
    };
    c.shot(LIFT, ["yank", "dent", "felt"][a], &who, &captive, &act);
    let driver = if ids.contains(&captive) && !self_rescue {
        captive.clone()
    } else {
        second(c, &who)
    };
    let b = if alone {
        3
    } else {
        c.ask(
            &driver,
            if driver == captive {
                "你被吸在内壁上，脚还能动。旁边有个突出的紧急制动踏板。"
            } else {
                "货梯快到底了，你还有一只手能空出来。控制箱正敞着，里面有红色手刹。"
            },
            &[
                if driver == captive {
                    "踹下红踏板"
                } else {
                    "拉紧红色手刹"
                },
                "蹬开那双白鞋，阻止鞋带继续收紧",
                "缩起腿护住头颈，准备迎接撞击",
            ],
            c.roll("刹车", 3),
        )
    };
    if !alone {
        let line = match b {
            0 => {
                if driver == captive {
                    "一脚跺下踏板，刹车片发出一阵刺耳的长鸣。"
                } else {
                    "拉下手刹。钢索嘣地绷直了。"
                }
            }
            1 => "踢翻了那双球鞋。两只空鞋在地上扭了两下，鞋带松了。",
            _ => "屈起腿，双手护住了后脑勺。",
        };
        c.shot(
            LIFT,
            ["brake_lift", "kick_shoe", "brace"][b],
            &driver,
            "",
            &format!("{}{line}", c.name(&driver)),
        );
    }
    let held = c.flag("caught") && captive == KANG;
    let lever = c.living(&c.get("lever_owner")) && c.get("lever_owner") != captive;
    let lock = c.num("snare");
    let cut = match lock {
        0 => b == 1 || alone && a == 0,
        1 => a == 1 || a == 0 && b == 1,
        _ => a == 2 || a == 1 && c.num("glass") != 2,
    };
    let free = (cut || shock) && (!held || b == 1 || lever && a == 1 || shock);
    if shock && (!cut || held) {
        c.shot(
            LIFT,
            "jolt",
            &captive,
            "",
            "缓冲器突然顶住了轿厢。铁皮整块弹起，连着里头那张脸，和人分开了一瞬。",
        );
    }
    if lever && held && a == 1 && b != 1 {
        let id = c.get("lever_owner");
        c.shot(
            LIFT,
            "bar_pry",
            &id,
            KANG,
            &format!(
                "{}把刚从车轮里拔出来的撬棒穿进绳圈，一拧，撑断了腕带。",
                c.name(&id)
            ),
        );
    }
    if free {
        let loose = if alone && !self_rescue && lace_binds && a == 0 {
            format!("{n}蹬住墙，猛地往后一仰。勒在{name}脚踝上的白鞋带绷断了。一小截缩回了墙缝。")
        } else {
            "白鞋带一寸寸缩回墙缝。".to_owned()
        };
        c.shot(
            LIFT,
            "retreat",
            &captive,
            &who,
            &format!("{loose}{name}跌在地上。墙里的人还张着嘴，嘴里空空的。"),
        );
    } else {
        if !cut {
            c.shot(
                LIFT,
                ["lace", "steel", "double"][lock as usize],
                &captive,
                JUN,
                [
                    "那只空鞋钻进缝里。紧跟着，绷直的鞋带带走了一只脚。",
                    "手腕拔到一半，墙里的那只手往回一拧。",
                    "铁皮里的影子翻了个身。外面的人脸朝下，猛地贴了上去。",
                ][lock as usize],
            );
        } else if held {
            c.shot(
                LIFT,
                "snare",
                KANG,
                HAN,
                "小康刚拔出脚，套在手上的腕带却越收越紧。",
            );
        }
        c.shot(
            LIFT,
            "consume",
            &captive,
            JUN,
            &format!("{name}的下巴磕上了铁皮。接着是肩，是两条腿。墙面抖了一下，就又平了。"),
        );
        c.set("taken", &captive);
        match captive.as_str() {
            LIU => c.set("lost_l", true),
            KANG => {
                c.set("lost_k", true);
                if !c.flag("lost_l") {
                    c.shot(
                        LIFT,
                        "one_shoe",
                        LIU,
                        "",
                        "老刘从铁皮底下抠出一只鞋。鞋里还留着一点热气。",
                    );
                }
            }
            HAN => c.set("lost_h", true),
            _ => c.fatal(&captive),
        }
        company(c, LIFT, !c.flag("lost_h"));
    }
    if !c.flag("lost_h") {
        c.seal(
            HAN,
            &format!(
                "你看见{name}在货梯里{}。",
                if free {
                    "被救了回来"
                } else {
                    "消失在轿厢内壁"
                }
            ),
        );
    }
    if c.num("bargain") == 0 && !free {
        c.shot(
            LIFT,
            "brother",
            HAN,
            JUN,
            "韩队长扑上去抱弟弟。两只胳膊拢在一起，抱到的只有他自己。那双白鞋还空着。",
        );
    }
    if !shock && b != 0 {
        c.shot(
            LIFT,
            "crash",
            "",
            "",
            "轿底撞进地坑，铁栏扭成了弓。顶上的检修盖砸在地上。",
        );
        for id in ids {
            let damage = if id == driver && b == 2 {
                1
            } else if c.num("glass") == 1 {
                5
            } else {
                6
            };
            c.hit(&id, damage)
        }
    } else {
        c.shot(
            LIFT,
            "stop_lift",
            "",
            "",
            if shock {
                "坑底的缓冲器弹了起来。人跟着轿厢往上一跳，摔作一团。"
            } else {
                "地面离脚还有半尺，刹车终于咬住了。"
            },
        );
    }
}

fn dawn(c: &mut Chase<'_>) {
    match c.round() {
        21 => {
            let driver = lead(c, "驾驶");
            let n = c.name(&driver);
            let dry = c.changed(CAR, "排污泵");
            c.close(CAR, "排污泵");
            if dry {
                c.shot(
                    CAR,
                    "drain",
                    kin(c),
                    "",
                    "排污泵响了。车底的水打着旋儿往下走，那对迎面开来的车灯一下散了。",
                )
            }
            c.set("driver", &driver);
            let q=c.ask(&driver,"你已经拉开驾驶室的门。去东门要穿过自动洗车房。驾驶座旁边有一块干胶垫。两侧的门都能打开。",&[
                "让人从左门爬上车，先用胶垫把积水隔开","把胶垫卷起来带走，踩油门冲进洗车房","关掉大灯，带上胶垫沿检修道步行出去"],c.roll("车灯",3));
            c.set("ride", q);
            c.set("rubber", q != 0 || c.flag("alert") || q == 0 && dry);
            match q{
                0=>c.shot(CAR,"door_mat",&driver,kin(c),&format!("{n}把脚垫翻过来架在车门下。伸向踏板的那只手在垫子边上摸索了一阵，慢慢缩了回去。")),
                1=>c.shot(CAR,"drive",&driver,"",&format!("{n}把胶垫往座后一塞，挂挡踩油门。车头一抬，水花扑上挡风玻璃。")),
                _=>c.shot(CAR,"dark_run",&driver,"",&format!("{n}拧灭车灯，把人往墙角带。黑暗中，一只车轮从身旁贴着衣角碾了过去。")),
            }
            if q == 1 && !dry {
                let id = second(c, &driver);
                c.shot(
                    CAR,
                    "glass_hit",
                    &id,
                    "",
                    &format!(
                        "水里那辆车迎头撞进玻璃。{}的额头猛地一仰，鼻血流了一嘴。",
                        c.name(&id)
                    ),
                );
                c.hit(&id, 4);
            }
        }
        22 => {
            c.gather(WASH);
            company(c, WASH, !c.flag("lost_h"));
            let driving = c.num("ride") != 2;
            c.shot(
                WASH,
                "brush",
                kin(c),
                "",
                if driving {
                    "车头撞开塑料帘，两只滚刷立刻转起来。刷毛扯掉了倒车镜。前路被一根拦车杆封死。"
                } else {
                    "检修道尽头横着一根拦车杆。刚摸到栏杆，两只滚刷忽然转了起来。"
                },
            );
            if !c.flag("lost_h") {
                c.shot(
                    WASH,
                    "shoe_voice",
                    HAN,
                    JUN,
                    "韩队长的对讲机响了。里面传来他弟弟的声音。",
                );
                c.say(
                    WASH,
                    "对讲机",
                    "哥，我早上走的时候你说什么来着？说晚上来接我。",
                );
                if c.num("bargain") == 2 {
                    c.shot(
                        WASH,
                        "waver",
                        HAN,
                        "",
                        "韩队长已经走过了第一根柱子。听见这句话，他退了两步，把耳朵贴紧对讲机。",
                    );
                }
            }
            c.shot(WASH,"wash_belt",kin(c),"","出风口下面有个手摇轮。开闸的铁链绷在滚刷和墙之间，一会儿露出来，一会儿让刷毛卷走。");
        }
        23 => {
            let id = second(c, &find(c, "driver"));
            let n = c.name(&id);
            let blow = c.changed(WASH, "烘干机");
            c.close(WASH, "烘干机");
            if blow {
                c.shot(
                    WASH,
                    "wind",
                    &id,
                    "",
                    "机器轰地一声吹出热风，吹开地上的水。那根铁链露出了半截。",
                )
            }
            let k = c.ask(
                &id,
                "你站在烘干机下边。扳住手摇轮可以升杆，但要转好几圈。柱子上有个红色急停钮。",
                &[
                    "抓住铁链使劲往下坠",
                    "顶着滚刷去拍急停钮",
                    "一圈一圈转动手摇轮，尽量离刷毛远些",
                ],
                c.roll("机洗", 3),
            );
            let help = if c.flag("lost_h") {
                2
            } else {
                c.local(WASH,HAN,"你是韩勇。对讲机里喊你哥的人，连你去年答应过什么都知道。你记得自己亲眼见过哪些事。卷帘门在坡顶，开合的遥控器还在你口袋里。",&[
                    "替眼前的人撑住滚刷，把门控器给他们","按停门控器，留条缝等弟弟跟上","先钻过栏杆，去坡顶抢开卷帘"],if c.num("bargain")==0{1}else{0})
            };
            c.set("han_last", help);
            let safe = blow || help == 0;
            c.shot(
                WASH,
                ["chain_drop", "stop_brush", "crank"][k],
                &id,
                "",
                &format!(
                    "{n}{}",
                    [
                        "双手握住铁链，脚一收，把整个身子的分量都压了上去。",
                        "扑到柱子跟前，一掌拍熄了红灯。滚刷还在靠惯性往前转。",
                        "两只手交替往下压。摇轮转一圈，栏杆就升起半尺。"
                    ][k]
                ),
            );
            if help == 0 {
                c.shot(
                    WASH,
                    "rod",
                    HAN,
                    &id,
                    "韩队长把铁杆横进两只滚筒之间，拿肩膀死死顶着。他的手一松，门控器滚到了脚边。",
                )
            } else if help == 1 {
                c.shot(
                    WASH,
                    "remote",
                    HAN,
                    "",
                    "韩队长按了一下遥控器。坡顶那扇大门刚升起一道缝就停了。",
                )
            } else if !c.flag("lost_h") {
                c.shot(
                    WASH,
                    "bolt",
                    HAN,
                    "",
                    "韩队长从栏杆底下钻了过去。遥控器按得直响，坡顶那扇门却只开了半截。",
                )
            }
            if !safe && k == 0 {
                c.shot(WASH,"wind_in",&id,"",&format!("铁链在{n}腕子上绕了两道，飞快地往里收。两只滚刷之间猛地空出一条人形的缝，又合上了。"));
                c.fatal(&id);
            } else if !safe && k == 1 {
                c.shot(
                    WASH,
                    "scrape",
                    &id,
                    "",
                    &format!("滚刷擦过{n}的脸，留下一片血淋淋的细线。"),
                );
                c.hit(&id, 3)
            }
            if !blow && k == 2 {
                c.set("soaked", &id);
                c.shot(
                    WASH,
                    "wet",
                    &id,
                    "",
                    &format!(
                        "{}松开手摇轮，衣服已经吸饱了水，沉甸甸地往下坠。",
                        c.name(&id)
                    ),
                );
            }
            if k == 1 || k == 0 && !safe {
                let name = if !c.flag("lost_k") { KANG } else { LIU };
                let slow = if name == LIU {
                    "老刘跪到轮边，用肩膀顶着摇把，一寸一寸往前挪，直到栏杆离开地面。"
                } else if c.flag("hand") {
                    "小康用左手扳住摇把，整个人吊在上头。铁链抖了两下，动了。"
                } else {
                    "小康趁着滚刷慢下来，冲到轮边，把剩下的两圈摇完。"
                };
                c.shot(WASH, "finish_crank", name, "", slow);
            }
            c.shot(
                WASH,
                "gate_up",
                "",
                "",
                if c.num("ride") == 2 {
                    "栏杆升了起来。尽头是东门外的天光。"
                } else {
                    "栏杆升了起来。众人拉开厢车门，跌跌撞撞挤回车上。"
                },
            );
        }
        24 => {
            c.gather(RAMP);
            let han = !c.flag("lost_h");
            company(c, RAMP, han);
            let id = find(c, "driver");
            let passenger = kin(c);
            if han && c.num("han_last") == 2 {
                c.shot(RAMP,"pounding",HAN,"","韩队长还在坡上。他拿遥控器砸着门边的控制箱。卷帘在他的膝盖上方一抖一抖，就是不往上走。");
            }
            let both = !c.flag("lost_l") && !c.flag("lost_k");
            // 只有同一个人和他当时的姿势确实在场，才允许重放。单亲路线则借被拖走者的旧影。
            let lure = if both {
                KANG
            } else if c.flag("lost_l") {
                LIU
            } else {
                KANG
            };
            c.set("lure", lure);
            c.set("passenger", passenger);
            let real_side = c.roll("坡道影子位置", 2);
            c.set("side", real_side);
            let side = if real_side == 0 { "左边" } else { "右边" };
            let other = if real_side == 0 { "右边" } else { "左边" };
            let ground = if c.flag("rubber") {
                "黑胶垫"
            } else {
                "水泥减速带"
            };
            c.shot(
                RAMP,
                "slope",
                &id,
                passenger,
                if c.num("ride") == 2 {
                    "卷帘门下只剩一道缝。门前一条水泥减速带，把坡上的水挡在了里面。"
                } else {
                    "厢车撞上坡顶的减速带，打横停住。外面是东门，卷帘只抬起半截。"
                },
            );
            if c.num("ride") != 2 {
                c.shot(
                    RAMP,
                    "unbelt",
                    &id,
                    passenger,
                    "两扇车门被人从里面踹开。后面的人解开安全带，手脚并用地爬下车来。",
                );
            }
            if c.flag("rubber") {
                c.set("mat_laid", true);
                c.shot(
                    RAMP,
                    "lay",
                    &id,
                    "",
                    &format!(
                        "{}把带出来的黑胶垫抖开，一半铺进门里，一半铺到外头。",
                        c.name(&id)
                    ),
                );
            }
            c.shot(
                RAMP,
                "slip",
                passenger,
                "",
                &format!(
                    "{passenger}脚下一滑，仰面摔倒。顺着坡道往下溜了半丈，才抠住排水沟的铁篦子。"
                ),
            );
            // 它能看清水面的倒影，却不知道门外的安排。它可以故意留下破绽，等人改用绳子。
            let rope = c.num("ride") != 2;
            if both {
                let ambush = if rope {
                    c.stalk("你在东门里头的水里。你曾见过儿子隔着玻璃向父亲伸手。父亲现在正趴在排水沟旁，儿子在干地上够他。厢车的牵引钩垂进了水里。只要有人把你带过那条干地，你也能出楼。",&[
                    "变成他儿子，让父亲握住你的手，把他拖到沟里去",
                    "故意把胳膊伸得太长。吓得他们不敢碰你，藏进浸在水里的绳结，让他们拉绳子带你出门"],c.roll("坡底的绳",2))
                } else {
                    0
                };
                c.set("hook_trap", ambush == 1);
                c.set("side_shown", true);
                c.shot(RAMP,"twice",KANG,LIU,&format!("有两个人同时弯下腰，朝老刘伸手。长着一模一样的脸，穿着一模一样的保安服。{side}一个，{other}一个。"));
                c.say(RAMP, "坡底的声音", "爸，你过来一点儿，我抓不着你。");
                c.shot(RAMP,if real_side==0{"left_dry"}else{"right_dry"},KANG,LIU,
                    &format!("{side}的小康跪上了{ground}。{other}那个胳膊越伸越长，两只鞋尖始终抵在水边。"));
                if ambush == 1 {
                    c.shot(
                        RAMP,
                        "hook_wet",
                        &id,
                        "",
                        "没人碰车尾的绳子。牵引钩却在水里翻了个面，绳结底下露出一截发白的指甲。",
                    );
                }
                if c.flag("hand") {
                    c.shot(
                        RAMP,
                        "bandage",
                        KANG,
                        LIU,
                        &format!("{side}的人抬起手。裹小指的那截布已经浸透了血。"),
                    );
                }
            } else {
                c.shot(
                    RAMP,
                    "lost_voice",
                    lure,
                    passenger,
                    &format!("有人从水里伸出一只手。{passenger}一听那声音，眼圈就红了。"),
                );
                c.say(
                    RAMP,
                    "水里的声音",
                    if lure == LIU {
                        "儿子，爸在这儿。拉我一把。"
                    } else if c.flag("hand") {
                        "爸，我手疼，你过来一点。"
                    } else {
                        "爸，我腿疼，你过来一点。"
                    },
                );
                c.shot(
                    RAMP,
                    "dry_line",
                    passenger,
                    lure,
                    &format!("手伸过了{ground}，鞋尖却停在水印边上。"),
                );
            }
        }
        25 => last_hand(c),
        26 => door(c),
        27 => outside(c),
        _ => {}
    }
}

fn last_hand(c: &mut Chase<'_>) {
    let id = lead(c, "伸手");
    let other = second(c, &id);
    let both = !c.flag("lost_l") && !c.flag("lost_k");
    let person = kin(c);
    let n = c.name(&id);
    let k = if both {
        c.ask(
            &id,
            if c.num("ride") == 2 {
                "老刘快抓不住铁篦子了，两个小康都在伸手。你只有一条自己的短腰带。"
            } else {
                "老刘快抓不住铁篦子了。两个小康都在伸手。身后的厢车上有牵引绳。"
            },
            &[
                "把老刘推向左边的小康",
                "把老刘推向右边的小康",
                if c.num("ride") == 2 {
                    "自己下坡，放腰带到他手边"
                } else {
                    "用车上的牵引绳把老刘往上拽"
                },
            ],
            c.roll("二选一", 3),
        )
    } else {
        c.ask(
            &id,
            "坡道上的人随时会滑下去。伸出来的那只手离他只有一指远。",
            &[
                "托着胳膊让他们拉住彼此",
                "打开排水篦子，先把倒影放掉",
                "从背后把人往上拖，谁的手也不接",
            ],
            c.roll("留住", 3),
        )
    };
    let wrong = if both {
        k < 2 && k != c.num("side") as usize
    } else {
        k == 0
    };
    let short = both && k == 2 && c.num("ride") == 2;
    let line = if both {
        [
            "把老刘往左边一推。",
            "把老刘往右边一推。",
            if c.num("ride") == 2 {
                "解下腰带，弯腰往老刘手边递。"
            } else {
                "扯过牵引绳，兜住老刘的腰。"
            },
        ][k]
    } else {
        [
            "用肩顶住他的胳膊，帮他够到了那只手。",
            "抠起排水沟的铁网。水卷着那双脚往下沉。",
            "揪着他的后领，硬把人往上拖。",
        ][k]
    };
    c.shot(
        RAMP,
        if both {
            ["tow_left", "tow_right", "tow_rope"][k]
        } else {
            ["join", "open_drain", "tow_back"][k]
        },
        &id,
        person,
        &format!("{n}{line}"),
    );
    let stow = both && k == 2 && c.flag("hook_trap");
    if stow {
        c.shot(
            RAMP,
            "rope_hand",
            &id,
            LIU,
            "老刘被拖上来了。水里那个小康也塌下去了。牵引绳还在自己往上爬，绳结底下伸出两根指头。",
        );
    } else if wrong {
        c.shot(
            RAMP,
            "long_arm",
            person,
            "",
            &format!("两只手刚碰上，{person}就猛地往下一沉。扣住他的那条胳膊一直连到坡底。"),
        );
    } else if both && k != 2 {
        c.shot(
            RAMP,
            "kneel",
            KANG,
            LIU,
            "小康抱紧了他爸。水边那个还在伸手，身子一点一点瘪了下去，像件没人穿的衣裳。",
        );
    } else {
        c.shot(
            RAMP,
            "dried",
            person,
            "",
            "那只手在干地前面停下了。指甲往水泥地里直抠，抠出了五道白印。",
        );
    }
    if short {
        c.shot(
            RAMP,
            "short_belt",
            &id,
            LIU,
            &format!("腰带差了半尺。{n}再往下迈一步，鞋里立刻灌满了水。"),
        );
        c.set("soaked", &id);
    }
    let last = if other == id {
        3
    } else {
        let danger = if stow {
            "老刘已在干地上。绳结底下的手指就快抓到同伴了。".to_string()
        } else {
            format!("{person}还没离开坡道。")
        };
        c.ask(
            &other,
            &format!("门在往下落。{danger}门边有根撬棍，还有一把割绳刀。"),
            &[
                "把撬棍插进导轨，顶住卷帘",
                "抓住同伴后腰，连人一起往干地方拖",
                if stow {
                    "贴着绳结上方把牵引绳割断"
                } else if wrong {
                    "用刀朝趴在水线上的长胳膊挥下去"
                } else {
                    "割断栏杆上的旧绑带，丢给同伴借力"
                },
            ],
            c.roll("守门", 3),
        )
    };
    if last < 3 {
        c.shot(
            RAMP,
            [
                "prop",
                "haul_up",
                if wrong || stow { "sever" } else { "strap" },
            ][last],
            &other,
            &id,
            &format!(
                "{}{}",
                c.name(&other),
                [
                    "把撬棍斜插进轨道。铁门一寸一寸压弯了它。",
                    "拽紧同伴的后腰，鞋跟死死抵住坡上的减速带。",
                    if stow {
                        "一刀割断了绳子。绳结在干地上弹了几下，一点一点退回水里。"
                    } else if wrong {
                        "朝水面划了一刀，那排手指刚碰到刀锋就缩进了水里。"
                    } else {
                        "割下旧绑带，把带子抛给了同伴。"
                    }
                ][last]
            ),
        );
    }
    if short {
        let how = match last {
            2 => format!("{n}把绑带扣在腰带上。老刘抓住带头，让两个人拖上了减速带。"),
            1 => format!("{n}借着身后那股力，连老刘一块儿翻回了干地。"),
            _ => format!("{n}滑下去，膝盖磕上铁篦子。老刘这才攥住腰带，两个人一前一后爬了上来。"),
        };
        c.shot(RAMP, "safe_pull", &id, LIU, &how);
        if last != 2 {
            c.hit(&id, if last == 1 { 1 } else { 4 })
        }
    }
    let trapped = wrong && last != 2;
    let intrusion = trapped && last == 1 || stow && last != 2;
    if intrusion && stow {
        c.shot(RAMP,"extra",&id,person,"麻绳在干地上盘起来。一个光脚的男人从绳圈里站了起来，往门口跑。地上只看得见一串湿脚印。");
    }
    if trapped {
        if intrusion {
            c.shot(
                RAMP,
                "extra",
                &other,
                person,
                "一股力道从下面托了上来。人都过了干线，石灰地上却多出一对赤脚印。",
            );
        } else {
            c.shot(
                RAMP,
                "drain_loss",
                person,
                "",
                &format!("铁篦子下传来一声闷响。{person}的手指在篦子底下摸了两下，缩回去了。"),
            );
            c.set(if person == KANG { "lost_k" } else { "lost_l" }, true);
            company(c, RAMP, !c.flag("lost_h"));
        }
    }
    if !wrong && !short && k != 2 && last == 2 {
        c.shot(
            RAMP,
            "safe_pull",
            &id,
            person,
            &format!("{n}在手上缠了两圈绑带，揽着{person}退回干地。"),
        );
    }
    c.set("extra", intrusion);
    c.set("door_prop", last == 0);
    c.set("tail", &id);
    if wrong && last == 2 {
        c.hit(&other, 3)
    }
}

fn door(c: &mut Chase<'_>) {
    let safe = c.changed(RAMP, "防坠棘爪");
    c.close(RAMP, "防坠棘爪");
    let tail = find(c, "tail");
    let n = c.name(&tail);
    let brace = c.flag("door_prop") || c.num("han_last") == 0 || safe;
    let extra = c.flag("extra");
    let both_lost = c.flag("lost_k") && c.flag("lost_l");
    if both_lost {
        c.shot(
            RAMP,
            "shutter",
            "",
            "",
            "卷帘落到底。坡道上再也听不见父子俩的声音了。",
        );
        c.end(false);
        return;
    }
    if !extra && c.num("han_last") == 1 && !c.flag("lost_h") {
        c.shot(
            RAMP,
            "sleeves",
            HAN,
            JUN,
            "韩队长最后回头看了一眼。他弟弟趴在水里，两只手都伸着，像小时候等他抱。",
        );
        c.shot(
            RAMP,
            "sink_han",
            HAN,
            JUN,
            "他把手递了过去。这回，那双手没有松。",
        );
        c.set("lost_h", true);
        company(c, RAMP, false);
    }
    // 留下断后的人听不到队友在门外说什么，也不能把早先离去的人当作人梯。
    let escaped = c
        .alive()
        .into_iter()
        .filter(|p| p != &tail)
        .collect::<Vec<_>>();
    c.shot(
        RAMP,
        "through",
        &tail,
        kin(c),
        &format!(
            "{}先钻到了门外。{n}落在最后，手还撑着卷帘下沿。",
            if !c.flag("lost_l") && !c.flag("lost_k") {
                "父子俩"
            } else {
                kin(c)
            }
        ),
    );
    c.present(RAMP, &[]);
    company(c, OUT, !c.flag("lost_h"));
    for id in escaped {
        c.move_to(&id, OUT)
    }
    if brace && !extra {
        c.shot(
            RAMP,
            "latch",
            &tail,
            "",
            if safe {
                "防坠棘爪卡进齿槽，门底震了两下，停住了。"
            } else if c.flag("door_prop") {
                "撬棍弯得像把弓，总算给最后一个人留了一条缝。"
            } else {
                "门控器的绿灯亮起来。门慢慢升起，离地三尺，够人钻出去了。"
            },
        );
        c.shot(
            RAMP,
            "roll",
            &tail,
            "",
            &format!("{n}紧贴地面滚了出去。身后的铁门砰的一声落了下来。"),
        );
        c.move_to(&tail, OUT);
        return;
    }
    let action = if extra {
        c.ask(&tail,if brace{"干地上多了一串湿脚印。铁门撑住了，脚印在往门外跑。墙角有一瓶干粉灭火器。"}else{"干地上多了一串湿脚印。铁门还在下落。脚印就在你和前面的人中间。墙角有一瓶干粉灭火器。"},&[
            "按住门边反弹开关，趁门开时挤出去","朝脚印喷灭火器，边踢边撤","从里面放下卷帘，把自己和那双脚印一起留下"],c.roll("脚印",3))
    } else {
        c.ask(
            &tail,
            if c.get("soaked") == tail {
                "你的衣服湿透了，门下只有一尺高。橡胶条已经压住了衣角。"
            } else {
                "前面的人刚钻出去。你还有一口气的时间。"
            },
            &[
                "俯身向前滑，抢在门落下前出去",
                "脱掉外衣，贴着最靠墙的地方滚出去",
                "转身用肩膀去扛铁门",
            ],
            c.roll("门底", 3),
        )
    };
    if extra {
        if action == 2 {
            c.shot(
                RAMP,
                "stay",
                &tail,
                "",
                &format!("{n}拍下了关门键。缝隙越来越窄，最后露在外头的只有一截光。"),
            );
            c.set("extra", false);
            c.set("left_in", &tail);
            c.fatal(&tail)
        } else if action == 1 {
            c.shot(
                RAMP,
                "foam",
                &tail,
                JUN,
                &format!("白粉里显出一个光脚的人形。{n}一脚把它踢回去，肩膀擦着门下沿翻了出来。"),
            );
            c.set("extra", false);
            c.move_to(&tail, OUT);
            c.hit(&tail, if brace { 2 } else { 6 });
        } else {
            c.shot(
                RAMP,
                "rush",
                &tail,
                "",
                &format!("{n}按住开关。门往上一弹。一串湿脚印紧贴着裤腿，窜到了门外。"),
            );
            c.move_to(&tail, OUT)
        }
    } else if action == 2 || action == 0 && c.get("soaked") == tail {
        c.shot(
            RAMP,
            "crush",
            &tail,
            "",
            &format!("铁门压住了{n}的肩。外头的人伸手来捞，手背上只落了几滴温热的东西。"),
        );
        c.fatal(&tail);
    } else {
        c.shot(
            RAMP,
            "roll",
            &tail,
            "",
            &format!(
                "{n}{}。铁门咬住了空空的袖管。",
                if action == 1 {
                    "甩掉外衣，从墙脚滚出来"
                } else {
                    "一头滑出门缝，外套被从背上撕了下来"
                }
            ),
        );
        c.move_to(&tail, OUT);
        c.hit(&tail, 2)
    }
}

fn outside(c: &mut Chase<'_>) {
    c.gather(OUT);
    company(c, OUT, !c.flag("lost_h"));
    let alive = kin(c);
    if c.flag("extra") {
        c.shot(
            OUT,
            "outside_ghost",
            alive,
            JUN,
            "天亮了。东门外的卖早点的大姐招呼大家进店，掀起门帘，愣了愣。",
        );
        c.say(OUT, "摊主", "那位光脚的师傅，你也进来啊。");
        c.end(false);
        return;
    }
    if !c.get("left_in").is_empty() && !c.living(&c.get("left_in")) {
        c.shot(
            OUT,
            "hem",
            alive,
            "",
            "卷帘门底压着半截空袖管。外面的人趴下去，贴着地面叫了半天。里面没有声音。",
        );
    }
    if c.living(&c.get("left_in")) {
        c.shot(
            OUT,
            "breath",
            &c.get("left_in"),
            "",
            "东门旁一扇仅容一人爬过的气窗开了。有人从里面翻出来，半天才站稳。",
        );
    }
    if c.flag("lost_l") {
        c.shot(
            OUT,
            "bench",
            KANG,
            "",
            "小康坐在早点摊的小凳上。手机响了很久，他没敢接。等到母亲第三次打过来，才按下接听。",
        );
        c.say(OUT, KANG, "妈，别等了。就我一个人回来。");
    } else if c.flag("lost_k") {
        c.shot(
            OUT,
            "return",
            LIU,
            "",
            if c.get("taken") == KANG {
                "老刘问摊主借了个塑料袋，把儿子那只鞋装进去。系了一次没系上，手抖得厉害。"
            } else {
                "老刘要了两碗豆浆。店主问另一碗是打包吗，他低头按住了眼睛。"
            },
        );
    } else {
        c.shot(
            OUT,
            "breakfast",
            LIU,
            KANG,
            "老刘把第一笼包子买下来了。小康一只手接袋子，另一只手还揪着他爸那件破衣裳。",
        );
        c.say(OUT, LIU, "松手吧，儿子。爸不走。");
        c.shot(
            OUT,
            "hands",
            KANG,
            LIU,
            "小康笑了一下，拿牙咬着塑料袋打了个结。那只手一直没松。",
        );
    }
    c.end(true);
}
