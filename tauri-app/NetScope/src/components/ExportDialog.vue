<script setup lang="ts">
import { ref, watch } from 'vue';
import { ElMessage } from 'element-plus';
import { save } from '@tauri-apps/plugin-dialog';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import type { Device } from '@/types';

const props = defineProps<{ devices: Device[]; visible: boolean }>();
const emit = defineEmits<{ (e: 'update:visible', value: boolean): void }>();
const app = useAppStore();
const format = ref('csv');
const selectedFields = ref<string[]>([]);
const fields = ref<Array<{ key: string; label: string }>>([]);
const busy = ref(false);

watch(() => props.visible, async (v) => {
  if (!v || fields.value.length) return;
  try { fields.value = await api.exportFields(); } catch { fields.value = []; }
});

async function doExport() {
  if (!props.devices.length) { ElMessage.warning('没有可导出的设备'); return; }
  busy.value = true;
  try {
    const ext = format.value;
    const path = await save({
      title: '保存扫描结果',
      defaultPath: `netscope-scan.${ext}`,
      filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
    });
    if (!path) return;
    await api.exportDevices(props.devices, format.value, selectedFields.value, path);
    ElMessage.success('导出完成');
    emit('update:visible', false);
  } catch (e) {
    ElMessage.error(app.messageOf(e));
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <el-dialog :model-value="visible" title="导出扫描结果" width="460px" @update:model-value="emit('update:visible', $event)">
    <div class="space-y-4">
      <div>
        <div class="ns-panel-title mb-1.5">文件格式</div>
        <el-radio-group v-model="format">
          <el-radio-button value="csv">CSV</el-radio-button>
          <el-radio-button value="json">JSON</el-radio-button>
          <el-radio-button value="txt">TXT</el-radio-button>
          <el-radio-button value="html">HTML</el-radio-button>
        </el-radio-group>
      </div>
      <div>
        <div class="ns-panel-title mb-1.5">导出字段（留空表示全部 {{ devices.length }} 条记录的所有字段）</div>
        <el-select v-model="selectedFields" multiple collapse-tags collapse-tags-tooltip placeholder="全部字段" class="w-full">
          <el-option v-for="f in fields" :key="f.key" :label="f.label" :value="f.key" />
        </el-select>
      </div>
      <el-alert type="info" :closable="false" show-icon title="导出只包含真实扫描数据；无法获取的字段保持为空。" />
    </div>
    <template #footer>
      <el-button @click="emit('update:visible', false)">取消</el-button>
      <el-button type="primary" :loading="busy" @click="doExport">选择位置并导出</el-button>
    </template>
  </el-dialog>
</template>
