<script setup lang="ts">
import TitleBar from '../components/layout/TitleBar.vue'
import SideNav from '../components/layout/SideNav.vue'
</script>

<template>
  <div class="flex h-full flex-col bg-[var(--app-bg)]">
    <TitleBar />
    <div class="flex min-h-0 flex-1">
      <SideNav />
      <main class="min-w-0 flex-1 overflow-auto p-5">
        <router-view />
      </main>
    </div>
  </div>
</template>
