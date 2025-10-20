<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import TooltipWrapper from '../ui/TooltipWrapper.vue'
import VoteButtons from './VoteButtons.vue'
import type { thoughtType } from './types'
import { computed, ref, watch } from 'vue'
import ThoughtImages from './ThoughtImages.vue'
import { state } from '@/services/socket'
import ThoughtDropdown from './ThoughtDropdown.vue'

const { t: trans } = useI18n()

const props = defineProps<{
  thought: thoughtType
}>()

// if we have updated likes trough the websocket connection,
// use that as the source of truth instead of the fetched thought
// const likeOverride = computed(() => state.likeMap.get(props.thought.id))
const likeOverride = ref(state.likeMap.get(props.thought.id) ?? [])
watch(state.likeMap, (newLikeMap) => {
  likeOverride.value = newLikeMap.get(props.thought.id) ?? []
})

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

  if (diff < times[t.MINUTE].time) return trans('home.thought.time.now')
  if (diff < times[t.HOUR].time) return formatTime(times[t.MINUTE])
  if (diff < times[t.DAY].time) return formatTime(times[t.HOUR])
  if (diff < 5 * times[t.DAY].time) return formatTime(times[t.DAY])

  return timestamp.toLocaleDateString()
}
const created_ago = computed(() => humanReadableTimestamp(props.thought.created_at))
const poster = computed(() => props.thought.user?.name ?? trans('home.thought.anonymous'))
</script>

<template>
  <div class="bg-card border rounded-xl p-4 flex gap-4">
    <div><div class="w-12 h-12 border rounded-full bg-background" /></div>
    <div class="flex flex-col grow">
      <div class="text-muted-foreground space-x-1 wrap-anywhere">
        <span class="font-semibold text-foreground">{{ thought.title }}</span>
        <span class="font-bold">&centerdot;</span>
        <TooltipWrapper :tooltip="$t('home.thought.nickname.label') + ' ' + poster">
          <span>{{ poster }}</span>
        </TooltipWrapper>
        <span class="font-bold">&centerdot;</span>
        <TooltipWrapper :tooltip="props.thought.created_at.toLocaleString()">
          <span>{{ created_ago }}</span>
        </TooltipWrapper>
        <span
          v-if="props.thought.is_private"
          class="bg-orange-600 font-semibold ml-1 text-white py-0.5 px-1 rounded"
          >Hidden</span
        >
      </div>
      <span class="ml-auto h-8 -mt-8" v-if="props.thought.owned">
        <ThoughtDropdown :thought="props.thought" />
      </span>
      <p v-if="thought.content.trim() !== ''" class="wrap-anywhere pb-2">{{ thought.content }}</p>
      <ThoughtImages :media_urls="thought.media_ids" />
      <div class="flex justify-between pt-2">
        <VoteButtons
          :likes="likeOverride?.[0] ?? thought.upvotes"
          :dislikes="likeOverride?.[1] ?? thought.downvotes"
          :postid="thought.id"
          :like-state="thought.vote_state"
        />
        <!-- <span>placeholder for comment feature</span> -->
      </div>
    </div>
  </div>
</template>
