import { useCallback, useEffect, useState } from "react";
import { api, isTauri } from "./api";
import { parseFreeCommand } from "./commandParser";
import { DeathOverrideModal } from "./components/DeathOverrideModal";
import { GrowthPanel } from "./components/GrowthPanel";
import { InterventionPanel } from "./components/InterventionPanel";
import { LiveStream } from "./components/LiveStream";
import { RosterPanel } from "./components/RosterPanel";
import { ReviewDrawer, type ReviewFilter } from "./components/ReviewDrawer";
import type {
  CommandOutcome,
  InterventionChoice,
  PlayerCommand,
  ProgressionCommand,
  ProgressionOutcome,
  UiView,
} from "./types";

export function App() {
  const [view, setView] = useState<UiView | null>(null);
  const [outcomes, setOutcomes] = useState<CommandOutcome[]>([]);
  const [progressionOutcomes, setProgressionOutcomes] = useState<ProgressionOutcome[]>([]);
  const [notice, setNotice] = useState("");
  const [started, setStarted] = useState(false);
  const [seed, setSeed] = useState("5");
  const [saveDir, setSaveDir] = useState("./.mgs_save");
  const [resume, setResume] = useState(false);
  const [selectedCharacter, setSelectedCharacter] = useState<string | null>(null);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [growthOpen, setGrowthOpen] = useState(false);
  const [reviewFilter, setReviewFilter] = useState<ReviewFilter>("all");
  const [reviewScrollTop, setReviewScrollTop] = useState(0);
  const [freeConfirm, setFreeConfirm] = useState<{
    command: PlayerCommand;
    label: string;
    detail: string;
  } | null>(null);
  const native = isTauri();

  const refresh = useCallback(async () => {
    try {
      const [v, o, p] = await Promise.all([
        api.uiView(),
        api.recentOutcomes(),
        api.recentProgressionOutcomes(),
      ]);
      setView(v);
      setOutcomes(o);
      setProgressionOutcomes(p);
      const err = await api.lastError();
      if (err) setNotice(`Engine 错误：${err}`);
    } catch (e) {
      setNotice(`读取 Engine 状态失败：${String(e)}`);
    }
  }, []);

  useEffect(() => {
    if (!started) return;
    void refresh();
    const timer = window.setInterval(() => void refresh(), 600);
    return () => window.clearInterval(timer);
  }, [started, refresh]);

  const submitCommand = async (command: PlayerCommand) => {
    try {
      const result = await api.submitCommand(command);
      setNotice(result.message);
      await refresh();
    } catch (e) {
      setNotice(`提交失败：${String(e)}`);
    }
  };

  const submitProgressionCommand = async (command: ProgressionCommand) => {
    try {
      const result = await api.submitProgressionCommand(command);
      setNotice(result.message);
      await refresh();
    } catch (e) {
      setNotice(`成长指令提交失败：${String(e)}`);
    }
  };

  const submitChoice = async (choice: InterventionChoice) => {
    if (!view?.prompt) return;
    try {
      const result = await api.submitDeathChoice(
        view.prompt.decision_id,
        view.prompt.character_id,
        choice,
      );
      setNotice(result.message);
      await refresh();
    } catch (e) {
      setNotice(`决策提交失败：${String(e)}`);
    }
  };

  const startSession = async () => {
    const parsed = Number(seed);
    if (!Number.isInteger(parsed) || parsed < 0) {
      setNotice("种子必须是非负整数。");
      return;
    }
    try {
      await api.startSession({ seed: parsed, save_dir: saveDir.trim(), resume });
      setStarted(true);
      setNotice("会话已启动，等待 Engine 阶段裁定。");
      await refresh();
    } catch (e) {
      setNotice(`启动失败：${String(e)}`);
    }
  };

  const handleFreeText = (text: string) => {
    const parsed = parseFreeCommand(text);
    if (!parsed.ok) {
      setNotice(parsed.message);
      return;
    }
    if (parsed.requireConfirm) {
      setFreeConfirm({
        command: parsed.command,
        label: parsed.command.type === "reward" ? "奖励" : "中止世界",
        detail: `指令：${text.trim()}；需二次确认后才提交 Engine 裁定。`,
      });
      return;
    }
    void submitCommand(parsed.command);
  };

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">
          <strong>主神空间</strong>
          <span className="muted">V0.4 · P8</span>
        </div>
        <div className="topbar-info">
          {view ? (
            <>
              <span>{view.world_name}</span>
              <span className="muted">
                第 {view.round}/{view.max_rounds} 回合 · {view.phase}
              </span>
              <span className="muted">存档 {view.save_seq}</span>
            </>
          ) : (
            <span className="muted">未启动会话</span>
          )}
        </div>
        <div className="topbar-actions">
          <button className="secondary" disabled={!started} onClick={() => setGrowthOpen(true)}>
            永久成长
          </button>
          <button className="secondary" onClick={() => setDrawerOpen(true)}>
            复盘
          </button>
          {!started && (
            <button className="primary" disabled={!native} onClick={() => void startSession()}>
              启动会话
            </button>
          )}
        </div>
      </header>

      {!native && (
        <div className="notice warn global">
          当前为浏览器预览：原生 Tauri 会话未连接，无法读取 Engine 状态或提交干预。
          请在 Windows 桌面客户端运行（Windows 构建 not_verified）。
        </div>
      )}

      {!started && native && (
        <div className="startup">
          <h2>启动或恢复世界</h2>
          <div className="startup-row">
            <label>
              世界种子
              <input value={seed} onChange={(e) => setSeed(e.target.value)} />
            </label>
            <label>
              存档目录
              <input value={saveDir} onChange={(e) => setSaveDir(e.target.value)} />
            </label>
            <label className="check">
              <input
                type="checkbox"
                checked={resume}
                onChange={(e) => setResume(e.target.checked)}
              />
              从双槽存档恢复
            </label>
            <button className="primary" onClick={() => void startSession()}>
              启动
            </button>
          </div>
          <div className="muted small">
            桌面端直接链接 Engine 库；三栏数值全部来自 Engine 落盘快照，UI 不拥有游戏规则。
          </div>
        </div>
      )}

      <div className="columns">
        <RosterPanel view={view} selectedId={selectedCharacter} onSelect={setSelectedCharacter} />
        <LiveStream view={view} />
        <InterventionPanel
          view={view}
          outcomes={outcomes}
          notice={notice}
          onSubmit={(cmd) => void submitCommand(cmd)}
          onFreeText={handleFreeText}
        />
      </div>

      {view?.prompt && (
        <DeathOverrideModal
          prompt={view.prompt}
          disabled={!native}
          onSubmit={(choice) => void submitChoice(choice)}
        />
      )}

      <ReviewDrawer
        view={view}
        open={drawerOpen}
        filter={reviewFilter}
        onFilter={setReviewFilter}
        onClose={() => setDrawerOpen(false)}
        scrollTop={reviewScrollTop}
        onScrollChange={setReviewScrollTop}
      />

      <GrowthPanel
        view={view}
        outcomes={progressionOutcomes}
        notice={notice}
        open={growthOpen}
        onClose={() => setGrowthOpen(false)}
        onSubmit={(cmd) => void submitProgressionCommand(cmd)}
      />

      {freeConfirm && (
        <div className="confirm-mask">
          <div className="confirm-box">
            <h3>二次确认 · {freeConfirm.label}</h3>
            <p>{freeConfirm.detail}</p>
            <div className="confirm-actions">
              <button
                className="primary"
                onClick={() => {
                  const cmd = freeConfirm.command;
                  setFreeConfirm(null);
                  void submitCommand(cmd.type === "reward" ? { ...cmd, confirmed: true } : cmd);
                }}
              >
                确认执行
              </button>
              <button className="secondary" onClick={() => setFreeConfirm(null)}>
                取消
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
