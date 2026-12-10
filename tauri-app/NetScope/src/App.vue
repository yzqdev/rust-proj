<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useAppStore } from '@/stores/app';
import { useScanStore } from '@/stores/scan';

const app = useAppStore();
const scan = useScanStore();

const onThemeChange = () => {
  if (app.settings.theme === 'system') app.applyTheme();
};

onMounted(async () => {
  await app.initialize();
  await scan.ensureEvents();
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', onThemeChange);
});

onUnmounted(() => {
  window.matchMedia('(prefers-color-scheme: dark)').removeEventListener('change', onThemeChange);
  scan.detachEvents();
});
</script>

<template>
  <AppLayout>
    <RouterView v-slot="{ Component }">
      <Transition name="fade" mode="out-in">
        <component :is="Component" />
      </Transition>
    </RouterView>
  </AppLayout>
</template>
