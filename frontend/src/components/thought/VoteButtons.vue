<script setup lang="ts">
import { ThumbsUp, ThumbsDown } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { ref } from 'vue'

const likeState = ref<string | null>('liked')
</script>

<template>
  <div class="flex space-x-4 items-center">
    <Button
      @click="likeState = likeState === 'liked' ? null : 'liked'"
      variant="ghost"
      size="icon"
      class="rounded-l-2xl focus-visible:ring-orange-200"
    >
      <ThumbsUp
        :data-pressed="likeState === 'liked'"
        class="size-6 fill-white data-[pressed=true]:fill-orange-200"
      />
    </Button>
    <span class="text-gray-800 font-medium">12</span>
    <Button
      @click="likeState = likeState === 'disliked' ? null : 'disliked'"
      variant="ghost"
      size="icon"
      class="rounded-r-2xl focus-visible:ring-purple-200"
    >
      <ThumbsDown
        :data-pressed="likeState === 'disliked'"
        class="size-6 fill-white data-[pressed=true]:fill-purple-200"
      />
    </Button>
  </div>
</template>
