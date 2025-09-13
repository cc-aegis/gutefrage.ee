<script setup lang="ts">
import { ref } from 'vue'
import http from '../services/http'
import ThoughtPost from './thought/ThoughtPost.vue'

type thoughtType = {
  id: string
}

const thoughts = ref<null | thoughtType[]>(null)
const axiosState = ref<'loading' | 'data' | 'error'>('loading')

http
  .get('/thoughts')
  .then((res) => {
    axiosState.value = 'data'
    thoughts.value = res.data
  })
  .catch((error) => {
    console.error(error)
    axiosState.value = 'error'
  })
</script>

<template>
  <div class="flex flex-col gap-8">
    <template v-if="axiosState == 'loading'">
      <span>loading...</span>
    </template>
    <template v-if="axiosState == 'data'">
      <ThoughtPost v-for="thought in thoughts" :key="thought.id" />
      <!--  :thought="thought" -->
      <ThoughtPost />
      <ThoughtPost />
    </template>
    <template v-if="axiosState == 'error'">
      <span>error</span>
    </template>
    <template v-else>
      <span>unknown error</span>
    </template>
  </div>
</template>
