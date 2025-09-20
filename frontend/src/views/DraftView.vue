<script setup lang="ts">
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { Textarea } from '@/components/ui/textarea'
import { Button } from '@/components/ui/button'
import { ref } from 'vue'
import LoadingIndicator from '@/components/ui/LoadingIndicator.vue'
import http from '../services/http'
import router from '../router'

const username = ref('')
const anonymous = ref(false)
const title = ref('')
const content = ref('')

const loading = ref(false)
const error = ref(false)

function sendThought() {
  loading.value = true
  error.value = false

  // client side input validation
  const isAnonymous = username.value.trim() === '' ? true : anonymous.value
  if (content.value.trim() === '') {
    loading.value = false
    error.value = true
    return
  }

  // send thoughts post request to backend
  http
    .post('/thoughts', {
      nickname: isAnonymous ? undefined : username.value,
      title: title.value,
      content: content.value,
    })
    .then((res) => {
      loading.value = false
      console.log(res)

      // if successfull, redirect to the home page
      router.push('/')
    })
    .catch((err) => {
      console.error(err)
      loading.value = false
      error.value = true
    })
}
</script>

<template>
  <div class="bg-white border p-4 rounded-xl space-y-4">
    <h1 class="text-lg font-semibold">{{ $t('draft.prompt') }}</h1>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="name">{{ $t('draft.name.label') }}</Label>
      <Input
        id="name"
        type="text"
        :placeholder="$t('draft.name.placeholder')"
        v-model="username"
        :disabled="anonymous"
      />
    </div>

    <div class="flex items-center space-x-2">
      <Switch id="post-anonymous" v-model="anonymous" />
      <Label for="post-anonymous">{{ $t('draft.anonymous.label') }}</Label>
    </div>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="name">{{ $t('draft.title.label') }}</Label>
      <Input
        id="title"
        type="text"
        :placeholder="$t('draft.title.placeholder')"
        v-model="title"
        required
      />
    </div>

    <div class="grid w-full gap-1.5">
      <Label for="message-content">{{ $t('draft.content.label') }}</Label>
      <Textarea
        id="message-content"
        :placeholder="$t('draft.content.placeholder')"
        v-model="content"
        required
      />
    </div>

    <div v-if="error">error</div>

    <Button @click="sendThought" :disabled="loading" class="w-20">
      <template v-if="!loading">{{ $t('draft.submit') }}</template>
      <LoadingIndicator v-if="loading" />
    </Button>
  </div>
</template>
