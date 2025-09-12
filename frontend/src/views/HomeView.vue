<script setup lang="ts">
import { RouterLink } from 'vue-router'
import ThoughtsFeed from '../components/ThoughtsFeed.vue'
</script>

<template>
  <RouterLink to="/draft" class="text-gray-600">new post</RouterLink>
  <ThoughtsFeed />
</template>
