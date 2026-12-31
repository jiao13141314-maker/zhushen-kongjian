import { useCallback, useEffect, useRef, useState } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { getVersion } from "@tauri-apps/api/app";
import { api } from "./api";

export const RELEASES_URL =
  "https://github.com/jiao13141314-maker/zhushen-kongjian/releases";

export type UpdateStatus =
  | "idle"
  | "checking"
  | "available"
  | "downloading"
  | "ready"
  | "installing"
  | "installed"
  | "up_to_date"
  | "error";

export interface UpdateState {
  status: UpdateStatus;
  currentVersion: string;
  version: string;
  notes: string;
  date: string;
  downloaded: number;
  contentLength: number | null;
  message: string;
}

const INITIAL: UpdateState = {
  status: "idle",
  currentVersion: "",
  version: "",
  notes: "",
  date: "",
  downloaded: 0,
  contentLength: null,
  message: "",
};

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function updateProgressText(state: UpdateState): string {
  if (state.contentLength && state.contentLength > 0) {
    const percent = Math.min(100, Math.round((state.downloaded / state.contentLength) * 100));
    return `${formatBytes(state.downloaded)} / ${formatBytes(state.contentLength)}（${percent}%）`;
  }
  return `已下载 ${formatBytes(state.downloaded)}`;
}

/// 应用内更新控制器：只调用 Tauri updater 插件与 Engine 的存档时钟保存接口，
/// 不持有游戏规则、不缓存推断值；私钥与签名校验完全在原生层完成。
export function useUpdater(enabled: boolean) {
  const [state, setState] = useState<UpdateState>(INITIAL);
  const updateRef = useRef<Update | null>(null);
  const busyRef = useRef(false);

  // Show the real installed app version immediately instead of the old
  // 0.15.2 placeholder before the first successful update check.
  useEffect(() => {
    if (!enabled) return;
    let alive = true;
    void getVersion().then(v => {
      if (alive) setState(prev => ({ ...prev, currentVersion: v }));
    }).catch(() => undefined);
    return () => { alive = false; };
  }, [enabled]);

  const release = useCallback(async () => {
    const pending = updateRef.current;
    updateRef.current = null;
    if (pending) {
      await pending.close().catch(() => undefined);
    }
  }, []);

  const checkForUpdate = useCallback(async () => {
    if (!enabled || busyRef.current) return;
    busyRef.current = true;
    try {
      setState((prev) => ({ ...prev, status: "checking", message: "正在检查更新…" }));
      await release();
      const update = await check({ timeout: 10000 });
      if (!update) {
        setState((prev) => ({
          ...prev,
          status: "up_to_date",
          message: "当前已是最新版本。",
        }));
        return;
      }
      updateRef.current = update;
      setState({
        status: "available",
        currentVersion: update.currentVersion,
        version: update.version,
        notes: update.body ?? "",
        date: update.date ?? "",
        downloaded: 0,
        contentLength: null,
        message: `发现新版本 ${update.version}`,
      });
    } catch (e) {
      setState((prev) => ({
        ...prev,
        status: "error",
        message: `检查更新失败：${String(e)}`,
      }));
    } finally {
      busyRef.current = false;
    }
  }, [enabled, release]);

  const downloadUpdate = useCallback(async () => {
    const update = updateRef.current;
    if (!enabled || !update || busyRef.current) return;
    busyRef.current = true;
    try {
      setState((prev) => ({
        ...prev,
        status: "downloading",
        downloaded: 0,
        contentLength: null,
        message: "正在下载更新包…",
      }));
      await update.download((event) => {
        if (event.event === "Started") {
          const total = event.data.contentLength ?? null;
          setState((prev) => ({ ...prev, contentLength: total }));
        } else if (event.event === "Progress") {
          setState((prev) => ({ ...prev, downloaded: prev.downloaded + event.data.chunkLength }));
        }
      });
      setState((prev) => ({
        ...prev,
        status: "ready",
        message: "更新包下载完成并已通过签名校验，安装前将保存当前会话状态。",
      }));
    } catch (e) {
      setState((prev) => ({
        ...prev,
        status: "error",
        message: `下载更新失败：${String(e)}`,
      }));
    } finally {
      busyRef.current = false;
    }
  }, [enabled]);

  const installUpdate = useCallback(async () => {
    const update = updateRef.current;
    if (!enabled || !update || busyRef.current) return;
    busyRef.current = true;
    try {
      setState((prev) => ({
        ...prev,
        status: "installing",
        message: "正在保存会话状态并安装更新…",
      }));
      // 9.5 同正常关窗：安装/重启前写回免死弹窗剩余倒计时与存档时钟。
      await api.saveRemainingClock();
      const isWindows =
        typeof navigator !== "undefined" && /Windows/i.test(navigator.userAgent);
      await update.install({ restartAfterInstall: isWindows });
      if (!isWindows) {
        await relaunch();
      }
      setState((prev) => ({
        ...prev,
        status: "installed",
        message: "更新已安装，正在重启应用…",
      }));
    } catch (e) {
      setState((prev) => ({
        ...prev,
        status: "error",
        message: `安装更新失败：${String(e)}`,
      }));
    } finally {
      busyRef.current = false;
    }
  }, [enabled]);

  // 启动后延迟检查一次，失败只显示在更新面板，不阻塞 Engine 会话。
  useEffect(() => {
    if (!enabled) return;
    const timer = window.setTimeout(() => void checkForUpdate(), 2000);
    return () => {
      window.clearTimeout(timer);
      void release();
    };
  }, [enabled, checkForUpdate, release]);

  return { state, checkForUpdate, downloadUpdate, installUpdate };
}
