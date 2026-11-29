import { reactive } from "vue";
import { getConfig } from "./api";
import type { AppConfig } from "./types";

export const appState = reactive<{ config: AppConfig | null; loaded: boolean }>({
  config: null,
  loaded: false,
});

export async function loadConfig(force = false): Promise<AppConfig> {
  if (!appState.loaded || force) {
    appState.config = await getConfig();
    appState.loaded = true;
  }
  return appState.config as AppConfig;
}

/** 数值格式化：26235 → 2.6w；3908 → 3,908。 */
export function formatCount(raw: number | null | undefined): string {
  if (raw === null || raw === undefined || Number.isNaN(raw)) return "—";
  if (raw >= 10000) {
    const value = raw / 10000;
    return `${value >= 10 ? value.toFixed(0) : value.toFixed(1)}w`;
  }
  return raw.toLocaleString("zh-CN");
}

/** 从文案中拆出 #话题 / @用户 标签。 */
export function extractTags(desc: string | null | undefined): string[] {
  if (!desc) return [];
  const matches = desc.match(/[#@][^\s#@]+/g) ?? [];
  return matches.slice(0, 8);
}

/** 清洗抖音文案：去 emoji、去噪音行、压缩空行。 */
export function cleanCaption(raw: string | null | undefined): string {
  if (!raw) return "";
  const emoji = /[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}\u{FE0F}\u{200D}]/gu;
  const lines = raw
    .split("\n")
    .map((line) => line.replace(emoji, "").trim())
    .filter(
      (line) =>
        line.length > 1 &&
        !line.includes("抖音号") &&
        !line.includes("备注") &&
        !line.startsWith("ID:"),
    );
  return Array.from(new Set(lines)).join("\n").trim();
}

/** 生成与原项目一致的下载文件名，并替换 Windows 非法字符。 */
export function buildFileName(video: {
  authorName: string;
  uniqueId: string;
  shareId: string;
  desc: string;
}): string {
  const raw = `#${video.authorName}#${video.uniqueId}#${video.shareId}# ${video.desc}`;
  const truncated = raw.length > 200 ? raw.slice(0, 200) : raw;
  return `${truncated.replace(/[<>:"/\\|?*\u0000-\u001F]/g, "#")}.mp4`;
}
