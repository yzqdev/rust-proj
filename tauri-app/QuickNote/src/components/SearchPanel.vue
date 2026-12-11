<script setup lang="ts">
import { ref, onMounted, nextTick } from 'vue';
import Modal from './Modal.vue';
import type { SearchHit } from '../types';

const props = defineProps<{ term: string; hits: SearchHit[] }>();
const emit = defineEmits<{ 'update:term': [v: string]; jump: [hit: SearchHit]; close: [] }>();
const input = ref<HTMLInputElement | null>(null);
onMounted(() => nextTick(() => input.value?.focus()));
</script>

<template>
  <Modal title="全局搜索" width="620px" @close="emit('close')">
    <template #body>
      <input ref="input" :value="term" type="text" placeholder="输入搜索词"
             style="width:100%" @input="emit('update:term', ($event.target as HTMLInputElement).value)" />
      <div style="margin-top:10px; max-height:340px; overflow:auto; border:1px solid var(--border)">
        <div v-if="!term.trim()" style="padding:16px; color:var(--muted)">输入关键词搜索全部页面</div>
        <div v-else-if="!hits.length" style="padding:16px; color:var(--muted)">未找到匹配项</div>
        <div v-for="(h, i) in hits" :key="i" @dblclick="emit('jump', h)"
             style="padding:6px 10px; border-bottom:1px solid var(--border); cursor:pointer">
          <div style="font-weight:600">{{ h.pageTitle }} <span style="color:var(--muted); font-weight:normal">第 {{ h.line }} 行</span></div>
          <div style="color:var(--muted); font-family:Consolas,monospace; font-size:12px">{{ h.snippet }}</div>
        </div>
      </div>
    </template>
    <template #foot><button @click="emit('close')">关闭</button></template>
  </Modal>
</template>
