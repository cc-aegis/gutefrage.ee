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
import ErrorDialog from '@/components/error/ErrorDialog.vue'
import type { AxiosError } from 'axios'

const username = ref('')
const anonymous = ref(false)
const title = ref('')
const content = ref('')

const loading = ref(false)
const error = ref<string | null>(null)

// file START
type presignedUrlResponse = {
  url: string
  id: string
}
const mediaItems = ref<File[]>()
function onFileChange(e: Event) {
  const etarget = e.target as HTMLInputElement
  const files = etarget.files
  if (!files?.length) return
  mediaItems.value = Array.from(files)
}

async function uploadMedia() {
  const files = mediaItems.value
  if (!files) return []
  const promises = files.map((file) => {
    return new Promise<string>((resolve, reject) => {
      http.get('/request_presigned_url').then((res) => {
        const presigned = res.data as presignedUrlResponse

        http
          .put(presigned.url, file, {
            headers: {
              'Content-Type': file.type,
            },
          })
          .then(() => resolve(presigned.id))
          .catch(() => reject())
      })
    })
  })
  return await Promise.all(promises)
}
// file END

async function sendThought() {
  loading.value = true
  error.value = null

  // client side input validation
  const isAnonymous = username.value.trim() === '' ? true : anonymous.value

  // upload images
  const mediaIds = await uploadMedia()
  if (!mediaIds) {
    error.value = 'internal-server-error' // couldn't upload images
    return
  }

  // send thoughts post request to backend
  http
    .post('/thoughts', {
      nickname: isAnonymous ? undefined : username.value,
      title: title.value,
      content: content.value,
      media_ids: mediaIds,
    })
    .then((res) => {
      loading.value = false
      console.log(res)

      // if successful, redirect to the home page
      router.push('/')
    })
    .catch((err: AxiosError) => {
      console.error(err)
      loading.value = false
      error.value =
        typeof err.response?.data === 'string' && err.response.data.trim() !== ''
          ? err.response.data
          : err.status === 422
            ? 'invalid-request-error'
            : err.status === 500
              ? 'internal-server-error'
              : 'unknown-error'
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

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="picture">Picture</Label>
      <Input id="picture" type="file" multiple accept="image/*" :onchange="onFileChange" />
    </div>

    <div v-if="error">
      <ErrorDialog :error-code="error" />
    </div>

    <Button @click="sendThought" :disabled="loading" class="w-20">
      <template v-if="!loading">{{ $t('draft.submit') }}</template>
      <LoadingIndicator v-if="loading" />
    </Button>
  </div>
</template>
