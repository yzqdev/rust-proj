<script setup lang="ts">
import { computed, ref } from 'vue';
import Modal from './Modal.vue';
import type { RecycleItem } from '../types';

const props = defineProps<{ items: RecycleItem[] }>();
const emit = defineEmits<{ restore: [item: RecycleItem]; purge: [id: string]; close: [] }>();
const selectedId = ref<string | null>(null);
const selected = computed(() => props.items.find(i => i.id === selectedId.value));
</script>

<template>
  <Modal title="回收站" width="680px" @close="emit('close')">
    <template #body>
      <div style="display:flex; height:320px; gap:12px">
        <div style="width:240px; overflow:auto; border:1px solid var(--border)">
          <div v-if="!items.length" style="padding:16px; color:var(--muted)">回收站为空</div>
          <div v-for="item in items" :key="item.id" @click="selectedId = item.id"
               :style="{ padding:'6px 10px', cursor:'pointer', borderBottom:'1px solid var(--border)', background: selectedId===item.id ? '#e6f2f0' : '' }">
            {{ item.title }} <span style="color:var(--muted); font-size:11px">{{ item.deletedAt.slice(0,16) }}</span>
          </div>
        </div>
        <div style="flex:1; overflow:auto; border:1px solid var(--border); padding:8px">
          <template v-if="selected">
            <div style="font-weight:600; margin-bottom:6px">{{ selected.title }}</div>
            <pre style="white-space:pre-wrap; font-family:Consolas,monospace; font-size:12px; margin:0">{{ selected.content }}</pre>
          </template>
          <div v-else style="color:var(--muted)">选择一项查看内容</div>
        </div>
      </div>
    </template>
    <template #foot>
      <button @click="emit('close')">关闭</button>
      <button :disabled="!selected" @click="selected && emit('purge', selected.id)">彻底删除</button>
      <button class="primary" :disabled="!selected" @click="selected && emit('restore', selected)">恢复选中项</button>
    </template>
  </Modal>
</template>
