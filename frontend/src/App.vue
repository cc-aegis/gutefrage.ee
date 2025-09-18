<script setup lang="ts">
import { RouterView } from 'vue-router'
import AvatarSettings from '@/components/usermenu/AvatarSettings.vue'
</script>

<template>
  <div id="background" class="absolute top-0 left-0 right-0 h-[49vh]">
    <img
      class="object-cover object-center w-full h-full animate-background-appear"
      src="@/assets/background.webp"
      alt="background"
    />
    <div
      class="top-0 left-0 right-0 bottom-0 absolute bg-gradient-to-b from-white/80 to-[#ececea] backdrop-blur-3xl"
    />
  </div>

  <div class="absolute top-0 left-0 right-0 bottom-0 max-w-3xl m-[0_auto] p-8">
    <header class="flex justify-between">
      <RouterLink class="overflow-hidden" to="/">
        <img
          alt="gutefrage"
          class="aspect-square -rotate-90 w-full h-full object-contain max-h-30"
          src="@/assets/fish-spin.gif"
          width="100"
          height="100"
        />
      </RouterLink>
      <AvatarSettings />
    </header>

    <main class="py-4">
      <RouterView />
    </main>

    <footer class="w-full flex justify-center gap-4">
      <RouterLink to="/about" class="text-gray-600">{{ $t('navigation.about') }}</RouterLink>
    </footer>
  </div>
</template>
