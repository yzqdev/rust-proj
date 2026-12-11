<script setup lang="ts">
import { ref, nextTick, onMounted } from 'vue';
import Modal from './Modal.vue';

const props = defineProps<{ title: string; value?: string; placeholder?: string }>();
const emit = defineEmits<{ ok: [value: string]; close: [] }>();
const text = ref(props.value ?? '');
const input = ref<HTMLInputElement | null>(null);
onMounted(() => nextTick(() => { input.value?.focus(); input.value?.select(); }));
</script>

<template>
  <Modal :title="title" @close="emit('close')">
    <template #body>
      <input ref="input" type="text" v-model="text" :placeholder="placeholder" style="width:100%"
             @keydown.enter="emit('ok', text.trim())" @keydown.esc="emit('close')" />
    </template>
    <template #foot>
      <button @click="emit('close')">取消</button>
      <button class="primary" @click="emit('ok', text.trim())">确定</button>
    </template>
  </Modal>
</template>
