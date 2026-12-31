//! 追猎剧场。每次只处理一个物理现场。隐藏的布置保存在本局快照，
//! 角色的亲历在每个镜头发生时按位置写入，永不从全局事件补齐。
use crate::{
    ai_source::{danger_choices, RoleQuestion},
    command::DecisionSource,
    events::EventBuilder,
    state::EngineState,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
mod mall;
mod oath;
#[cfg(test)]
mod tests;

const MALL: &str = "偷天换日";

pub(crate) fn active(s: &EngineState) -> bool {
    (s.world.world_data_version == "2.2.0" && s.world.world_id == MALL) || oath::active(s)
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Track {
    stage: BTreeMap<String, Vec<String>>,
    props: BTreeMap<String, Value>,
    memories: BTreeMap<String, Vec<String>>,
    anchors: BTreeMap<String, Vec<String>>,
    fallen: Vec<String>,
    take: u32,
    // 闭锁的器具不能在结果生效后再次付费改写。
    closed: BTreeSet<String>,
}
struct Chase<'a> {
    s: &'a mut EngineState,
    e: &'a mut EventBuilder,
    source: &'a mut dyn DecisionSource,
    track: Track,
    asked: BTreeSet<String>,
    error: Option<String>,
}

pub(crate) fn rewrite_open(s: &EngineState, room: &str, key: &str) -> bool {
    if !active(s) {
        return true;
    }
    let k = format!("{room}:{key}");
    s.active_characters()
        .any(|p| p.alive && s.scene(&p.id).scene_id == room)
        && !s.scenario_state["hunt"]["closed"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == &k))
        && s.world_ended.is_none()
        && !s.objectives_impossible
        && !s.objectives_completed.iter().any(|o| o == "O02")
}

pub(crate) fn step(
    s: &mut EngineState,
    e: &mut EventBuilder,
    source: &mut dyn DecisionSource,
) -> Result<(), String> {
    let track = if s.round == 1 && s.scenario_state["hunt"].is_null() {
        Track::default()
    } else {
        serde_json::from_value(s.scenario_state["hunt"].clone())
            .map_err(|x| format!("无法恢复追猎现场 {x}"))?
    };
    let mut c = Chase {
        s,
        e,
        source,
        track,
        asked: BTreeSet::new(),
        error: None,
    };
    if c.round() > c.s.world.max_rounds {
        return Err("本局未按时收场".into());
    }
    match c.s.world.world_id.as_str() {
        MALL => mall::step(&mut c)?,
        oath::WORLD => oath::step(&mut c)?,
        _ => return Err("未知剧场".into()),
    }
    if let Some(x) = c.error {
        return Err(x);
    }
    c.s.scenario_state["hunt"] = json!(c.track);
    Ok(())
}

// 濒死窗口允许存档和复活。等救援队列关闭才把空出来的位置写进现场。
// 不把异室的死亡传给同伴，也不让已死角色继续积累见闻。
pub(crate) fn settle(
    s: &mut EngineState,
    e: &mut EventBuilder,
    source: &mut dyn DecisionSource,
) -> Result<(), String> {
    if !active(s) || s.scenario_state["hunt"].is_null() {
        return Ok(());
    }
    let track =
        serde_json::from_value(s.scenario_state["hunt"].clone()).map_err(|x| x.to_string())?;
    let mut c = Chase {
        s,
        e,
        source,
        track,
        asked: BTreeSet::new(),
        error: None,
    };
    let mut last_death = None;
    for id in std::mem::take(&mut c.track.fallen) {
        let who = c.name(&id);
        let room = c.room(&id);
        if c.living(&id) {
            let action = match (room.as_str(), c.round()) {
                ("美食街", _) => "桌下的水忽然全漏光了。趴在地上的人撑起胳膊，咳出一大口水。",
                ("卷帘机房", _) => "电机倒转了一圈。铁条抬起半尺，门下的人挣扎着爬了出来。",
                ("玻璃连廊", _) => {
                    "断口下面传来咳嗽声。墙外伸出的一截检修架把人接住了。一只手重新扒上断口。"
                }
                ("仓库", _) => "笼车轮子弹出一颗螺丝，货架歪了。夹缝里的人趁机抽身，跌坐在地上。",
                ("东门外", _) => "有人俯下身，把趴在门外的人翻了过来。一阵呛咳。",
                ("洗车房", _) => "两只滚刷突然反转，夹在中间的人被甩到路边，剧烈地呛咳起来。",
                ("卸货坡道", 26) if c.get("left_in") == id => {
                    "门里的呼吸声又响了起来。水迹停在了门底下。"
                }
                ("卸货坡道", 26) => "一颗螺栓崩了出来。铁门歪向一边，门底的人顺势滚了出去。",
                _ => "胸口忽然一起伏，接着猛地吸进一口气。",
            };
            let line = if action.starts_with("胸口") {
                format!("{who}的{action}")
            } else {
                action.to_string()
            };
            let line = if room == "货梯" && c.get("taken") == id {
                let note = format!("你看见{who}被吞了进去，又从铁皮里摔回轿厢。这个人活下来了。");
                for who_saw in c.witnesses(&room) {
                    if let Some(mem) = c.track.anchors.get_mut(&who_saw) {
                        mem.retain(|l| l != &format!("你看见{who}在货梯里消失在轿厢内壁。"));
                    }
                    if who_saw != id {
                        c.seal(&who_saw, &note)
                    }
                }
                format!("墙面鼓起一大块。里面有人在撞。第三下，{who}摔回了轿厢，还在喘气。")
            } else if line.contains(&who) {
                line
            } else {
                format!("{line}{who}还活着。")
            };
            let line=if oath::active(c.s){oath::returning(&c,&who,&room)}else{line};
            c.shot(&room, "breath", &id, "", &line);
        } else {
            let line = if oath::active(c.s){ oath::death(&c,&who,&room) }else{ match room.as_str() {
                "美食街" => format!("桌底只剩一只鞋。水面平了，再也看不见{who}。"),
                "卷帘机房" => format!("卷帘停了。{who}那一侧，再没有敲门声。"),
                "玻璃连廊" => format!("桥下传来一声闷响。再叫{who}，没人应了。"),
                "仓库" => format!("车轮还在空转。压在货架下的{who}没了呼吸。"),
                "货梯" if c.get("taken") == id => {
                    format!("铁皮上最后一点凸痕也消失了。{who}没能出来。")
                }
                "洗车房" => format!("滚刷停了。掉下来的只有{who}的工牌。"),
                "卸货坡道" if c.round() == 26 && c.get("left_in") != id => {
                    format!("铁门落下。外头有人蹲下来，冲门缝里叫了几声{who}，里面始终没人应。")
                }
                "卸货坡道" if c.get("left_in") == id => {
                    format!("门里有人敲了两下。等外头的人贴过去叫{who}，再也没了动静。")
                }
                _ => format!("有人伸手去试{who}的鼻息。过了一会儿，轻轻摇了摇头。"),
            }};
            c.shot(&room, "still", &id, "", &line);
            last_death = Some(room);
            c.track.memories.remove(&id);
            c.track.anchors.remove(&id);
        }
    }
    // 普通致命伤有免死窗口。主任务已经不可逆地失败时才结算抹杀。
    // 不触发第二次免死、护盾或复苏。待命人员不在名单内，也不传话给现场 NPC。
    if c.s.objectives_impossible && crate::state::requires_completion(&c.s.world) {
        let alive = c.alive();
        let by_room = alive.iter().map(|id| c.room(id)).collect::<BTreeSet<_>>();
        for room in &by_room {
            let line = if oath::active(c.s) {oath::judgment(&c)}else if c.flag("extra") {
                "那双湿脚印跟着人跨过了东门。主神判定，任务失败。没有人能回去了。"
            } else {
                "老刘和小康都死了。主神判定，任务失败。没有人能回去了。"
            };
            c.shot(room, "judgment", "", "", line);
        }
        for id in alive {
            let room = c.room(&id);
            let who = c.name(&id);
            c.shot(
                &room,
                "erase",
                &id,
                "",
                &format!("{who}的呼吸突然停了。人还往前走了半步，直挺挺地倒了下去。"),
            );
            if let Some(card) = c.s.character_mut(&id) {
                card.status.hp = 0;
                card.alive = false;
            }
            c.s.deaths_this_world = c.s.deaths_this_world.saturating_add(1);
            c.e.push(
                "CharacterDied",
                Some(&id),
                None,
                json!({"cause":"objective_failed","terminal":true}),
                "public",
                "program",
                c.round(),
                &format!("r{}-forfeit-{id}", c.round()),
                c.s.save_seq,
            );
            c.track.memories.remove(&id);
            c.track.anchors.remove(&id);
            last_death = Some(room);
        }
    }
    if c.alive().is_empty() && !c.s.player_aborted && !c.flag("final_cut") {
        c.set("final_cut", true);
        let room = last_death.unwrap_or_else(|| c.s.world.starting_scene_id.clone());
        let (motion, txt) = (
            "shutter",
            if oath::active(c.s) {oath::outro(&c)} else if c.s.objectives_impossible {
                "主神空间没有等到一个人回来。"
            } else {
                "最后一扇卷帘门落下来。门外，保安亭里的电水壶刚好烧开。"
            },
        );
        c.shot(&room, motion, "", "", txt);
    }
    c.s.scenario_state["hunt"] = json!(c.track);
    Ok(())
}

impl Chase<'_> {
    fn round(&self) -> u32 {
        self.s.round
    }
    // 剧情随机只由种子与固定用途决定。无关的分支不得挪动另一房间的结果。
    fn roll(&self, key: &str, n: usize) -> usize {
        let mut x = self.s.seed;
        for b in key.bytes() {
            x = (x ^ u64::from(b)).wrapping_mul(0x100000001b3)
        }
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((x ^ (x >> 31)) % n.max(1) as u64) as usize
    }
    fn alive(&self) -> Vec<String> {
        let mut ids = self.s.alive_character_ids();
        if !self.s.lineup.is_empty() {
            ids.sort_by_key(|id| self.s.lineup.iter().position(|v| v == id));
        }
        ids
    }
    fn room(&self, id: &str) -> String {
        self.s
            .scene_by_character
            .get(id)
            .cloned()
            .unwrap_or_default()
    }
    fn here(&self, room: &str) -> Vec<String> {
        self.alive()
            .into_iter()
            .filter(|i| self.room(i) == room)
            .collect()
    }
    fn name(&self, id: &str) -> String {
        self.s
            .character(id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| id.into())
    }
    fn living(&self, id: &str) -> bool {
        self.s.in_lineup(id) && self.s.character(id).is_some_and(|p| p.alive)
    }
    fn set<T: Serialize>(&mut self, k: &str, v: T) {
        self.track.props.insert(k.into(), json!(v));
    }
    fn flag(&self, k: &str) -> bool {
        self.track
            .props
            .get(k)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn num(&self, k: &str) -> i32 {
        self.track.props.get(k).and_then(Value::as_i64).unwrap_or(0) as i32
    }
    fn get(&self, k: &str) -> String {
        self.track
            .props
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into()
    }
    fn changed(&self, room: &str, k: &str) -> bool {
        self.s
            .world
            .scenes
            .iter()
            .find(|r| r.scene_id == room)
            .and_then(|r| r.facts.iter().find(|f| f.fact_id == k))
            .is_some_and(|f| {
                self.s
                    .facts
                    .get(&format!("{room}:{k}"))
                    .is_some_and(|v| v != &f.initial_value)
            })
    }
    fn close(&mut self, room: &str, k: &str) {
        self.track.closed.insert(format!("{room}:{k}"));
    }
    fn move_to(&mut self, id: &str, room: &str) {
        let from = self.room(id);
        if from == room || !self.living(id) {
            return;
        }
        if !self.s.world.scenes.iter().any(|r| r.scene_id == room) {
            self.error = Some(format!("未知地点 {room}"));
            return;
        }
        self.s.scene_by_character.insert(id.into(), room.into());
        self.e.push(
            "WorldAdvanced",
            Some(id),
            None,
            json!({"scene_from":from,"scene_to":room}),
            "public",
            "program",
            self.s.round,
            &format!("r{}-{id}-move", self.s.round),
            self.s.save_seq,
        );
    }
    fn gather(&mut self, room: &str) {
        for id in self.alive() {
            self.move_to(&id, room)
        }
    }
    fn present(&mut self, room: &str, people: &[&str]) {
        for names in self.track.stage.values_mut() {
            names.retain(|p| !people.contains(&p.as_str()))
        }
        self.track
            .stage
            .insert(room.into(), people.iter().map(|s| s.to_string()).collect());
    }
    fn people(&self, room: &str) -> Vec<String> {
        self.track.stage.get(room).cloned().unwrap_or_default()
    }
    fn witnesses(&self, room: &str) -> Vec<String> {
        let mut ids = self.here(room);
        ids.extend(self.people(room));
        ids
    }
    fn seal(&mut self, id: &str, item: &str) {
        let facts = self.track.anchors.entry(id.into()).or_default();
        if !facts.iter().any(|x| x == item) {
            facts.push(item.into())
        }
    }
    fn see(&mut self, room: &str, body: &str) {
        for id in self.witnesses(room) {
            let lines = self.track.memories.entry(id).or_default();
            lines.push(format!("在{room}，{body}"));
            if lines.len() > 15 {
                lines.remove(0);
            }
        }
    }
    // 台词和动作逐镜播放。传给渲染器的只有镜头当时在场的人及已发生的动作。
    fn cue(&mut self, room: &str, motion: &str, who: &str, other: &str, ms: u32) -> Value {
        self.track.take += 1;
        let people = self.people(room);
        let cast: Vec<_> = self.here(room).iter().map(|id| self.name(id)).collect();
        let key = format!("H{:03}", self.track.take);
        let mut frame = json!({"motion":motion,"focus":self.name(who),"other":self.name(other),
            "cast":cast,"present":people,"at":ms,"take":self.track.take});
        if oath::active(self.s){ oath::frame(self, room, &mut frame); }
        if room == "卸货坡道" {
            if self.flag("side_shown") {
                frame["slopeSide"] = json!(self.num("side"));
            }
            frame["rubber"] = json!(self.flag("mat_laid"));
        }
        if room == "洗车房" || room == "卸货坡道" {
            frame["foot"] = json!(self.num("ride") == 2);
        }
        if room == "货梯" && !self.get("hostage").is_empty() {
            frame["captive"] = json!(self.name(&self.get("hostage")));
        }
        if matches!(motion, "still" | "breath") {
            frame["offstage"] = json!(
                self.get("taken") == who
                    || matches!(room, "玻璃连廊" | "美食街" | "洗车房")
                    || self.get("left_in") == who
            );
        }
        json!({"scene_id":room,"beat_id":key,"stage_present":people,"hunt":frame})
    }
    fn shot(&mut self, room: &str, motion: &str, who: &str, other: &str, line: &str) {
        if line.is_empty() || !self.s.world.scenes.iter().any(|r| r.scene_id == room) {
            self.error = Some(format!("非法镜头 {room} {motion}"));
            return;
        }
        let ms = (1100 + line.chars().count() as u32 * 128).clamp(2200, 8700);
        let mut p = self.cue(room, motion, who, other, ms);
        p["narration"] = json!(line);
        let key = p["beat_id"].as_str().unwrap().to_string();
        self.e.push(
            "KeeperBeatPlayed",
            Some("keeper"),
            Some(&key),
            p,
            "public",
            "program",
            self.round(),
            &format!("r{}-{key}", self.round()),
            self.s.save_seq,
        );
        // 结局裁定属于主神视角。居民只记住商场里亲眼见到的事。
        if !matches!(motion, "judgment" | "erase" | "shutter") {
            self.see(room, line);
        }
    }
    fn glimpse(
        &mut self,
        room: &str,
        who: &str,
        motion: &str,
        other: &str,
        common: &str,
        detail: &str,
    ) {
        let mut p = self.cue(
            room,
            motion,
            who,
            other,
            (1000 + 125 * (common.chars().count() + detail.chars().count()) as u32).min(8500),
        );
        p["narration"] = json!(format!("{common}{detail}"));
        let key = p["beat_id"].as_str().unwrap().to_string();
        self.e.push(
            "KeeperBeatPlayed",
            Some("keeper"),
            Some(&key),
            p,
            "public",
            "program",
            self.round(),
            &format!("r{}-{key}", self.round()),
            self.s.save_seq,
        );
        self.see(room, common);
        self.seal(who, detail);
    }
    // 敌人只得到由触碰、倒影及水路提供的观察，既不列出全队名单，也没有第三方见闻。
    fn stalk(&mut self, sight: &str, actions: &[&str], fallback: usize) -> usize {
        let key = "npc_reflection";
        let choices = actions.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        let view=format!("你是藏在反光面里的鬼。只能根据亲眼见过的动作下手。出声就会被识破，line 必须为空。你想活着离开大楼，善于冒充、利用同伴之间的信任，先给人一次甜头。不能凭空移动到干地或转到看不到的地方。{sight}");
        let q = RoleQuestion::danger(self.s, key, true, &view, &choices);
        let pick = danger_choices(self.s, self.e, self.source, vec![q]).remove(key);
        let n = pick.as_ref().map_or(fallback, |x| x.0);
        self.e.push(
            "WorldAdvanced",
            Some(key),
            None,
            json!({"danger_decision":true,
            "source":if pick.is_some(){"role"}else{"local"},"picked":n,"options":actions.len()}),
            "main_god_only",
            "program",
            self.round(),
            &format!("r{}-{key}-danger-0", self.round()),
            self.s.save_seq,
        );
        n
    }
    fn say(&mut self, room: &str, who: &str, line: &str) {
        self.voice(room, who, line, false);
    }
    fn voice(&mut self, room: &str, who: &str, line: &str, model: bool) {
        let src = if model { "ai_intent" } else { "program" };
        let actor = self.s.character(who).is_some();
        let name = self.name(who);
        let mut p = self.cue(
            room,
            "call",
            who,
            "",
            (850 + line.chars().count() as u32 * 125).clamp(1650, 6500),
        );
        let key = p["beat_id"].as_str().unwrap().to_string();
        let corr = format!("r{}-{key}", self.round());
        if actor {
            p["kind"] = json!("public");
            p["body"] = json!(line);
            self.e.push(
                "CommunicationSent",
                Some(who),
                None,
                p,
                "public",
                src,
                self.round(),
                &corr,
                self.s.save_seq,
            );
        } else {
            p["narration"] = json!("");
            p["npc_name"] = json!(name);
            p["npc_line"] = json!(line);
            self.e.push(
                "KeeperBeatPlayed",
                Some("keeper"),
                Some(&key),
                p,
                "public",
                src,
                self.round(),
                &corr,
                self.s.save_seq,
            );
        }
        self.see(room, &format!("{name}说“{line}”"));
    }
    fn hit(&mut self, id: &str, n: i32) {
        if self.living(id) && n > 0 {
            let corr = format!("r{}-impact-{id}", self.round());
            self.s
                .apply_effect(&format!("damage:{n}"), id, self.e, &corr);
            if !self.living(id) {
                self.track.fallen.push(id.into())
            }
        }
    }
    fn fatal(&mut self, id: &str) {
        if let Some(p) = self.s.character(id) {
            self.hit(id, p.status.hp + 6);
        }
    }
    fn goal(&mut self, key: &str) {
        if !self.s.objectives_completed.iter().any(|o| o == key) {
            self.s.objectives_completed.push(key.into())
        }
    }
    fn end(&mut self, win: bool) {
        if win {
            self.goal("O02")
        } else {
            self.s.objectives_impossible = true
        }
    }
    fn view(&self, id: &str, room: &str, local: bool, now: &str) -> String {
        let mut lines = Vec::new();
        if local {
            lines.push(format!("你是{id}。"))
        }
        if !local {
            if let Some(order) = self.s.world.world_rules.first() {
                lines.push(format!(
                    "只有你和队友知道的私下委托，不许说出口或交代来意。{order}"
                ));
            }
        }
        let others = self
            .witnesses(room)
            .iter()
            .filter(|who| *who != id)
            .map(|p| self.name(p))
            .collect::<Vec<_>>();
        lines.push(format!(
            "你在{room}。{}",
            if others.is_empty() {
                "暂时只有你在这里。".into()
            } else {
                format!("眼下同处的还有{}。", others.join("、"))
            }
        ));
        if oath::active(self.s){oath::describe(self,id,local,&mut lines);}
        if let Some(a) = self.track.anchors.get(id) {
            lines.push(format!("你还记得{}", a.join(" ")))
        }
        if let Some(past) = self.track.memories.get(id) {
            let mut room_left = 710usize;
            let mut tail = vec![];
            for line in past.iter().rev() {
                let n = line.chars().count();
                if n > room_left {
                    break;
                }
                room_left -= n;
                tail.push(line.as_str());
            }
            tail.reverse();
            lines.push(format!(
                "你刚才亲眼所见或听到的原话，按发生顺序。\n{}",
                tail.join("\n")
            ));
        }
        lines.push(format!("就在这一刻，{now}"));
        let view=lines.join("\n");
        if oath::active(self.s) && local && id=="黄亚健" && self.round()==43 {
            view.replace("李鸿瑞","年轻人")
        }else{view}
    }
    fn ask(&mut self, id: &str, now: &str, actions: &[&str], fallback: usize) -> usize {
        self.ask_all(&[id.into()], now, actions, fallback)
            .get(id)
            .copied()
            .unwrap_or(fallback)
    }
    fn ask_all(
        &mut self,
        ids: &[String],
        now: &str,
        actions: &[&str],
        fallback: usize,
    ) -> BTreeMap<String, usize> {
        let seats = ids
            .iter()
            .map(|id| (id.clone(), self.room(id), false))
            .collect::<Vec<_>>();
        self.dispatch(&seats, now, actions, fallback)
    }
    fn local(
        &mut self,
        room: &str,
        name: &str,
        now: &str,
        actions: &[&str],
        fallback: usize,
    ) -> usize {
        self.dispatch(&[(name.into(), room.into(), true)], now, actions, fallback)
            .get(name)
            .copied()
            .unwrap_or(fallback)
    }
    fn dispatch(
        &mut self,
        seats: &[(String, String, bool)],
        now: &str,
        actions: &[&str],
        fallback: usize,
    ) -> BTreeMap<String, usize> {
        let choices: Vec<String> = actions.iter().map(|s| s.to_string()).collect();
        let mut questions = Vec::new();
        let mut slots = Vec::new();
        let mut out = BTreeMap::new();
        for (id, room, local) in seats {
            let role = if *local {
                format!("npc_{id}")
            } else {
                id.to_string()
            };
            if fallback >= actions.len()
                || !self.asked.insert(role.clone())
                || (!local && !self.living(id))
                || (*local && !self.people(room).contains(id))
            {
                self.error = Some(format!(
                    "第 {} 轮有无效的行动席位 {id} 于 {room}",
                    self.round()
                ));
                out.insert(id.clone(), fallback);
                continue;
            }
            let view = self.view(id, room, *local, now);
            questions.push(RoleQuestion::danger(self.s, &role, *local, &view, &choices));
            slots.push((id.clone(), room.clone(), role));
        }
        // 同时响应的人听不到彼此尚未执行的决定或台词。下一次现场呼救只能听到已经发出的声音。
        let mut picks = danger_choices(self.s, self.e, self.source, questions);
        let mut heard = BTreeSet::new();
        for (id, room, key) in slots {
            let taken = picks.remove(&key);
            let decision = taken.as_ref().map_or(fallback, |p| p.0);
            self.e.push("WorldAdvanced",Some(&key),None,json!({"danger_decision":true,
                    "source":if taken.is_some(){"role"}else{"local"}, "picked":decision,"options":actions.len()}),
                "main_god_only","program",self.round(),&format!("r{}-{key}-danger-0",self.round()),self.s.save_seq);
            out.insert(id.clone(), decision);
            if let Some((_, Some(line))) = taken {
                let clean = crate::ai_source::public_local_line(&line);
                let body = clear_call(
                    &clean,
                    self.track.memories.get(&id),
                    &self
                        .witnesses(&room)
                        .iter()
                        .map(|p| self.name(p))
                        .collect::<Vec<_>>(),
                );
                if body.trim().is_empty()
                    || !heard.insert((room.clone(), body.clone()))
                    || forbidden(&body, self.s)
                {
                    continue;
                }
                self.voice(&room, &id, &body, true);
            }
        }
        out
    }
}

fn forbidden(line: &str, s: &EngineState) -> bool {
    let text = line
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>();
    [
        "主神",
        "轮回者",
        "轮回空间",
        "过副本",
        "任务条件",
        "系统派",
        "通关",
        "任务是",
        "任务要求",
    ]
    .iter()
    .any(|s| text.contains(s))
        || (!oath::active(s) && (text.contains("委托人")||text.contains("委托要求")))
        || s.world.world_rules.first().is_some_and(|order| {
            let o: Vec<char> = order.chars().filter(|c| c.is_alphanumeric()).collect();
            o.windows(11)
                .any(|w| text.contains(&w.iter().collect::<String>()))
        })
}
// Keep complete speech acts. In particular keep the name with the sentence which
// follows it and never silently reverse a refusal, a question or a condition.
fn clear_call(raw: &str, past: Option<&Vec<String>>, names: &[String]) -> String {
    let Some(past) = past else { return raw.into() };
    let utterance = |sentence: &str| {
        let mut v = sentence
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>();
        let mut to = String::new();
        for name in names
            .iter()
            .map(String::as_str)
            .chain(["韩队", "大伙", "大家"])
        {
            if let Some(x) = v.strip_prefix(name) {
                to.push_str(name);
                v = x.to_string();
                break;
            }
        }
        let key = match v.as_str() {
            "都踩干的" | "踩干的" | "踩干地" | "走干的" | "走干地" | "避开水" | "避开积水"
            | "别碰水" | "都别踩水" | "别踩水" | "别踩积水" | "绕开地上的水" | "离水远点"
            | "往干处走" | "别踩到水" => "#避水",
            "快往前爬" | "别回头往前爬" | "往前爬" | "朝前爬" | "向前爬" | "朝前爬啊" => {
                "#前爬"
            }
            "我去机房" | "我去右边机房" | "我走右边机房" | "我走机房" | "我去卷帘机房" => {
                "#机房"
            }
            "我去监控室" | "我走监控室" | "我去左边监控室" | "我走左边监控室" => {
                "#监控室"
            }
            _ => v.as_str(),
        };
        (to, key.to_string())
    };
    let mut last = BTreeSet::new();
    for heard in past
        .iter()
        .rev()
        .filter_map(|s| s.split_once("说“").map(|e| e.1))
        .take(4)
    {
        for unit in heard.split_inclusive(['。', '！', '？', '!', '?']) {
            let k = utterance(unit);
            if !k.1.is_empty() && !unit.contains(['?', '？']) {
                last.insert(k);
            }
        }
    }
    let mut result = String::new();
    for sentence in raw.split_inclusive(['。', '！', '!', '？', '?']) {
        let k = utterance(sentence);
        if k.1.is_empty() || !last.contains(&k) || sentence.contains(['？', '?']) {
            result.push_str(sentence)
        }
    }
    result.trim().to_string()
}
