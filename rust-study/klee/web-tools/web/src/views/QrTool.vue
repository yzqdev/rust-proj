<script setup lang="ts">
import { onMounted, reactive, toRefs } from "vue";
import { ElMessage, type UploadFile } from "element-plus";
import { decodeQrFile, loadQrTools, makeQrPngBase64, makeQrSvg } from "@/adapters/qr";

const state = reactive({
  wasmReady: false,
  initError: "",
  text: "https://example.com/hello",
  level: "M",
  sizePx: 240,
  svg: "",
  pngBase64: "",
  decoded: [] as string[],
  generating: false,
  decoding: false,
});
const { wasmReady, initError, text, level, sizePx, svg, pngBase64, decoded, generating, decoding } =
  toRefs(state);

onMounted(async () => {
  try {
    await loadQrTools();
    state.wasmReady = true;
  } catch (err) {
    state.initError = `WASM 初始化失败: ${String(err)}`;
  }
});

async function generate() {
  state.decoded = [];
  state.generating = true;
  try {
    state.svg = await makeQrSvg(state.text, state.level);
    state.pngBase64 = await makeQrPngBase64(state.text, state.level, state.sizePx);
    ElMessage.success("生成完成（左：SVG，右：PNG，可直接右键另存）");
  } catch (err) {
    state.svg = "";
    state.pngBase64 = "";
    ElMessage.error(String(err));
  } finally {
    state.generating = false;
  }
}

async function onFileChange(file: UploadFile) {
  if (!file.raw) return;
  state.decoded = [];
  state.decoding = true;
  try {
    state.decoded = await decodeQrFile(file.raw);
    ElMessage.success(`识别完成，共 ${state.decoded.length} 个二维码`);
  } catch (err) {
    ElMessage.error(String(err));
  } finally {
    state.decoding = false;
  }
}
</script>

<template>
  <section>
    <el-alert
      v-if="initError"
      :title="initError"
      type="error"
      show-icon
      :closable="false"
      class="mb-4"
    />
    <el-tag v-else-if="wasmReady" type="success" effect="plain">
      WASM 已就绪（qrcode 生成 + rqrr 识别，全部在浏览器本地运行）
    </el-tag>
    <el-tag v-else type="info" effect="plain">WASM 加载中…</el-tag>

    <el-card shadow="never" class="mt-4" v-loading="generating">
      <template #header>生成</template>
      <div class="mb-4 flex flex-wrap items-center gap-4">
        <span class="flex items-center gap-2">
          内容
          <el-input v-model="text" class="w-72" />
        </span>
        <span class="flex items-center gap-2">
          纠错等级
          <el-select v-model="level" class="w-44">
            <el-option value="L" label="L（约 7% 容错）" />
            <el-option value="M" label="M（约 15% 容错）" />
            <el-option value="Q" label="Q（约 25% 容错）" />
            <el-option value="H" label="H（约 30% 容错）" />
          </el-select>
        </span>
        <span class="flex items-center gap-2">
          PNG 边长
          <el-input-number v-model="sizePx" :min="64" :max="1024" :step="16" />
        </span>
        <el-button type="primary" :disabled="!wasmReady || !text" @click="generate">生成</el-button>
      </div>
      <div v-if="svg && pngBase64" class="flex flex-wrap items-center gap-6">
        <div class="svg-box" v-html="svg"></div>
        <el-image
          :src="`data:image/png;base64,${pngBase64}`"
          alt="QR PNG"
          class="w-60"
          fit="contain"
        />
      </div>
      <el-empty v-else description="输入内容后点击“生成”预览二维码" :image-size="80" />
    </el-card>

    <el-card shadow="never" class="mt-4" v-loading="decoding">
      <template #header>识别（图片本地解码，不上传）</template>
      <el-upload
        :auto-upload="false"
        :show-file-list="false"
        accept="image/png,image/jpeg,image/bmp,image/gif"
        :on-change="onFileChange"
        :disabled="!wasmReady"
      >
        <el-button type="primary" :disabled="!wasmReady">选择图片</el-button>
        <template #tip>
          <div class="el-upload__tip">支持 PNG / JPEG / BMP / GIF，解码全部在本地完成</div>
        </template>
      </el-upload>
      <el-empty
        v-if="!decoding && decoded.length === 0"
        description="尚未识别出内容"
        :image-size="80"
      />
      <ul v-else-if="decoded.length" class="mt-2 list-disc pl-6">
        <li v-for="(item, i) in decoded" :key="i" class="decoded">{{ item }}</li>
      </ul>
    </el-card>
  </section>
</template>
