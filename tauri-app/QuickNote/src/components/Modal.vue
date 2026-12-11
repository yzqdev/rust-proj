<script setup lang="ts">
defineProps<{ title: string; width?: string }>();
defineEmits<{ close: [] }>();
</script>

<template>
  <div class="qn-modal-mask" @mousedown.self="$emit('close')">
    <div class="qn-modal" :style="{ width: width || '380px' }">
      <div class="qn-modal-head">{{ title }}</div>
      <div class="qn-modal-body"><slot name="body" /></div>
      <div class="qn-modal-foot"><slot name="foot" /></div>
    </div>
  </div>
</template>
