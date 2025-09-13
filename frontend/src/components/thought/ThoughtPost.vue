<script setup lang="ts">
import VoteButtons from './VoteButtons.vue'
import type { thoughtType } from './types'

defineProps<{
  thought: thoughtType
}>()
</script>

<template>
  <div class="bg-white border rounded-xl p-4 flex gap-4">
    <div><div class="w-12 h-12 border rounded-full bg-gray-100" /></div>
    <div class="flex flex-col grow">
      <div>
        <span class="font-semibold">{{ thought.nickname ?? 'Anonymous' }}</span>
        <span class="pl-2 text-gray-800">2&VeryThinSpace;m</span>
      </div>
      <span>{{ thought.content }}</span>
      <div class="flex justify-between pt-2">
        <VoteButtons :likes="thought.upvotes" :dislikes="thought.downvotes" :postid="thought.id" />
        <span>comment</span>
      </div>
    </div>
  </div>
</template>
