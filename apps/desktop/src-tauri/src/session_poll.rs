//! 后端只把已经落盘的变化传给前端。写命令不使用这份显示缓存。
use super::*;
use std::time::SystemTime;
use maingodspace_engine::persistence::{
    with_save_files, MANIFEST_FILE, PUBLIC_LOG_FILE, REVIEW_LOG_FILE, SLOT_A, SLOT_B,
};

#[derive(Default, PartialEq)]
struct Stamp(Vec<(PathBuf, u64, SystemTime)>);

fn stamp(dir: &Path, data: &Path) -> Result<Stamp, String> {
    let mut files = Vec::new();
    for name in [MANIFEST_FILE, PUBLIC_LOG_FILE, REVIEW_LOG_FILE, &format!("{SLOT_A}.json"), &format!("{SLOT_B}.json")] {
        let path = dir.join(name);
        match path.metadata() {
            Ok(m) => files.push((path, m.len(), m.modified().map_err(|e| e.to_string())?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && name != MANIFEST_FILE => (),
            Err(e) => return Err(format!("等待存档 {name}：{e}")),
        }
    }
    // 自定义剧本和人物文件在运行期间也能被替换。
    for folder in ["", "worlds", "characters", "talents"] {
        let entries = match std::fs::read_dir(data.join(folder)) {
            Ok(items) => items,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && folder == "talents" => continue,
            Err(e) => return Err(e.to_string()),
        };
        for item in entries {
            let item = item.map_err(|e| e.to_string())?;
            let path = item.path();
            if path.extension().is_some_and(|v| v == "json") {
                let m = item.metadata().map_err(|e| e.to_string())?;
                files.push((path, m.len(), m.modified().map_err(|e| e.to_string())?));
            }
        }
    }
    files.sort_unstable();
    Ok(Stamp(files))
}

#[derive(Default, PartialEq)]
struct News {
    outcomes: Vec<CommandOutcome>,
    progression: Vec<ProgressionOutcome>,
    error: Option<String>,
    running: bool,
    paused: bool,
}

#[derive(Default)]
pub(super) struct ViewCache {
    stamp: Stamp,
    view: Option<UiView>,
    news: News,
    revision: u64,
}

#[derive(Serialize)]
pub struct SessionPoll {
    pub revision: u64,
    pub running: bool,
    pub paused: bool,
    pub error: Option<String>,
    pub view: Option<UiView>,
    pub outcomes: Option<Vec<CommandOutcome>>,
    pub progression: Option<Vec<ProgressionOutcome>>,
}

impl SessionState {
    pub fn ui_view(&self) -> Result<UiView, String> {
        self.poll_session(None)?.view.ok_or_else(|| "尚未生成画面".to_string())
    }

    pub fn poll_session(&self, known: Option<u64>) -> Result<SessionPoll, String> {
        let mut cache = self.projection.lock().map_err(|e| e.to_string())?;
        let (dir, deadline, news) = {
            let i = self.inner.lock().map_err(|e| e.to_string())?;
            let dir = i.save_dir.clone().ok_or("尚未启动会话")?;
            (dir, i.prompt_deadline, News {
                outcomes: i.outcomes.clone(), progression: i.progression_outcomes.clone(),
                error: i.last_error.clone(), running: i.running, paused: i.paused,
            })
        };
        let data = Self::data_dir();
        let changed = with_save_files(&dir, || {
            let version = stamp(&dir, &data)?;
            if version == cache.stamp && cache.view.is_some() { return Ok(false); }
            let view = Self::load_view(&dir, &data)?;
            cache.stamp = version;
            cache.view = Some(view);
            Ok::<_, String>(true)
        })?;
        if changed || news != cache.news {
            cache.news = news;
            cache.revision = cache.revision.wrapping_add(1);
        }
        let refresh = known != Some(cache.revision);
        let mut view = if refresh || deadline.is_some() { cache.view.clone() } else { None };
        if let (Some(prompt), Some((started, base))) = (view.as_mut().and_then(|v| v.prompt.as_mut()), deadline) {
            prompt.remaining_seconds = (base - started.elapsed().as_secs_f64()).max(0.0);
        }
        Ok(SessionPoll {
            revision: cache.revision, view,
            running: cache.news.running, paused: cache.news.paused, error: cache.news.error.clone(),
            outcomes: refresh.then(|| cache.news.outcomes.clone()),
            progression: refresh.then(|| cache.news.progression.clone()),
        })
    }
}
