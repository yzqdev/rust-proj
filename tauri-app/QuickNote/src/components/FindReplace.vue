<script setup lang="ts">
import { ref, nextTick, onMounted } from 'vue';
import Modal from './Modal.vue';

const emit = defineEmits<{
  find: [term: string, backward: boolean, matchCase: boolean];
  replace: [term: string, replacement: string, all: boolean, matchCase: boolean];
  close: [];
}>();
const term = ref('');
const replacement = ref('');
const matchCase = ref(false);
const backward = ref(false);
const replaceMode = ref(false);
const termInput = ref<HTMLInputElement | null>(null);
onMounted(() => nextTick(() => termInput.value?.focus()));
</script>

<template>
  <Modal title="查找 / 替换" width="420px" @close="emit('close')">
    <template #body>
      <div class="qn-field"><label>查找</label><input ref="termInput" type="text" v-model="term" style="flex:1" @keydown.enter="emit('find', term, backward, matchCase)" /></div>
      <div v-if="replaceMode" class="qn-field"><label>替换为</label><input type="text" v-model="replacement" style="flex:1" /></div>
      <div style="display:flex; gap:16px; margin-top:12px">
        <label><input type="checkbox" v-model="matchCase" /> 区分大小写</label>
        <label><input type="checkbox" v-model="backward" /> 向上搜索</label>
        <label><input type="checkbox" v-model="replaceMode" /> 替换模式</label>
      </div>
    </template>
    <template #foot>
      <button @click="emit('close')">关闭</button>
      <template v-if="replaceMode">
        <button @click="emit('replace', term, replacement, false, matchCase)">替换</button>
        <button class="primary" @click="emit('replace', term, replacement, true, matchCase)">全部替换</button>
      </template>
      <button v-else class="primary" @click="emit('find', term, backward, matchCase)">查找</button>
    </template>
  </Modal>
</template>
