<script setup lang="ts">
import Modal from './Modal.vue';
import type { NotePage } from '../types';

defineProps<{ pages: NotePage[] }>();
const emit = defineEmits<{ pick: [page: NotePage]; close: [] }>();
</script>

<template>
  <Modal title="页面列表 (Alt+D)" width="420px" @close="emit('close')">
    <template #body>
      <div style="max-height:420px; overflow:auto">
        <div v-for="(p, i) in pages" :key="p.id" @dblclick="emit('pick', p)"
             style="padding:6px 10px; border-bottom:1px solid var(--border); cursor:pointer">
          <span style="color:var(--muted); display:inline-block; width:28px">{{ i + 1 }}</span>{{ (p.pinned ? '★ ' : '') + (p.readOnly ? '🔒 ' : '') + p.title }}
        </div>
      </div>
    </template>
    <template #foot><button @click="emit('close')">关闭</button></template>
  </Modal>
</template>
