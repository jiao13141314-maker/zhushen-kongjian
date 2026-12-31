import { RELEASES_URL, updateProgressText, type UpdateState } from "../updater";

interface Props {
  state: UpdateState;
  open: boolean;
  onClose: () => void;
  onCheck: () => void;
  onDownload: () => void;
  onInstall: () => void;
}

const STATUS_LABELS: Record<UpdateState["status"], string> = {
  idle: "未检查",
  checking: "检查中",
  available: "有新版本",
  downloading: "下载中",
  ready: "待安装",
  installing: "安装中",
  installed: "已安装",
  up_to_date: "已是最新",
  error: "失败",
};

export function UpdatePanel({
  state,
  open,
  onClose,
  onCheck,
  onDownload,
  onInstall,
}: Props) {
  if (!open) return null;
  const busy =
    state.status === "checking" ||
    state.status === "downloading" ||
    state.status === "installing";
  const percent =
    state.contentLength && state.contentLength > 0
      ? Math.min(100, Math.round((state.downloaded / state.contentLength) * 100))
      : 0;

  return (
    <div className="drawer-mask" onClick={onClose}>
      <div className="drawer update-drawer" onClick={(e) => e.stopPropagation()}>
        <div className="drawer-head">
          <div>
            <h2>下载与安装更新</h2>
            <div className="muted small">
              当前版本 {state.currentVersion || "0.15.2"} · 状态：{STATUS_LABELS[state.status]}
            </div>
          </div>
          <button className="secondary" onClick={onClose}>
            关闭
          </button>
        </div>

        <div className="drawer-body">
          <div className="notice small">
            更新包由 Tauri 使用内置公钥验签后才允许安装；私钥不随客户端分发，也不入库。
            安装前会先写回免死弹窗倒计时与存档时钟。
          </div>

          {state.message && (
            <div className={`notice ${state.status === "error" ? "warn" : ""}`}>
              {state.message}
            </div>
          )}

          {state.status === "available" ||
          state.status === "downloading" ||
          state.status === "ready" ||
          state.status === "installing" ||
          state.status === "installed" ? (
            <section className="growth-section">
              <h3>新版本 {state.version}</h3>
              <div className="growth-card">
                <div className="kv">
                  <span>当前版本</span>
                  <b>{state.currentVersion || "0.15.2"}</b>
                </div>
                <div className="kv">
                  <span>目标版本</span>
                  <b>{state.version}</b>
                </div>
                {state.date && (
                  <div className="kv">
                    <span>发布日期</span>
                    <b>{state.date}</b>
                  </div>
                )}
                {state.notes && (
                  <div className="update-notes">
                    <div className="muted small">更新说明</div>
                    <pre>{state.notes}</pre>
                  </div>
                )}
              </div>
            </section>
          ) : null}

          {(state.status === "downloading" || state.status === "ready") && (
            <section className="growth-section">
              <div className="kv">
                <span>下载进度</span>
                <b>{updateProgressText(state)}</b>
              </div>
              <div className="update-progress">
                <div className="update-progress-fill" style={{ width: `${percent}%` }} />
              </div>
            </section>
          )}

          <div className="update-actions">
            <button
              className="secondary"
              disabled={busy}
              onClick={onCheck}
            >
              {state.status === "up_to_date" ? "重新检查" : "检查更新"}
            </button>
            {state.status === "available" && (
              <button className="primary" onClick={onDownload}>
                下载更新包
              </button>
            )}
            {state.status === "ready" && (
              <button className="primary" onClick={onInstall}>
                安装并重启
              </button>
            )}
          </div>

          <div className="muted small">
            若自动更新端点不可达，可前往{" "}
            <a href={RELEASES_URL} target="_blank" rel="noreferrer">
              GitHub Releases
            </a>{" "}
            手动下载安装包；手动安装同样会保留双槽存档。
          </div>
          <div className="muted small">
            下载镜像节点由{" "}
            <a href="https://mihsian77.github.io/MirrorHub/" target="_blank" rel="noreferrer">
              MirrorHub
            </a>{" "}
            提供；无论走直连还是镜像，更新包都由内置公钥验签。
          </div>
        </div>
      </div>
    </div>
  );
}
