<script setup lang="ts">
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Button } from '@/components/ui/button'
import { ref } from 'vue'
import LoadingIndicator from '@/components/ui/LoadingIndicator.vue'
import http from '../services/http'
import router from '../router'
import ErrorDialog from '@/components/error/ErrorDialog.vue'
import type { AxiosError } from 'axios'
import { setLoginToken } from '@/services/auth.ts'

const username = ref('')
const password = ref('')

const loading = ref(false)
const error = ref<string | null>(null)

async function login() {
  loading.value = true
  error.value = null

  // send thoughts post request to backend
  http
    .post('/login', {
      nickname: username.value,
      password: password.value,
    })
    .then((res) => {
      loading.value = false

      setLoginToken(res.data as string)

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
  <div class="bg-card border p-4 rounded-xl space-y-4">
    <h1 class="text-lg font-semibold">{{ $t('login.prompt') }}</h1>

    <!-- TODO: richtige label locales -->
    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="name">{{ $t('login.nickname.label') }}</Label>
      <Input
        id="name"
        type="text"
        :placeholder="$t('login.nickname.placeholder')"
        v-model="username"
      />
    </div>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="password">{{ $t('login.password.label') }}</Label>
      <Input
        id="password"
        type="password"
        :placeholder="$t('login.password.placeholder')"
        v-model="password"
        required
      />
    </div>

    <div v-if="error">
      <ErrorDialog :error-code="error" />
    </div>

    <Button @click="login" :disabled="loading" class="w-20">
      <template v-if="!loading">{{ $t('login.submit') }}</template>
      <LoadingIndicator v-if="loading" />
    </Button>
  </div>
</template>
