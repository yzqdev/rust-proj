<script setup lang="ts">
import { ref, watch } from 'vue';
import Modal from './Modal.vue';
import { api } from '../api';

const props = defineProps<{ text: string }>();
const emit = defineEmits<{ append: [text: string]; close: [] }>();
const op = ref('base64Encode');
const result = ref('');
const appendResult = ref(true);
const ops = [
  { value: 'base64Encode', label: 'Base64 编码' },
  { value: 'base64Decode', label: 'Base64 解码' },
  { value: 'urlEncode', label: 'URL 编码' },
  { value: 'urlDecode', label: 'URL 解码' },
  { value: 'hexEncode', label: 'HEX 编码' },
  { value: 'hexDecode', label: 'HEX 解码' },
  { value: 'md5', label: 'MD5' },
  { value: 'sha1', label: 'SHA1' },
  { value: 'sha256', label: 'SHA256' },
];
const compute = async () => { result.value = await api.processText(props.text, op.value); };
watch(op, compute, { immediate: true });
</script>

<template>
  <Modal title="文本处理" width="480px" @close="emit('close')">
    <template #body>
      <div class="qn-field"><label>处理方式</label>
        <select v-model="op" style="flex:1"><option v-for="o in ops" :key="o.value" :value="o.value">{{ o.label }}</option></select>
      </div>
      <div style="margin:8px 0 4px">结果：</div>
      <textarea :value="result" readonly style="width:100%; height:180px; resize:vertical; font-family:Consolas,monospace; font-size:12px"></textarea>
      <label style="display:block; margin-top:8px"><input type="checkbox" v-model="appendResult" /> 追加到当前页面（不覆盖）</label>
    </template>
    <template #foot>
      <button @click="emit('close')">关闭</button>
      <button class="primary" @click="emit('append', `\r\n--------\r\n${result}\r\n`); emit('close')">应用到页面</button>
    </template>
  </Modal>
</template>
