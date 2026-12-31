//! 首发两本的离线演出。根据当前现场选合法意图，读档和换人均无需恢复脚本游标。
//! 保留 1.0.0 剧本文件的原始字节及存档版本锁，判定、骰子和效果仍由通用引擎处理。

use crate::command::{ActionIntent, CallType, RoleContext, ScriptPayload};
use crate::state::EngineState;
use serde_json::Value;

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, "无光的灯塔" | "闹鬼屋")
}

/// 两个首发剧本声明了隐藏目标，但 1.0.0 文件没有为它们配置 objective_rules。
/// 以后剧本自带规则时优先用数据。
pub(crate) fn check_bonus_objective(state: &mut EngineState) {
    if !supports(&state.world.world_id)
        || state.world.objective_rules.contains_key("O03")
        || !state.world.objectives.iter().any(|o| o.objective_id == "O03" && o.hidden)
        || state.objectives_completed.iter().any(|o| o == "O03")
    {
        return;
    }
    let condition = match state.world.world_id.as_str() {
        "无光的灯塔" => "clue:潮纹铜片",
        "闹鬼屋" => "fact:书房:书柜开关=true",
        _ => return,
    };
    if state.objective_condition_holds(condition) {
        state.objectives_completed.push("O03".into());
    }
}

type Task = &'static str;

/// 两项调查可分头做。只有一人时按顺序做，失败后现场未变，下轮会重新尝试。
fn tasks(state: &EngineState, room: &str) -> (Task, Option<Task>) {
    let has = |key: &str| state.objective_condition_holds(key);
    let one = |id| (id, None);
    match (state.world.world_id.as_str(), room) {
        ("无光的灯塔", "滩头") if state.round == 1 =>
            one("检查小艇"),
        ("无光的灯塔", "滩头") => one("走上海堤"),
        ("无光的灯塔", "守望屋") => {
            let log = "读值班日志";
            let power = "合上电闸";
            match (has("clue:值班日志"), has("fact:守望屋:电闸=true")) {
                (false, false) => (log, Some(power)),
                (false, true) => (log, None),
                (true, false) => (power, None),
                _ => one("登上灯塔"),
            }
        }
        ("无光的灯塔", "灯室") if !has("clue:值班日志") => one("返回守望屋"),
        ("无光的灯塔", "灯室") if state.fact_value("滩头", "潮位").and_then(Value::as_i64) == Some(1)
            && !has("clue:潮纹铜片") => one("下到潮下岩窟"),
        ("无光的灯塔", "潮下岩窟") if !has("clue:潮下留言") =>
            one("辨认粉笔字"),
        ("无光的灯塔", "潮下岩窟") if !has("clue:潮纹铜片") =>
            one("取出铜片"),
        ("无光的灯塔", "潮下岩窟") => one("返回灯室"),
        ("无光的灯塔", "灯室") if !has("fact:灯室:灯座=true") =>
            one("擦净透镜"),
        ("无光的灯塔", "灯室") => one("点亮灯塔"),
        ("闹鬼屋", "街道") if state.round == 1 => one("问邻居"),
        ("闹鬼屋", "街道") => one("推开前门"),
        ("闹鬼屋", "门厅") if !has("clue:墙里的抓痕") => one("查看墙纸"),
        ("闹鬼屋", "门厅") => one("走进书房"),
        ("闹鬼屋", "书房") => {
            let diary = "读日记";
            let shelf = "检查书柜";
            match (has("clue:屋主日记"), has("fact:书房:书柜开关=true")) {
                (false, false) => (diary, Some(shelf)),
                (false, true) => (diary, None),
                (true, false) => (shelf, None),
                _ => one("推开地窖门"),
            }
        }
        ("闹鬼屋", "地窖") if !has("clue:屋主日记") => one("爬回书房"),
        ("闹鬼屋", "地窖") if !has("clue:祭文") =>
            one("读祭文"),
        ("闹鬼屋", "地窖") => one("封住仪式"),
        _ => one("observe"),
    }
}

pub(crate) fn perform(ctx: &RoleContext<'_>) -> ScriptPayload {
    if ctx.call_seq != 0 || ctx.call_type == CallType::PrivateReply {
        return ScriptPayload::Skip;
    }
    let state = ctx.state;
    // 与其他剧情本共用在场发言人和问答匹配。没有新见闻时保持安静。
    if ctx.call_type == CallType::Communication {
        return state.keeper_catalog.worlds.get(&state.world.world_id)
            .map(|script| crate::ensemble::perform(ctx, script)).unwrap_or(ScriptPayload::Skip);
    }
    let room = state.scene(ctx.character_id);
    let (primary, secondary) = tasks(state, &room.scene_id);
    let Some(action) = room.legal_actions.iter().find(|a| a.action_id == primary) else {
        return ScriptPayload::Skip;
    };
    let lead = crate::command::assigned_lead(state, &room.scene_id, action, &[]);
    let moving = room.exits.iter().any(|exit| exit.via_action_id == primary);
    let assigned = if moving || lead == Some(ctx.character_id) {
        Some(primary)
    } else {
        secondary.filter(|id| room.legal_actions.iter().find(|a| a.action_id == *id)
            .and_then(|a| crate::command::assigned_lead(state, &room.scene_id, a, lead.as_slice()))
            == Some(ctx.character_id))
    };
    let Some(id) = assigned else { return ScriptPayload::Skip };
    let Some(def) = room.legal_actions.iter().find(|a| a.action_id == id) else {
        return ScriptPayload::Skip;
    };
    ScriptPayload::Action(ActionIntent {
        character_id: ctx.character_id.into(), action_id: id.into(), target: None,
        intent_text: def.description.clone(),
    })
}
