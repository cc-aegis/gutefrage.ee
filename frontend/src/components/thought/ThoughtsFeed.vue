<script setup lang="ts">
import { ref, watch } from 'vue'
import http from '@/services/http'
import type { thoughtType } from './types'
import ThoughtPost from './ThoughtPost.vue'
import SkeletonThought from './SkeletonThought.vue'
import ErrorDialog from '@/components/error/ErrorDialog.vue'
import { state } from '@/services/socket'

const loading = ref(true)
const httpData = ref<null | thoughtType[]>(null)
const error = ref<null | unknown>(null)

type apiResponseType = (Omit<thoughtType, 'created_at'> & { created_at: string })[]

http
  .post('/get_thoughts', {
    jwt: localStorage.getItem('loginToken'),
  })
  .then((res) => {
    loading.value = false
    httpData.value = (res.data as apiResponseType).map((post) => {
      return { ...post, created_at: new Date(post.created_at) }
    })
  })
  .catch((err) => {
    console.error(err)
    loading.value = false
    error.value = error
  })

const filterRemoved = (input: thoughtType[], removed: number[]) => {
  return input.filter((item) => removed.find((it) => it === item.id) === undefined)
}

const data = ref<thoughtType[] | null>(null)
watch([httpData, state.addedPosts, state.removedPosts], ([httpData, added, removed]) => {
  console.log('watching something')
  data.value = [...filterRemoved(added, removed), ...filterRemoved(httpData ?? [], removed)].sort(
    (a, b) => b.created_at.getTime() - a.created_at.getTime(),
  )
})
</script>

<template>
  <div class="flex flex-col gap-8">
    <template v-if="loading">
      <SkeletonThought />
      <SkeletonThought />
    </template>
    <template v-else-if="data">
      <ThoughtPost v-for="thought in data" :key="thought.id" :thought="thought" />
    </template>
    <ErrorDialog v-else :error-code="error ? 'internal-server-error' : 'unknown-error'" />
  </div>
</template>
