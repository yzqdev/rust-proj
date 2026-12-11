<script setup lang="ts">
import { ref } from 'vue';
import Modal from './Modal.vue';
import type { AppSettings } from '../types';

const props = defineProps<{ settings: AppSettings }>();
const emit = defineEmits<{ save: [s: AppSettings]; close: [] }>();
const form = ref<AppSettings>({ ...props.settings, tabShortcuts: { ...props.settings.tabShortcuts } });
</script>

<template>
  <Modal title="设置" width="480px" @close="emit('close')">
    <template #body>
      <div class="qn-field"><label>显示行号</label><input type="checkbox" v-model="form.showLineNumbers" /></div>
      <div class="qn-field"><label>自动换行</label><input type="checkbox" v-model="form.wordWrap" /></div>
      <div class="qn-field"><label>窗口透明度</label><input type="number" min="0.2" max="1" step="0.1" v-model.number="form.opacity" /></div>
      <div class="qn-field"><label>字体名称</label><input type="text" v-model="form.fontName" /></div>
      <div class="qn-field"><label>字号</label><input type="number" min="6" max="72" v-model.number="form.fontSize" /></div>
      <div class="qn-field"><label>标签栏位置</label><select v-model="form.tabPosition"><option value="Top">上方</option><option value="Left">左侧</option></select></div>
      <div class="qn-field"><label>提醒提前分钟</label><input type="number" min="1" v-model.number="form.reminderMinutes" /></div>
      <div class="qn-field"><label>开机自启动</label><input type="checkbox" v-model="form.startWithWindows" /></div>
      <div class="qn-field"><label>剪贴板收集</label><input type="checkbox" v-model="form.clipboardCollect" /></div>
      <div class="qn-field"><label>便捷复制</label><input type="checkbox" v-model="form.quickCopy" /></div>
      <div class="qn-field"><label>触发角</label><input type="checkbox" v-model="form.triggerCorner" /></div>
      <div class="qn-field"><label>触发角位置</label><select v-model="form.triggerCornerPosition"><option>左上</option><option>右上</option><option>左下</option><option>右下</option></select></div>
      <div class="qn-field"><label>触发角灵敏度</label><input type="number" min="4" max="40" v-model.number="form.triggerCornerSensitivity" /></div>
    </template>
    <template #foot>
      <button @click="emit('close')">取消</button>
      <button class="primary" @click="emit('save', form)">保存</button>
    </template>
  </Modal>
</template>
