<script setup lang="ts">
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import LanguageSelection from './LanguageSelection.vue'
import { CircleUserIcon, LogIn, LogOut, UserPlus, UserRoundPenIcon } from 'lucide-vue-next'
import ThemeSelection from './ThemeSelection.vue'
import { Button } from '@/components/ui/button'
import router from '@/router'
import { computed, ref, watch } from 'vue'
import { authState, removeLoginToken } from '@/services/auth.ts'
import http from '@/services/http.ts'

const isLoggedIn = computed(() => {
  return authState.loginToken !== null
})

const nickname = ref<string | null>(null)
watch(authState, fetchUsername)
fetchUsername()

function fetchUsername() {
  nickname.value = null

  if (authState.loginToken !== null) {
    http.get('/me').then((res) => {
      nickname.value = (res.data as { user_id: string; nickname: string }).nickname
    })
  }
}

function onOpenChange(isOpen: boolean) {
  open.value = isOpen
}

function login() {
  open.value = false
  router.push('/login')
}

function signup() {
  open.value = false
  router.push('/signup')
}

function changePassword() {
  open.value = false
  router.push('/change-password')
}

function logout() {
  removeLoginToken()
  router.push('/')
  window.location.reload()
}

const open = ref(false)
</script>

<template>
  <div class="z-70">
    <Popover :open="open" @update:open="onOpenChange">
      <PopoverTrigger class="rounded-full">
        <div class="size-16 border rounded-full bg-secondary flex justify-center items-center">
          <CircleUserIcon class="size-10 text-muted-foreground" />
        </div>
      </PopoverTrigger>
      <PopoverContent
        :align-offset="-5"
        :side-offset="-69"
        align="end"
        class="flex flex-col gap-4 p-1 rounded-2xl"
      >
        <div class="flex w-full justify-between">
          <div class="flex flex-col p-4">
            <span class="font-semibold">{{ nickname ?? $t('menu.anonymous') }}</span>
          </div>
          <div class="size-16" aria-label="spacer for profile picture" />
        </div>

        <div class="p-3 gap-3 w-full flex flex-col justify-stretch">
          <Button v-if="!isLoggedIn" @click="login" variant="secondary">
            <LogIn class="size-4 mr-px" />
            {{ $t('menu.login') }}
          </Button>
          <Button v-if="!isLoggedIn" @click="signup" variant="secondary">
            <UserPlus class="size-4 mr-px" />
            {{ $t('menu.signup') }}
          </Button>
          <LanguageSelection />
          <ThemeSelection />
          <Button @click="changePassword" v-if="isLoggedIn" variant="secondary">
            <UserRoundPenIcon class="size-4 mr-px" />
            {{ $t('menu.change-password') }}
          </Button>
          <Button @click="logout" v-if="isLoggedIn" variant="destructive">
            <LogOut class="size-4 mr-px" />
            {{ $t('menu.logout') }}
          </Button>
        </div>
      </PopoverContent>
    </Popover>
  </div>
</template>
