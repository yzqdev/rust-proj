<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { ElMessage } from "element-plus";
import { Download, Link, VideoPlay } from "@element-plus/icons-vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { readText, writeText } from "@tauri-apps/plugin-clipboard-manager";
import { openUrl } from "@tauri-apps/plugin-opener";
import { cancelDownload, downloadVideo, openFolder as openDownloadFolder, parseShare } from "../api";
import {
  appState,
  buildFileName,
  cleanCaption,
  extractTags,
  formatCount,
  loadConfig,
} from "../state";
import type { DownloadProgress, VideoInfo } from "../types";

const emit = defineEmits<{ (e: "open-settings"): void }>();

const input = ref("");
const busy = ref(false);
const video = ref<VideoInfo | null>(null);
const showPlayer = ref(false);
const downloading = ref(false);
const progress = ref(0);
const savedPath = ref("");
let unlisten: UnlistenFn | undefined;

function errText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

onMounted(async () => {
  try {
    if (!appState.loaded) await loadConfig();
  } catch (error) {
    console.error(error);
  }
  unlisten = await listen<DownloadProgress>("download-progress", (event) => {
    progress.value = event.payload.percent;
  });
});

onUnmounted(() => unlisten?.());

async function pasteFromClipboard() {
  try {
    const text = await readText();
    if (text) {
      input.value = text.trim();
      ElMessage.success("已粘贴剪贴板内容");
    } else {
      ElMessage.warning("剪贴板为空");
    }
  } catch (error) {
    ElMessage.error(`读取剪贴板失败：${errText(error)}`);
  }
}

async function parse() {
  const text = input.value.trim();
  if (!text) {
    ElMessage.warning("请粘贴分享链接");
    return;
  }
  if (!text.includes("http")) {
    ElMessage.warning("请输入正确的分享链接");
    return;
  }

  busy.value = true;
  video.value = null;
  showPlayer.value = false;
  savedPath.value = "";
  try {
    video.value = await parseShare(text);
    ElMessage.success("解析成功");
  } catch (error) {
    ElMessage.error(`解析失败：${errText(error)}`);
  } finally {
    busy.value = false;
  }
}

async function download() {
  const current = video.value;
  if (!current) return;

  const folder = appState.config?.downloadPath ?? "";
  if (!folder) {
    ElMessage.warning("请先在设置中配置下载目录");
    return;
  }

  downloading.value = true;
  progress.value = 0;
  savedPath.value = "";
  try {
    savedPath.value = await downloadVideo({
      url: current.videoUrl,
      savePath: folder,
      fileName: buildFileName(current),
      platform: current.platform,
    });
    ElMessage.success("下载完成");
  } catch (error) {
    ElMessage.error(`下载失败：${errText(error)}`);
  } finally {
    downloading.value = false;
  }
}

async function cancel() {
  try {
    await cancelDownload();
  } catch (error) {
    ElMessage.error(`取消失败：${errText(error)}`);
  }
}

async function copyLink() {
  if (!video.value?.videoUrl) return;
  try {
    await writeText(video.value.videoUrl);
    ElMessage.success("链接已复制");
  } catch (error) {
    ElMessage.error(`复制失败：${errText(error)}`);
  }
}

async function openExternal(url: string, label: string) {
  try {
    await openUrl(url);
  } catch (error) {
    ElMessage.error(`打开${label}失败：${errText(error)}`);
  }
}

async function openFolder() {
  const folder = appState.config?.downloadPath;
  if (!folder) return;
  try {
    await openDownloadFolder(folder);
  } catch (error) {
    ElMessage.error(`打开目录失败：${errText(error)}`);
  }
}

const metrics = computed(() => {
  const current = video.value;
  if (!current) return [];
  const items: { glyph: string; value: string; label: string }[] = [];
  if (current.diggCount > 0)
    items.push({ glyph: "♥", value: formatCount(current.diggCount), label: "点赞" });
  if (current.commentCount > 0)
    items.push({ glyph: "◎", value: formatCount(current.commentCount), label: "评论" });
  if (current.collectCount > 0)
    items.push({ glyph: "★", value: formatCount(current.collectCount), label: "收藏" });
  if (current.shareCount > 0)
    items.push({ glyph: "↗", value: formatCount(current.shareCount), label: "分享" });
  return items;
});

const tags = computed(() =>
  video.value ? extractTags(video.value.desc || video.value.title) : [],
);

const caption = computed(() =>
  video.value ? cleanCaption(video.value.desc || video.value.title) : "",
);

const platformLabel = computed(() =>
  video.value?.platform === "douyin" ? "抖音号: " : "快手号: ",
);
</script>

<template>
  <div class="page">
    <section class="hero-card">
      <template v-if="!video">
        <span class="eyebrow">STEP 1 / 解析</span>
        <h1 class="hero-title">粘贴抖音 / 快手链接，一键解析无水印视频</h1>
        <p class="tiny">支持视频 / 图文 / 短链接，解析后可预览并下载</p>
      </template>
      <template v-else>
        <p class="tiny" style="margin: 0">解析链接 · 可继续粘贴新链接</p>
      </template>

      <div class="parse-row">
        <el-input
          v-model="input"
          placeholder="粘贴分享链接，按 Enter 解析"
          clearable
          @keyup.enter="parse"
        />
        <el-button type="primary" :loading="busy" @click="parse">
          {{ busy ? "解析中…" : "解析视频" }}
        </el-button>
      </div>

      <div class="hint-row">
        <el-button text type="primary" @click="pasteFromClipboard">粘贴链接</el-button>
        <span class="tiny">支持抖音 / 快手分享链接</span>
      </div>
    </section>

    <div v-if="!video" class="empty-hint">
      <span>粘贴链接并点击「解析视频」，结果将在这里展示。</span>
    </div>

    <template v-else>
      <div class="section-head">
        <h2>解析结果</h2>
        <span class="badge-success"><span class="badge-dot"></span>已解析</span>
        <span class="tiny" style="margin-left: auto">{{ video.createdTime }}</span>
      </div>

      <div class="result-grid">
        <div class="preview">
          <div class="preview-stage">
            <video
              v-if="showPlayer && video.videoUrl"
              :src="video.videoUrl"
              autoplay
              controls
            ></video>
            <img v-else-if="video.cover" :src="video.cover" alt="视频封面" />
            <div v-else class="empty-hint" style="height: 100%; border: none">
              暂无封面
            </div>

            <span class="preview-tag">封面预览</span>
            <span v-if="video.duration" class="preview-duration">{{ video.duration }}</span>

            <button
              v-if="!showPlayer && video.videoUrl"
              class="play-button"
              title="播放视频"
              @click="showPlayer = true"
            >
              <el-icon :size="26"><VideoPlay /></el-icon>
            </button>
          </div>

          <div class="preview-actions">
            <el-button size="small" @click="openExternal(video.cover, '封面')">封面</el-button>
            <el-button size="small" @click="copyLink">复制链接</el-button>
            <el-button size="small" @click="openExternal(video.videoUrl, '原片')">原片</el-button>
          </div>
        </div>

        <div>
          <div class="author-row">
            <img
              v-if="video.authorAvatar"
              class="author-avatar"
              :src="video.authorAvatar"
              alt="作者头像"
            />
            <div v-else class="avatar-fallback">{{ video.authorName?.slice(0, 1) || "?" }}</div>
            <div>
              <div class="author-name">{{ video.authorName || "未知作者" }}</div>
              <div class="tiny">{{ platformLabel }}{{ video.uniqueId || "—" }}</div>
            </div>
          </div>

          <div class="divider"></div>

          <p class="caption">{{ caption || "暂无文案" }}</p>

          <div v-if="tags.length" class="tag-row" style="margin-top: 10px">
            <span
              v-for="tag in tags"
              :key="tag"
              class="chip"
              :class="{ accent: tag.startsWith('#') }"
            >
              {{ tag }}
            </span>
          </div>

          <div v-if="metrics.length" class="metric-grid" style="margin-top: 14px">
            <div v-for="item in metrics" :key="item.label" class="metric-card">
              <div class="metric-icon">{{ item.glyph }}</div>
              <div class="metric-value">{{ item.value }}</div>
              <div class="metric-label">{{ item.label }}</div>
            </div>
          </div>

          <div class="download-panel">
            <h3>下载视频</h3>
            <div class="tiny">使用当前解析到的无水印地址下载</div>

            <template v-if="downloading">
              <div class="progress-label">下载中 {{ progress.toFixed(0) }}%</div>
              <el-progress :percentage="Math.min(progress, 100)" :show-text="false" />
            </template>

            <div class="download-actions">
              <el-button type="primary" :icon="Download" :loading="downloading" :disabled="downloading" @click="download">
                下载视频
              </el-button>
              <el-button v-if="downloading" @click="cancel">取消</el-button>
              <el-button
                v-if="!video.mp3Url"
                @click="ElMessage.warning('当前平台未提供独立音频地址')"
              >
                仅音频
              </el-button>
              <el-button v-else :icon="Link" @click="openExternal(video.mp3Url, '音频')">
                仅音频
              </el-button>
            </div>

            <div v-if="savedPath" class="status-text">
              ✓ 已保存：{{ savedPath }}
              <el-button text type="primary" size="small" @click="openFolder">打开目录</el-button>
            </div>

            <div class="tiny" style="margin-top: 10px">
              仅供个人学习收藏，请尊重原作者版权。
              <el-button text type="primary" size="small" @click="emit('open-settings')">
                修改下载目录
              </el-button>
            </div>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
