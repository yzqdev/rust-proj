<script setup lang="ts">
import { onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useAppStore } from './stores/app'
import NotificationHost from './components/common/NotificationHost.vue'
import WaitOverlay from './components/common/WaitOverlay.vue'

const appStore = useAppStore()
const router = useRouter()

onMounted(async () => {
  await appStore.init()
  if (appStore.isFirstRun && router.currentRoute.value.path !== '/onboarding') {
    await router.replace('/onboarding')
  }
})
</script>

<template>
  <router-view />
  <NotificationHost />
  <WaitOverlay />
</template>
