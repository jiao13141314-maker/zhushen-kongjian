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
  const [paused, setPaused] = useState(false);
  const [seed, setSeed] = useState("5");
  const [worldId, setWorldId] = useState("");
  const [saveDir, setSaveDir] = useState("");
  const [resume, setResume] = useState(false);
  const [focusMode, setFocusMode] = useState(true);
  const [rosterPreview, setRosterPreview] = useState<RosterPreview[]>([]);
  const [initialLineup, setInitialLineup] = useState<string[]>([]);
  const [scenarios, setScenarios] = useState<ScenarioOption[]>([]);
  const [manualSlots, setManualSlots] = useState<Array<ManualSaveInfo | null>>([null, null, null]);
  const [manualSlot, setManualSlot] = useState(1);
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
  const manualInfo = manualSlots[manualSlot - 1] ?? null;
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
    const seeded = Number(seed);
    void api.rosterPreview(Number.isInteger(seeded) && seeded >= 0 ? seeded : 5)
      .then((list) => {
        if (!alive) return;
        setRosterPreview(list ?? []);
        setInitialLineup((prev) => {
          const ids = (list ?? []).map((c) => c.id);
          const keep = prev.filter((id) => ids.includes(id));
          return (keep.length > 0 ? keep : ids.slice(0, 3)).slice(0, 3);
        });
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [native, seed, started]);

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
    void api.manualSlots(saveDir.trim() || undefined)
      .then((list) => { if (alive) setManualSlots(list ?? [null, null, null]); })
      .catch(() => { if (alive) setManualSlots([null, null, null]); });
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
      setPaused(false);
      setNotice("会话已启动，等待 Engine 阶段裁定。");
      await refresh(true);
    } catch (e) {
      setNotice(`启动失败：${String(e)}`);
    }
  };

  const saveManual = async () => {
    try {
      if (manualInfo && !window.confirm(`手动槽 ${manualSlot} 已有存档（${manualInfo.world_name} · 第 ${manualInfo.round} 回合），覆盖它吗？`)) return;
      const info = await api.manualSaveSlot(manualSlot);
      setManualSlots((prev) => prev.map((x, i) => (i === manualSlot - 1 ? info : x)));
      setNotice(`已存入手动槽 ${manualSlot}：${info.world_name} · 第 ${info.round} 回合。自动存档不受影响。`);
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
        manual_slot: manualSlot,
      });
      setStarted(true);
      setPaused(false);
      setNotice("已读取手动存档，会话从该存档继续。");
      await refresh(true);
    } catch (e) {
      setNotice(`读取手动存档失败：${String(e)}`);
    }
  };

  const canReadManual = !!manualInfo && (!started || view?.phase === "world_end" || paused);

  const togglePause = async () => {
    try {
      const next = await api.setPaused(!paused);
      setPaused(next);
      setNotice(next ? "已请求暂停：当前回合边界停下，之后可手动存档或读档。" : "已继续运行。");
    } catch (e) {
      setNotice(`暂停操作失败：${String(e)}`);
    }
  };

  const loadAutosave = async () => {
    try {
      await api.reloadAutosave();
      setStarted(true);
      setPaused(false);
      setNotice("已重新读取自动存档，从暂停前的进度继续。");
      await refresh(true);
    } catch (e) {
      setNotice(`读取自动存档失败：${String(e)}`);
    }
  };

  const goHome = () => {
    if (!paused && view?.phase !== "world_end") {
      setNotice("先点暂停，再回主界面。");
      return;
    }
    setStarted(false);
    setView(null);
    setOutcomes([]);
    setProgressionOutcomes([]);
    setNotice("已回到主界面，当前会话已暂停。");
  };

  const resumePaused = async () => {
    try {
      await api.setPaused(false);
      setPaused(false);
      setStarted(true);
      setNotice("继续当前会话。");
      await refresh(true);
    } catch (e) {
      setNotice(`继续失败：${String(e)}`);
    }
  };

  const restartRun = async () => {
    if (!window.confirm("重头开始会清空当前自动存档并回到选人界面（手动存档保留），确定吗？")) return;
    try {
      await api.resetForNewGame();
      setInitialLineup(rosterPreview.slice(0, 3).map((c) => c.id));
      setSeed("5");
      setWorldId(scenarios[0]?.world_id ?? "");
      setResume(false);
      setStarted(false);
      setPaused(false);
      setView(null);
      setOutcomes([]);
      setProgressionOutcomes([]);
      setNotice("已重头开始：请重新选择出战名单和起始世界。");
    } catch (e) {
      setNotice(`重头开始失败：${String(e)}`);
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
          <span className="muted">V0.15.5 · 更新验证</span>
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
          <button className="secondary" disabled={!started || !native || view?.phase === "world_end"} onClick={() => void togglePause()}>
            {paused ? "继续" : "暂停"}
          </button>
          <button className="secondary" disabled={!native || (started && !paused && view?.phase !== "world_end")} onClick={() => void loadAutosave()} title={started ? "先暂停，再重新读取自动存档" : "读取当前自动存档"}>
            读自动档
          </button>
          <button className="secondary" disabled={!started} onClick={goHome} title="先暂停，再回到主界面">
            主界面
          </button>
          <button className="secondary" disabled={!started || !native} onClick={() => void restartRun()} title="清空自动存档并回到选人界面（手动槽保留）">
            重头开始
          </button>
          <select
            aria-label="手动存档槽"
            value={manualSlot}
            onChange={(e) => setManualSlot(Number(e.target.value))}
            title="选择要写入/读取的手动存档槽（固定 3 个）"
          >
            {manualSlots.map((info, i) => (
              <option key={i} value={i + 1}>
                {`槽${i + 1}：${info ? `第${info.round}回合` : "空"}`}
              </option>
            ))}
          </select>
          <button
            className="secondary"
            disabled={!started || !native}
            onClick={() => void saveManual()}
            title="将当前进度存到选中的手动存档槽（不覆盖自动存档）"
          >
            {`存槽${manualSlot}`}
          </button>
          <button
            className="secondary"
            disabled={!native || !canReadManual}
            onClick={() => void loadManual()}
            title={manualInfo
              ? `读取手动槽 ${manualSlot}：${manualInfo.world_name} · 第 ${manualInfo.round} 回合`
              : `手动槽 ${manualSlot} 为空`}
          >
            {`读槽${manualSlot}`}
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
                disabled={paused}
                onChange={(e) => setResume(e.target.checked)}
              />
              {paused ? "读取自动存档请用上方「读取自动存档」按钮" : "读取自动存档（双槽轮转）"}
            </label>
            <button className="primary" onClick={() => void startSession()}>
              启动
            </button>
            {paused && (
              <button className="primary" onClick={() => void resumePaused()}>
                继续当前会话
              </button>
            )}
            <button
              className="secondary"
              disabled={!manualInfo}
              onClick={() => void loadManual()}
              title={manualInfo
                ? `读取手动槽 ${manualSlot}：${manualInfo.world_name} · 第 ${manualInfo.round} 回合`
                : `手动槽 ${manualSlot} 为空`}
            >
              {`读槽${manualSlot}`}
            </button>
          </div>
          <div className="muted small">
            {scenarios.length > 0
              ? `从 data/worlds/ 自动读取到 ${scenarios.length} 个剧本：${scenarios.map((s) => s.name).join("、")}`
              : "剧本文件夹 data/worlds/ 目前没有可读剧本"}
            {`　｜　手动槽：${manualSlots.map((info, i) => info ? `${i + 1}✓` : `${i + 1}空`).join(" ")}`}
            {manualInfo ? `（槽 ${manualSlot}：${manualInfo.world_name} · 第 ${manualInfo.round} 回合）` : ""}
          </div>
          {!resume && rosterPreview.length > 0 && (
            <div className="startup-lineup">
              <span className="muted small">本局出战名单（最多 3 人，勾选顺序即 AI1 / AI2 / AI3）</span>
              {rosterPreview.map((c) => {
                const on = initialLineup.includes(c.id);
                const aiSlot = initialLineup.indexOf(c.id) + 1;
                return (
                  <label key={c.id} className={`lineup-choice ${on ? "on" : ""}`}>
                    <input
                      type="checkbox"
                      checked={on}
                      onChange={() => {
                        if (!on && initialLineup.length >= 3) {
                          setNotice("最多只能选择 3 名轮回者作为 AI1 / AI2 / AI3。");
                          return;
                        }
                        setInitialLineup((prev) =>
                          prev.includes(c.id) ? prev.filter((id) => id !== c.id) : [...prev, c.id],
                        );
                      }}
                    />
                    <span>{on ? `AI${aiSlot} · ${c.name}` : c.name}</span>
                    <small>
                      体{c.attributes["体魄"]} 观{c.attributes["观察"]} 交{c.attributes["交际"]} 意{c.attributes["意志"]}
                    </small>
                    <small>天赋：{c.talents?.length ? c.talents.join("、") : "无"}</small>
                    <small>HP {c.max_hp}</small>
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
