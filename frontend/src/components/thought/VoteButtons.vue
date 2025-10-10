<script setup lang="ts">
import { ThumbsUp, ThumbsDown } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { computed, ref, watch } from 'vue'
import http from '../../services/http'
import { state } from '@/services/socket'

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
  <div class="flex space-x-4 items-center text-background">
    <Button
      @click="likeState = likeState === 'upvote' ? null : 'upvote'"
      variant="ghost"
      size="icon"
      class="group rounded-l-2xl focus-visible:ring-orange-400 data-[pressed=true]:bg-orange-100 dark:data-[pressed=true]:bg-orange-950/50"
      :disabled="disableVoting"
      :data-pressed="likeState === 'upvote'"
    >
      <ThumbsUp
        class="size-6 fill-card stroke-orange-400 group-data-[pressed=true]:fill-orange-400 group-data-[pressed=true]:stroke-orange-400"
      />
    </Button>
    <span class="font-medium text-secondary-foreground">{{ score + ownScoreEffect }}</span>
    <Button
      @click="likeState = likeState === 'downvote' ? null : 'downvote'"
      variant="ghost"
      size="icon"
      class="group rounded-r-2xl focus-visible:ring-purple-400 data-[pressed=true]:bg-purple-200 dark:data-[pressed=true]:bg-purple-950/50"
      :disabled="disableVoting"
      :data-pressed="likeState === 'downvote'"
    >
      <ThumbsDown
        class="size-6 fill-card stroke-purple-400 group-data-[pressed=true]:fill-purple-400 group-data-[pressed=true]:stroke-purple-400"
      />
    </Button>
    <span
      >websocket conntected: {{ state.connected }}, likes from ws:
      {{ state.likeMap.get(props.postid) }}</span
    >
  </div>
</template>
