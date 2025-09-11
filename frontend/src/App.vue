<script setup lang="ts">
import { RouterView } from 'vue-router'
</script>

<template>
  <header class="flex justify-between">
    <div class="overflow-hidden">
      <img
        alt="gutefrage"
        class="aspect-square -rotate-90 w-full h-full object-contain max-h-30"
        src="@/assets/fish-spin.gif"
        width="100"
        height="100"
      />
    </div>
    <span>options</span>
  </header>

  <main class="py-4">
    <RouterView />
  </main>

  <footer class="w-full flex justify-center gap-4">
    <RouterLink to="/about" class="text-gray-600">about</RouterLink>
  </footer>
</template>
