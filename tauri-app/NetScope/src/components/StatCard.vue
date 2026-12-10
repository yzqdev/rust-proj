<script setup lang="ts">
defineProps<{
  label: string;
  value: string | number;
  hint?: string;
  tone?: 'default' | 'success' | 'warning' | 'danger';
}>();
</script>

<template>
  <div class="ns-card flex min-w-0 flex-col justify-between px-3.5 py-3">
    <div class="ns-panel-title truncate">{{ label }}</div>
    <div class="mt-1.5 flex items-baseline gap-1.5">
      <span class="mono text-[22px] font-semibold leading-none" :class="{
        'text-[var(--ns-success)]': tone === 'success',
        'text-[var(--ns-warning)]': tone === 'warning',
        'text-[var(--ns-danger)]': tone === 'danger',
      }">{{ value }}</span>
    </div>
    <div v-if="hint" class="mt-1 truncate text-[11px] ns-muted">{{ hint }}</div>
  </div>
</template>
