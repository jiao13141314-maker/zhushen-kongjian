//! 使用当前设备安装的普通话朗读组件。只接收纯旁白和公开新线索，
//! 不录音，不把字幕发给外部服务。网页和桌面端使用同一套筛选与发声逻辑。
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Caption {
    pub speaker: String,
    pub text: String,
}

impl Caption {
    pub fn wave(self) -> Result<Vec<u8>, String> {
        if !matches!(self.speaker.as_str(), "旁白" | "线索") {
            return Err("人物对白只显示字幕".into());
        }
        let text = self.text.trim();
        if text.is_empty() || text.chars().count() > 420 || text.contains('\0') {
            return Err("字幕长度无效".into());
        }
        // 用纯文本接口，绝不解释 SSML 或字幕中的任意标记。
        if text.contains(['“', '”', '「', '」', '『', '』', '"']) && self.speaker == "旁白" {
            return Err("请先分开旁白和对白".into());
        }
        render(text)
    }
}

#[cfg(not(windows))]
fn render(_: &str) -> Result<Vec<u8>, String> {
    Err("本机使用浏览器朗读".into())
}

#[cfg(windows)]
fn render(text: &str) -> Result<Vec<u8>, String> {
    use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
    // 独立工作线程拥有 WinRT 初始化与释放的完整生命周期，避免改变窗口线程的 COM 模式。
    let words = text.to_owned();
    std::thread::spawn(move || {
        // SAFETY: 本线程只初始化一次。所有流、语音实例都在 uninitialize 前释放。
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|e| e.to_string())?;
        let result = synthesize(&words).map_err(|e| e.to_string());
        unsafe { RoUninitialize() };
        result
    }).join().map_err(|_| "设备朗读中断".to_string())?
}

#[cfg(windows)]
fn synthesize(text: &str) -> windows::core::Result<Vec<u8>> {
    use windows::{core::{Error, HSTRING}, Media::SpeechSynthesis::SpeechSynthesizer};
    use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
    let voices = SpeechSynthesizer::AllVoices()?;
    let mut chosen = None;
    for i in 0..voices.Size()? {
        let v = voices.GetAt(i)?;
        if v.Language()?.to_string().eq_ignore_ascii_case("zh-CN") {
            let narrator = v.DisplayName()?.to_string().to_lowercase().contains("kangkang");
            chosen = Some(v);
            if narrator { break; }
        }
    }
    let voice = chosen.ok_or_else(|| Error::new(windows::core::HRESULT(-1), "未安装普通话朗读语音"))?;
    let reader = SpeechSynthesizer::new()?;
    reader.SetVoice(&voice)?;
    if let Ok(opts) = reader.Options() {
        let _ = opts.SetSpeakingRate(0.93);
        let _ = opts.SetAudioPitch(0.96);
    }
    let wave = reader.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.join()?;
    let size = wave.Size()?;
    if !(44..=12_000_000).contains(&size) {
        return Err(Error::new(windows::core::HRESULT(-1), "朗读数据长度无效"));
    }
    let buf = Buffer::Create(size as u32)?;
    let data = wave.ReadAsync(&buf, size as u32, InputStreamOptions::None)?.join()?;
    let mut samples = vec![0; data.Length()? as usize];
    DataReader::FromBuffer(&data)?.ReadBytes(&mut samples)?;
    wave.Close()?;
    reader.Close()?;
    Ok(samples)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dialogue_never_reaches_the_reader() {
        for speaker in ["沈九", "守塔人", "NPC", "私聊", "投票", "检定", ""] {
            assert!(Caption{ speaker:speaker.into(), text:"晚安。".into() }.wave().is_err());
        }
        assert!(Caption{ speaker:"旁白".into(), text:"他问：“有船吗？”".into() }.wave().is_err());
    }
}
