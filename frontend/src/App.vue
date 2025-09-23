<script setup lang="ts">
import { RouterView } from 'vue-router'
import BackgroundTint from '@/components/header/BackgroundTint.vue'
import AppHeader from '@/components/header/AppHeader.vue'
</script>

<template>
  <BackgroundTint />
  <div class="max-w-3xl m-[0_auto] p-8 duration-[10s]">
    <AppHeader />
    <main class="py-4">
      <RouterView />
    </main>
    <footer class="w-full flex justify-center gap-4">
      <RouterLink to="/about" class="text-gray-600">{{ $t('navigation.about') }}</RouterLink>
    </footer>
  </div>
</template>
