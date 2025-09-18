<script setup lang="ts">
import { ThumbsUp, ThumbsDown } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { computed, ref, watch } from 'vue'
import http from '../../services/http'

const props = defineProps<{
  postid: number
  likes: number
  dislikes: number
}>()

const disableVoting = ref(false) // this is used to block unvoting, as it is currently not supported
const score = computed(() => props.likes - props.dislikes)

const likeState = ref<'upvote' | 'downvote' | null>(null)
const ownScoreEffect = computed(() =>
  likeState.value === 'upvote' ? 1 : likeState.value === 'downvote' ? -1 : 0,
)

watch(likeState, async (newLikeState, oldLikeState) => {
  if (newLikeState === null) {
    console.warn('not functional')
    return
  }

  http
    .patch('vote', {
      id: props.postid,
      type: newLikeState,
    })
    .then(() => (disableVoting.value = true))
    .catch(() => {
      // undo optimistic update
      likeState.value = oldLikeState
    })
})
</script>

<template>
  <div class="flex space-x-4 items-center">
    <Button
      @click="likeState = likeState === 'upvote' ? null : 'upvote'"
      variant="ghost"
      size="icon"
      class="rounded-l-2xl focus-visible:ring-orange-200"
      :disabled="disableVoting"
    >
      <ThumbsUp
        :data-pressed="likeState === 'upvote'"
        class="size-6 fill-white data-[pressed=true]:fill-orange-200"
      />
    </Button>
    <span class="text-gray-800 font-medium">{{ score + ownScoreEffect }}</span>
    <Button
      @click="likeState = likeState === 'downvote' ? null : 'downvote'"
      variant="ghost"
      size="icon"
      class="rounded-r-2xl focus-visible:ring-purple-200"
      :disabled="disableVoting"
    >
      <ThumbsDown
        :data-pressed="likeState === 'downvote'"
        class="size-6 fill-white data-[pressed=true]:fill-purple-200"
      />
    </Button>
  </div>
</template>
