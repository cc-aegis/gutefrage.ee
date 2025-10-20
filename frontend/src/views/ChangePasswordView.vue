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

const currentPassword = ref('')
const updatedPassword = ref('')
const updatedPasswordConfirm = ref('')

const changePasswordDisabled = computed(() => {
  return updatedPassword.value === '' || updatedPassword.value !== updatedPasswordConfirm.value
})

const loading = ref(false)
const error = ref<string | null>(null)

async function login() {
  loading.value = true
  error.value = null

  // send thoughts post request to backend
  http
    .post('/change-password', {
      current_password: currentPassword.value,
      updated_password: updatedPassword.value,
    })
    .then(() => {
      loading.value = false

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
    <h1 class="text-lg font-semibold">{{ $t('change-password.prompt') }}</h1>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="current-password">{{ $t('change-password.current-password.label') }}</Label>
      <Input
        id="current-password"
        type="password"
        :placeholder="$t('change-password.current-password.placeholder')"
        v-model="currentPassword"
        required
      />
    </div>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="new-password">{{ $t('change-password.new-password.label') }}</Label>
      <Input
        id="new-password"
        type="password"
        :placeholder="$t('change-password.new-password.placeholder')"
        v-model="updatedPassword"
        required
      />
    </div>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="new-password-confirm">{{
        $t('change-password.new-password-confirm.label')
      }}</Label>
      <Input
        id="new-password-confirm"
        type="password"
        :placeholder="$t('change-password.new-password-confirm.placeholder')"
        v-model="updatedPasswordConfirm"
        required
      />
    </div>

    <div v-if="error">
      <ErrorDialog :error-code="error" />
    </div>

    <Button @click="login" :disabled="loading || changePasswordDisabled" class="w-20">
      <template v-if="!loading">{{ $t('change-password.submit') }}</template>
      <LoadingIndicator v-if="loading" />
    </Button>
  </div>
</template>
