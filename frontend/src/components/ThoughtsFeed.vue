<script setup lang="ts">
import { ref } from 'vue'
import http from '../services/http'
import ThoughtPost from './thought/ThoughtPost.vue'
import type { thoughtType } from './thought/types'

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
      <span>loading...</span>
    </template>
    <template v-else-if="data">
      <ThoughtPost v-for="thought in data" :key="thought.id" :thought="thought" />
    </template>
    <template v-else-if="error">
      <span>error</span>
    </template>
    <template v-else>
      <span>unknown error</span>
    </template>
  </div>
</template>
