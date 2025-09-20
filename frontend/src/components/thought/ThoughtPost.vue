<script setup lang="ts">
import VoteButtons from './VoteButtons.vue'
import type { thoughtType } from './types'
import { computed } from 'vue'

const props = defineProps<{
  thought: thoughtType
}>()

// converts a timestamp to a human readable time string such as 'now', '23 m', '2 h'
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

  const formatTime = (unit: { time: number; suffix: string }) =>
    `${Math.floor(diff / unit.time)}${verythinspace}${unit.suffix}`

  if (diff < times[t.MINUTE].time) return 'now'
  if (diff < times[t.HOUR].time) return formatTime(times[t.MINUTE])
  if (diff < times[t.DAY].time) return formatTime(times[t.HOUR])
  if (diff < 5 * times[t.DAY].time) return formatTime(times[t.DAY])

  return timestamp.toLocaleDateString()
}
const created_ago = computed(() => humanReadableTimestamp(props.thought.created_at))
</script>

<template>
  <div class="bg-white border rounded-xl p-4 flex gap-4">
    <div><div class="w-12 h-12 border rounded-full bg-gray-100" /></div>
    <div class="flex flex-col grow flex-wrap">
      <div class="gap-1 flex-row flex text-gray-800">
        <span class="font-semibold text-black">{{ thought.title }}</span>
        <span class="font-bold">&centerdot;</span>
        <span>{{ thought.nickname ?? $t('home.anonymous') }}</span>
        <span class="font-bold">&centerdot;</span>
        <span>{{ created_ago }}</span>
      </div>
      <span>{{ thought.content }}</span>
      <div class="flex justify-between pt-2">
        <VoteButtons :likes="thought.upvotes" :dislikes="thought.downvotes" :postid="thought.id" />
        <!-- <span>placeholder for comment feature</span> -->
      </div>
    </div>
  </div>
</template>
