import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, VideoInfo } from "./types";

/** 把 Rust 侧抛出的字符串 / 结构化错误统一成 Error。 */
function normalize(error: unknown): never {
  if (error instanceof Error) throw error;
  if (typeof error === "string") throw new Error(error);
  throw new Error(JSON.stringify(error));
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    return normalize(error);
  }
}

export const parseShare = (input: string) => call<VideoInfo>("parse_share", { input });

export const downloadVideo = (params: {
  url: string;
  savePath: string;
  fileName: string;
  platform: string;
}) =>
  call<string>("download_video", {
    url: params.url,
    savePath: params.savePath,
    fileName: params.fileName,
    platform: params.platform,
  });

export const cancelDownload = () => call<void>("cancel_download");

export const getConfig = () => call<AppConfig>("get_config");

export const saveConfig = (config: AppConfig) => call<AppConfig>("save_config", { config });

export const setAlwaysOnTop = (enabled: boolean) =>
  call<void>("set_always_on_top", { enabled });

export const openFolder = (path: string) => call<void>("open_folder", { path });
