<script setup lang="ts">
import { RouterView } from 'vue-router'
</script>

<template>
  <header class="flex justify-between">
    <img alt="Vue logo" class="logo" src="@/assets/logo.svg" width="125" height="125" />
    <span>vertikal rotierender fisch</span>
    <span>options</span>
  </header>

  <main class="py-4">
    <RouterView />
  </main>

  <footer class="w-full flex justify-center gap-4">
    <RouterLink to="/about" class="text-gray-600">about</RouterLink>
  </footer>
</template>
