import { useCallback, useEffect, useRef, useState } from "react";
import { api, isTauri } from "./api";
import { parseFreeCommand } from "./commandParser";
import { phaseLabel } from "./format";
import { DeathOverrideModal } from "./components/DeathOverrideModal";
import { GrowthPanel } from "./components/GrowthPanel";
import { InterventionPanel } from "./components/InterventionPanel";
import { LiveStream } from "./components/LiveStream";
import { RosterPanel } from "./components/RosterPanel";
import { ReviewDrawer, type ReviewFilter } from "./components/ReviewDrawer";
import { UpdatePanel } from "./components/UpdatePanel";
import { useUpdater } from "./updater";
import type {
  CommandOutcome,
  InterventionChoice,
  ManualSaveInfo,
  PlayerCommand,
  ProgressionCommand,
  ProgressionOutcome,
  RosterPreview,
  ScenarioOption,
  UiView,
} from "./types";

export function App() {
  const [view, setView] = useState<UiView | null>(null);
  const [outcomes, setOutcomes] = useState<CommandOutcome[]>([]);
  const [progressionOutcomes, setProgressionOutcomes] = useState<ProgressionOutcome[]>([]);
  const [notice, setNotice] = useState("");
  const [started, setStarted] = useState(false);
  const [seed, setSeed] = useState("5");
  const [worldId, setWorldId] = useState("");
  const [saveDir, setSaveDir] = useState("");
  const [resume, setResume] = useState(false);
  const [focusMode, setFocusMode] = useState(true);
  const [rosterPreview, setRosterPreview] = useState<RosterPreview[]>([]);
  const [initialLineup, setInitialLineup] = useState<string[]>([]);
  const [scenarios, setScenarios] = useState<ScenarioOption[]>([]);
  const [manualInfo, setManualInfo] = useState<ManualSaveInfo | null>(null);
  const [selectedCharacter, setSelectedCharacter] = useState<string | null>(null);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [growthOpen, setGrowthOpen] = useState(false);
  const [updateOpen, setUpdateOpen] = useState(false);
  const [reviewFilter, setReviewFilter] = useState<ReviewFilter>("all");
  const [reviewScrollTop, setReviewScrollTop] = useState(0);
  const [freeConfirm, setFreeConfirm] = useState<{
    command: PlayerCommand;
    label: string;
    detail: string;
  } | null>(null);
  const native = isTauri();
  const updater = useUpdater(native);
  const inFlight = useRef<Promise<void> | null>(null);
  const lastSignature = useRef("");
  const hadView = useRef(false);

  // 600ms 轮询复用在途请求，且仅在 Engine 投影实际变化时触发 React 重渲染；
  // 交互提交后以 force=true 立即拉取最新裁定结果。
  const refresh = useCallback(async (force = false): Promise<void> => {
    if (!force && inFlight.current) return inFlight.current;
    const task = (async () => {
      try {
        const [v, o, p, err] = await Promise.all([
          api.uiView(),
          api.recentOutcomes(),
          api.recentProgressionOutcomes(),
          api.lastError(),
        ]);
        const signature = JSON.stringify([v, o, p, err]);
        if (!force && signature === lastSignature.current) return;
        lastSignature.current = signature;
        hadView.current = true;
        setView(v);
        setOutcomes(o);
        setProgressionOutcomes(p);
        if (err) {
          setNotice(`Engine 错误：${err}`);
        } else {
          // 启动初期存档尚未落盘时的读取失败提示不得残留为「存档损坏」警告。
          setNotice((prev) =>
            prev.startsWith("读取 Engine 状态失败") || prev.startsWith("Engine 错误") ? "" : prev,
          );
        }
      } catch (e) {
        if (hadView.current) setNotice(`读取 Engine 状态失败：${String(e)}`);
      }
    })();
    inFlight.current = task;
    try {
      await task;
    } finally {
      if (inFlight.current === task) inFlight.current = null;
    }
  }, []);

  useEffect(() => {
    if (!started) return;
    void refresh(true);
    const timer = window.setInterval(() => void refresh(), 600);
    return () => window.clearInterval(timer);
  }, [started, refresh]);

  useEffect(() => {
    if (!native) return;
    let alive = true;
    void api.rosterPreview()
      .then((list) => {
        if (!alive) return;
        setRosterPreview(list ?? []);
        setInitialLineup((list ?? []).map((c) => c.id));
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [native]);

  // D-029：程序启动即扫描 data/worlds/*.json；添加到该文件夹的剧本全部进入下拉。
  useEffect(() => {
    if (!native) return;
    let alive = true;
    void api.scenarioPreview()
      .then((list) => {
        if (!alive) return;
        setScenarios(list ?? []);
        setWorldId((prev) =>
          (list ?? []).some((s) => s.world_id === prev) ? prev : (list?.[0]?.world_id ?? ""),
        );
      })
      .catch((e) => setNotice(`读取剧本文件夹失败：${String(e)}`));
    return () => { alive = false; };
  }, [native]);

  // D-030：手动存档的只读摘要；读取路径与当前「自动存档目录」同一规则。
  useEffect(() => {
    if (!native) return;
    let alive = true;
    void api.manualSaveInfo(saveDir.trim() || undefined)
      .then((info) => { if (alive) setManualInfo(info ?? null); })
      .catch(() => { if (alive) setManualInfo(null); });
    return () => { alive = false; };
  }, [native, saveDir, started]);

  const submitCommand = async (command: PlayerCommand) => {
    try {
      const result = await api.submitCommand(command);
      setNotice(result.message);
      await refresh(true);
    } catch (e) {
      setNotice(`提交失败：${String(e)}`);
    }
  };

  const submitProgressionCommand = async (command: ProgressionCommand) => {
    try {
      const result = await api.submitProgressionCommand(command);
      if (command.type === "select_world" && result.accepted) {
        // SelectWorld 已把存档重置到下一周目；唤醒 Engine 继续跑新世界。
        await api.startSession({ seed: Number(seed) || 0, save_dir: saveDir.trim(), resume: true });
        setNotice("新的世界已开始。");
      } else if (command.type === "auto_shop" && result.accepted) {
        // D-033：购买完成后，让已配置 API 的玩家 AI 投票选本；失败时保留人工选本按钮。
        try {
          const message = await api.aiSelectNextWorld();
          setNotice(message);
        } catch (e) {
          setNotice(`购物完成，但 AI 选本失败：${String(e)}。可人工选择未跑过的剧本。`);
        }
      } else {
        setNotice(result.message);
      }
      await refresh(true);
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
      await refresh(true);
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
    if (!resume && !worldId) {
      setNotice("剧本文件夹里没有可读剧本，请先放入 .json 剧本文件。");
      return;
    }
    if (!resume && rosterPreview.length > 0 && initialLineup.length === 0) {
      setNotice("出战名单至少要选择一名轮回者。");
      return;
    }
    try {
      await api.startSession({
        seed: parsed,
        save_dir: saveDir.trim(),
        resume,
        world_id: resume ? undefined : worldId,
        participant_ids: resume || rosterPreview.length === 0 ? undefined : initialLineup,
      });
      setStarted(true);
      setNotice("会话已启动，等待 Engine 阶段裁定。");
      await refresh(true);
    } catch (e) {
      setNotice(`启动失败：${String(e)}`);
    }
  };

  const saveManual = async () => {
    try {
      const info = await api.manualSave();
      setManualInfo(info);
      setNotice(`已主动存档：${info.world_name} · 第 ${info.round} 回合。读取自动存档不会覆盖它。`);
    } catch (e) {
      setNotice(`主动存档失败：${String(e)}`);
    }
  };

  // D-030：用独立手动存档恢复为当前自动槽并继续。运行中禁止读取（避免两个 Engine 同时写）。
  const loadManual = async () => {
    const parsed = Number(seed);
    if (!Number.isInteger(parsed) || parsed < 0) {
      setNotice("种子必须是非负整数。");
      return;
    }
    try {
      await api.startSession({
        seed: parsed,
        save_dir: saveDir.trim(),
        resume: false,
        from_manual: true,
      });
      setStarted(true);
      setNotice("已读取手动存档，会话从该存档继续。");
      await refresh(true);
    } catch (e) {
      setNotice(`读取手动存档失败：${String(e)}`);
    }
  };

  const canReadManual = !!manualInfo && (!started || view?.phase === "world_end");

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
          <span className="muted">V0.15.1 · 更新验证</span>
        </div>
        <div className="topbar-info">
          {view ? (
            <>
              <span>{view.world_name}</span>
              <span className="muted">
                第 {view.round} 回合 · {phaseLabel(view.phase)}
              </span>
              <span className="muted">存档 {view.save_seq}</span>
            </>
          ) : (
            <span className="muted">未启动会话</span>
          )}
        </div>
        <div className="topbar-actions">
          {focusMode ? (
            <button
              className="secondary"
              onClick={() => setFocusMode(false)}
              title="展开主神干预台与完整三栏"
            >
              主神干预
            </button>
          ) : (
            <button
              className="secondary"
              onClick={() => setFocusMode(true)}
              title="收起侧栏，只保留大幅世界直播与叙事字幕"
            >
              专注直播
            </button>
          )}
          <button className="secondary" disabled={!started} onClick={() => setGrowthOpen(true)}>
            永久成长
          </button>
          <button
            className="secondary"
            disabled={!started || !native}
            onClick={() => void saveManual()}
            title="将当前进度存到独立的手动存档位（不覆盖自动存档）"
          >
            手动存档
          </button>
          <button
            className="secondary"
            disabled={!native || !canReadManual}
            onClick={() => void loadManual()}
            title={manualInfo
              ? `手动存档：${manualInfo.world_name} · 第 ${manualInfo.round} 回合`
              : "还没有主动存档"}
          >
            读取手动存档
          </button>
          <button className="secondary" onClick={() => setDrawerOpen(true)}>
            复盘
          </button>
          <button
            className="secondary"
            disabled={!native}
            onClick={() => {
              setUpdateOpen(true);
              void updater.checkForUpdate();
            }}
          >
            {updater.state.status === "available" ||
            updater.state.status === "downloading" ||
            updater.state.status === "ready"
              ? "有新版本"
              : "检查更新"}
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
            {!resume && (
              <label>
                起始世界
                <select value={worldId} onChange={(e) => setWorldId(e.target.value)}>
                  {scenarios.length === 0 && <option value="">（剧本文件夹里没有可读剧本）</option>}
                  {scenarios.map((s) => (
                    <option key={s.world_id} value={s.world_id}>{s.name}</option>
                  ))}
                </select>
              </label>
            )}
            <label>
              存档目录
              <input
                value={saveDir}
                placeholder="留空 = 默认目录 %APPDATA%/MainGodSpace/save"
                onChange={(e) => setSaveDir(e.target.value)}
              />
            </label>
            <label className="check">
              <input
                type="checkbox"
                checked={resume}
                onChange={(e) => setResume(e.target.checked)}
              />
              读取自动存档（双槽）
            </label>
            <button className="primary" onClick={() => void startSession()}>
              启动
            </button>
            <button
              className="secondary"
              disabled={!manualInfo}
              onClick={() => void loadManual()}
              title={manualInfo
                ? `手动存档：${manualInfo.world_name} · 第 ${manualInfo.round} 回合`
                : "还没有主动存档"}
            >
              读取手动存档
            </button>
          </div>
          <div className="muted small">
            {scenarios.length > 0
              ? `从 data/worlds/ 自动读取到 ${scenarios.length} 个剧本：${scenarios.map((s) => s.name).join("、")}`
              : "剧本文件夹 data/worlds/ 目前没有可读剧本"}
            {manualInfo
              ? `　｜　手动存档：${manualInfo.world_name} · 第 ${manualInfo.round} 回合 · 存档 ${manualInfo.save_seq}`
              : "　｜　还没有主动存档"}
          </div>
          {!resume && rosterPreview.length > 0 && (
            <div className="startup-lineup">
              <span className="muted small">本局出战名单（主神指定，最多 {rosterPreview.length} 人）</span>
              {rosterPreview.map((c) => {
                const on = initialLineup.includes(c.id);
                return (
                  <label key={c.id} className={`lineup-choice ${on ? "on" : ""}`}>
                    <input
                      type="checkbox"
                      checked={on}
                      onChange={() =>
                        setInitialLineup((prev) =>
                          prev.includes(c.id) ? prev.filter((id) => id !== c.id) : [...prev, c.id],
                        )
                      }
                    />
                    <span>{c.name}</span>
                    <small>{c.personal_points ?? 0} 点</small>
                  </label>
                );
              })}
            </div>
          )}
          <div className="muted small">
            桌面端直接链接 Engine 库；三栏数值全部来自 Engine 落盘快照，UI 不拥有游戏规则。
          </div>
        </div>
      )}

      <div className={`columns ${focusMode ? "focus-mode" : ""}`}>
        <RosterPanel
          view={view}
          selectedId={selectedCharacter}
          onSelect={setSelectedCharacter}
          compact={focusMode}
        />
        <LiveStream view={view} focus={focusMode} />
        {!focusMode && (
          <InterventionPanel
            view={view}
            outcomes={outcomes}
            notice={notice}
            onSubmit={(cmd) => void submitCommand(cmd)}
            onFreeText={handleFreeText}
          />
        )}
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

      <UpdatePanel
        state={updater.state}
        open={updateOpen}
        onClose={() => setUpdateOpen(false)}
        onCheck={() => void updater.checkForUpdate()}
        onDownload={() => void updater.downloadUpdate()}
        onInstall={() => void updater.installUpdate()}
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
