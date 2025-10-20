<script setup lang="ts">
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { EllipsisIcon } from 'lucide-vue-next'
import type { thoughtType } from './types'
import http from '@/services/http'
import { ref } from 'vue'
import { addPostById } from '../../services/socket'

const loading = ref(false)
const changeVisibility = (target: 'private' | 'public') => {
  loading.value = true
  http
    .patch('/change_thought_visibility', {
      post_id: props.thought.id,
      target_visibility: target,
    })
    .then(() => {
      loading.value = false

      if (target === 'private') {
        // backend will have sent us a ws message to remove the post
        // re-add it
        addPostById(props.thought.id)
      }
    })
    .catch((err) => {
      console.error(err)
      loading.value = false
    })
}

const props = defineProps<{
  thought: thoughtType
}>()
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <Button variant="ghost" class="rounded-full p-0"><EllipsisIcon class="size-4" /></Button>
    </DropdownMenuTrigger>
    <DropdownMenuContent class="w-56">
      <DropdownMenuItem v-if="props.thought.is_private" as-child class="w-full">
        <Button @click="changeVisibility('public')">Make public</Button>
      </DropdownMenuItem>
      <DropdownMenuItem v-else as-child class="w-full">
        <Button @click="changeVisibility('private')">Make private</Button>
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
