<script setup lang="ts">
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Button } from '@/components/ui/button'
import { computed, ref } from 'vue'
import LoadingIndicator from '@/components/ui/LoadingIndicator.vue'
import http from '../services/http'
import router from '../router'
import ErrorDialog from '@/components/error/ErrorDialog.vue'
import type { AxiosError } from 'axios'
import { setLoginToken } from '@/services/auth.ts'

const username = ref('')
const password = ref('')
const passwordConfirm = ref('')

const loading = ref(false)
const error = ref<string | null>(null)
const signupDisabled = computed(() => {
  return password.value === '' || password.value !== passwordConfirm.value
})

async function signup() {
  loading.value = true
  error.value = null

  // send thoughts post request to backend
  http
    .post('/signup', {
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
    <h1 class="text-lg font-semibold">{{ $t('signup.prompt') }}</h1>

    <!-- TODO: richtige label locales -->
    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="name">{{ $t('signup.nickname.label') }}</Label>
      <Input
        id="name"
        type="text"
        :placeholder="$t('signup.nickname.placeholder')"
        v-model="username"
      />
    </div>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="password">{{ $t('signup.password.label') }}</Label>
      <Input
        id="password"
        type="password"
        :placeholder="$t('signup.password.placeholder')"
        v-model="password"
        required
      />
    </div>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="password-confirm">{{ $t('signup.password-confirm.label') }}</Label>
      <Input
        id="password-confirm"
        type="password"
        :placeholder="$t('signup.password-confirm.placeholder')"
        v-model="passwordConfirm"
        required
      />
    </div>

    <div v-if="error">
      <ErrorDialog :error-code="error" />
    </div>

    <Button @click="signup" :disabled="loading || signupDisabled" class="w-20">
      <template v-if="!loading">{{ $t('signup.submit') }}</template>
      <LoadingIndicator v-if="loading" />
    </Button>
  </div>
</template>
