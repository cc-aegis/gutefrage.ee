<script setup lang="ts">
import { ref } from 'vue'
import http from '@/services/http'
import type { thoughtType } from './types'
import ThoughtPost from './ThoughtPost.vue'
import SkeletonThought from './SkeletonThought.vue'
import ErrorDialog from '@/components/error/ErrorDialog.vue'

const loading = ref(true)
const data = ref<null | thoughtType[]>(null)
const error = ref<null | unknown>(null)

type apiResponseType = (Omit<thoughtType, 'created_at'> & { created_at: string })[]

http
  .get('/thoughts')
  .then((res) => {
    loading.value = false
    data.value = (res.data as apiResponseType).map((post) => {
      return { ...post, created_at: new Date(post.created_at) }
    })
  })
  .catch((err) => {
    console.error(err)
    loading.value = false
    error.value = error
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
