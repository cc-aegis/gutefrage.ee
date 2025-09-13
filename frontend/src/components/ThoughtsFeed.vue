<script setup lang="ts">
import ThoughtPost from './thought/ThoughtPost.vue'
</script>

<template>
  <div class="flex flex-col gap-8">
    <!-- <ThoughtCard v-for="thought in thoughts" :key="thought.id" :thought="thought" /> -->
    <ThoughtPost />
    <ThoughtPost />
  </div>
</template>
