<script setup lang="ts">
import VoteButtons from './VoteButtons.vue'
import type { thoughtType } from './types'
import { computed } from 'vue'

const props = defineProps<{
  thought: thoughtType
}>()

function humanReadableTimestamp(timestamp: Date): string {
  const now = Date.now()
  const diff = now - timestamp.getTime()

  enum t {
    MINUTE,
    HOUR,
    DAY,
  }
  const times = {
    [t.MINUTE]: { time: 60 * 1000, suffix: 'm' },
    [t.HOUR]: { time: 60 * 60 * 1000, suffix: 'h' },
    [t.DAY]: { time: 24 * 60 * 60 * 1000, suffix: 'd' },
  }
  const verythinspace = String.fromCharCode(0x200a)

  console.log(new Date())
  console.log(timestamp)
  console.log(diff / times[t.MINUTE].time)

  if (diff < times[t.MINUTE].time) return 'now'
  if (diff < times[t.HOUR].time)
    return `${Math.floor(diff / times[t.MINUTE].time)}${verythinspace}${times[t.MINUTE].suffix}`
  if (diff < times[t.DAY].time)
    return `${Math.floor(diff / times[t.HOUR].time)}${verythinspace}${times[t.HOUR].suffix}`
  if (diff < 5 * times[t.DAY].time)
    return `${Math.floor(diff / times[t.DAY].time)}${verythinspace}${times[t.DAY].suffix}`
  return timestamp.toLocaleDateString()
}
const created_ago = computed(() => humanReadableTimestamp(props.thought.created_at))
</script>

<template>
  <div class="bg-white border rounded-xl p-4 flex gap-4">
    <div><div class="w-12 h-12 border rounded-full bg-gray-100" /></div>
    <div class="flex flex-col grow">
      <div>
        <span class="font-semibold">{{ thought.nickname ?? 'Anonymous' }}</span>
        <span class="pl-2 text-gray-800">{{ created_ago }}</span>
      </div>
      <span>{{ thought.content }}</span>
      <div class="flex justify-between pt-2">
        <VoteButtons :likes="thought.upvotes" :dislikes="thought.downvotes" :postid="thought.id" />
        <span>comment</span>
      </div>
    </div>
  </div>
</template>
