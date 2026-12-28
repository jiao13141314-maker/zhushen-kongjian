// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.7 提示词骨架与 system prompt 版本（固定五段，顺序不许变）。
//! system prompt 全文必须来自 data/prompts/system_v1.md，代码中绝不内联。

use std::fs;
use std::path::{Path, PathBuf};

use maingodspace_core::model::{ActionDef, CharacterCard};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SYSTEM_PROMPT_FILE: &str = "prompts/system_v1.md";
pub const DEFAULT_SYSTEM_PROMPT_VERSION: &str = "system_v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallType {
    Communication,
    PrivateReply,
    Action,
}

impl CallType {
    pub fn as_str(self) -> &'static str {
        match self {
            CallType::Communication => "communication",
            CallType::PrivateReply => "private_reply",
            CallType::Action => "action",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    System,
    CharacterCard,
    VisibleInfo,
    SequencePack,
    TaskSchema,
}

impl SectionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SectionKind::System => "system",
            SectionKind::CharacterCard => "character_card",
            SectionKind::VisibleInfo => "visible_info",
            SectionKind::SequencePack => "sequence_pack",
            SectionKind::TaskSchema => "task_schema",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PromptSection {
    pub kind: SectionKind,
    pub body: String,
}

/// 动作集摘要：只向 AI 暴露合法 action_id、target_type 与 check_attr（6.7 第 5 段）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionSpec {
    pub action_id: String,
    pub name: String,
    pub description: String,
    pub target_type: String,
    pub check_attr: String,
    pub priority: String,
}

impl From<&ActionDef> for ActionSpec {
    fn from(a: &ActionDef) -> Self {
        Self {
            action_id: a.action_id.clone(),
            name: a.name.clone(),
            description: a.description.clone(),
            target_type: a.target_type.clone(),
            check_attr: serde_json::to_value(a.effective_check_attr())
                .ok()
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_else(|| "观察".to_string()),
            priority: format!("{:?}", a.priority),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PromptSpec {
    pub data_dir: PathBuf,
    pub system_prompt_version: String,
    pub call_type: CallType,
    pub role_id: String,
    pub character_card: CharacterCard,
    /// 第 3 段：Engine 生成的该角色可见部分（场景、可见人物、已发生事件）。
    pub visible_info: String,
    /// 第 3 段：必要的近期个人记忆摘要（已按 6.1 裁剪）。
    pub memory_lines: Vec<String>,
    /// 第 4 段：最近 2 回合公开通讯摘要（已按 6.1 裁剪）。
    pub public_lines: Vec<String>,
    /// 第 4 段：本回合内该角色参与的私聊原文（永不裁）。
    pub private_lines: Vec<String>,
    /// 第 4 段：由程序生成的「XX 与 YY 私聊（内容不可见）」行。
    pub notice_lines: Vec<String>,
    /// 第 5 段：当前场景合法动作集。
    pub legal_actions: Vec<ActionSpec>,
    /// 第 5 段：本角色当前可用的物品、技能与资源摘要。
    pub available_resources: String,
}

#[derive(Debug, Clone)]
pub struct PromptBundle {
    pub sections: Vec<PromptSection>,
    pub prompt_hash: String,
    pub system_prompt_version: String,
    pub character_card_version: String,
}

/// 从数据目录读取 system prompt 全文；文件缺失或为空直接报错，绝不内联回退。
pub fn load_system_prompt(data_dir: &Path) -> Result<String, String> {
    let path = data_dir.join(SYSTEM_PROMPT_FILE);
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("无法读取 system prompt 文件 {}: {}", path.display(), e))?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(format!("system prompt 文件为空：{}", path.display()));
    }
    Ok(trimmed.to_string())
}

/// 规范化实际发送请求内容并计算 SHA-256（6.5 prompt_hash）。
pub fn canonical_prompt(sections: &[PromptSection]) -> String {
    sections
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let body = s.body.replace("\r\n", "\n").trim().to_string();
            format!("=== SECTION {}:{} ===\n{}\n", i + 1, s.kind.as_str(), body)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn compute_prompt_hash(sections: &[PromptSection]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(canonical_prompt(sections).as_bytes());
    format!("{:x}", hasher.finalize())
}

fn task_schema_text(call_type: CallType, actions: &[ActionSpec], resources: &str) -> String {
    let task = match call_type {
        CallType::Communication => {
            "本次提交【通讯意图】：必须提交 1 条公开或私聊通讯，communication 必须是非 null 的对象，\n\
             不得写 null；action 字段必须为 null。公开通讯 channel=public 时 target_id 必须为 null（不得填 R02 等角色 ID）；\n\
             私聊 channel=private 时 target_id 必须填另一名存活角色 ID。不要宣布任何检定结果或数值。"
        }
        CallType::PrivateReply => {
            "本次提交【私聊回应】：只针对本回合已收到的一条有效私聊回应，\n\
             communication 必须是非 null 的对象，channel 必须为 private，target_id 填回给对方；action 字段填 null。\n\
             只输出一条回应；其余已读未回应的私聊不得生成第二条回应。"
        }
        CallType::Action => {
            "本次提交【行动意图】：action 字段必填，action_id 必须来自下方合法动作集；\n\
             communication 字段必须为 null。不得替其他角色行动，不得宣布结果。\n\
             不要原地重复同一个已成功观察的 action；能推进目标时优先选能转场、取得关键物品或完成目标的动作。"
        }
    };
    let action_lines = if actions.is_empty() {
        "- （无合法动作，只能提交 wait 或 observe）".to_string()
    } else {
        actions
            .iter()
            .map(|a| format!("- {}（{}）：{}；target_type={}，check_attr={}，priority={}",
                a.action_id, a.name, a.description, a.target_type, a.check_attr, a.priority))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let output_example = match call_type {
        CallType::Communication => "{\n  \"internal_reasoning_summary\": \"可选简短决策依据\",\n  \"communication\": {\"channel\": \"public|private\", \"target_id\": null, \"body\": \"正文\"},\n  \"action\": null,\n  \"emotion_or_attitude\": \"可选\",\n  \"confidence_or_uncertainty\": \"可选\"\n}",
        CallType::PrivateReply => "{\n  \"internal_reasoning_summary\": \"可选简短决策依据\",\n  \"communication\": {\"channel\": \"private\", \"target_id\": \"对方角色ID\", \"body\": \"正文\"},\n  \"action\": null,\n  \"emotion_or_attitude\": \"可选\",\n  \"confidence_or_uncertainty\": \"可选\"\n}",
        CallType::Action => "{\n  \"internal_reasoning_summary\": \"可选简短决策依据\",\n  \"communication\": null,\n  \"action\": {\"action_id\": \"合法ID\", \"target_id\": null, \"params\": {}, \"intent\": \"角色意图描述\"},\n  \"emotion_or_attitude\": \"可选\",\n  \"confidence_or_uncertainty\": \"可选\"\n}",
    };
    format!(
        "{}\n\n合法 action_id 列表：\n{}\n\n当前可用物品/技能/资源：\n{}\n\n\
         输出格式：只输出一个 JSON 对象，不要在 JSON 外加前后缀文字。\n\
         {}\n\
         示例中 null 仅为占位，本阶段各字段的必填/必须为 null 以顶部说明为准。",
        task, action_lines, resources, output_example
    )
}

/// 组装固定五段提示词（顺序严格 1→5）。
pub fn build_prompt(spec: &PromptSpec) -> Result<PromptBundle, String> {
    let system = load_system_prompt(&spec.data_dir)?;
    let character_card = serde_json::to_string_pretty(&spec.character_card)
        .map_err(|e| format!("角色卡序列化失败：{}", e))?;
    let mut visible = spec.visible_info.trim().to_string();
    if !spec.memory_lines.is_empty() {
        visible.push_str("\n\n近期个人记忆摘要：\n");
        visible.push_str(&spec.memory_lines.join("\n"));
    }
    let mut sequence = String::from("公开通讯摘要：\n");
    if spec.public_lines.is_empty() {
        sequence.push_str("（无）");
    } else {
        sequence.push_str(&spec.public_lines.join("\n"));
    }
    sequence.push_str("\n\n本回合参与的私聊原文（仅本人可见）：\n");
    if spec.private_lines.is_empty() {
        sequence.push_str("（无）");
    } else {
        sequence.push_str(&spec.private_lines.join("\n"));
    }
    sequence.push_str("\n\n程序生成的私聊权限提示：\n");
    if spec.notice_lines.is_empty() {
        sequence.push_str("（无）");
    } else {
        sequence.push_str(&spec.notice_lines.join("\n"));
    }
    let task = task_schema_text(spec.call_type, &spec.legal_actions, &spec.available_resources);

    let sections = vec![
        PromptSection { kind: SectionKind::System, body: system },
        PromptSection { kind: SectionKind::CharacterCard, body: character_card },
        PromptSection { kind: SectionKind::VisibleInfo, body: visible },
        PromptSection { kind: SectionKind::SequencePack, body: sequence },
        PromptSection { kind: SectionKind::TaskSchema, body: task },
    ];
    debug_assert_eq!(
        sections.iter().map(|s| s.kind).collect::<Vec<_>>(),
        vec![
            SectionKind::System,
            SectionKind::CharacterCard,
            SectionKind::VisibleInfo,
            SectionKind::SequencePack,
            SectionKind::TaskSchema,
        ]
    );
    let prompt_hash = compute_prompt_hash(&sections);
    Ok(PromptBundle {
        sections,
        prompt_hash,
        system_prompt_version: spec.system_prompt_version.clone(),
        character_card_version: spec.character_card.card_version.clone(),
    })
}

/// 计算固定保护部分（角色卡 + 合法动作集 + 本回合可见信息）的 token 估算。
pub fn protected_tokens(spec: &PromptSpec) -> u32 {
    let card = serde_json::to_string(&spec.character_card).unwrap_or_default();
    let actions: String = spec.legal_actions.iter().map(|a| {
        format!("{} {} {} {} {}", a.action_id, a.name, a.target_type, a.check_attr, a.priority)
    }).collect::<Vec<_>>().join(" ");
    let system = load_system_prompt(&spec.data_dir).unwrap_or_default();
    crate::context::estimate_tokens(&card)
        + crate::context::estimate_tokens(&actions)
        + crate::context::estimate_tokens(&spec.visible_info)
        + crate::context::estimate_tokens(&spec.available_resources)
        + crate::context::estimate_tokens(&system)
}
