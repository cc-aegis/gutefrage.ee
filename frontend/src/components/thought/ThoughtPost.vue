<script setup lang="ts">
import VoteButtons from './VoteButtons.vue'
</script>

<template>
  <div class="bg-white border rounded-xl p-4 flex gap-4">
    <div><div class="w-12 h-12 border rounded-full bg-gray-100" /></div>
    <div class="flex flex-col grow">
      <div>
        <span class="font-semibold">Username</span>
        <span class="pl-2 text-gray-800">2&VeryThinSpace;m</span>
      </div>
      <span>Lorem ipsum dolor sit amet consectetur adipisicing elit. Sequi, dolores.</span>
      <div class="flex justify-between pt-2">
        <VoteButtons />
        <span>comment</span>
      </div>
    </div>
  </div>
</template>
