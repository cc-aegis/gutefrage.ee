<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { Button } from '@/components/ui/button'
import ThoughtsFeed from '@/components/thought/ThoughtsFeed.vue'
import { MessageCirclePlusIcon } from 'lucide-vue-next'
import { authState } from '@/services/auth.ts'
</script>

<template>
  <Button variant="transparent" as-child class="w-40 mb-20 -mt-32 flex mx-auto rounded-4xl">
    <RouterLink v-if="authState.loginToken !== null" to="/draft" class="py-6">
      <MessageCirclePlusIcon class="size-5" />
      {{ $t('home.new-thought') }}
    </RouterLink>
    <RouterLink v-else to="/" class="py-6 cursor-not-allowed hover:bg-secondary/40">
      <MessageCirclePlusIcon class="size-5" />
      {{ $t('home.new-thought') }}
    </RouterLink>
  </Button>
  <ThoughtsFeed />
</template>
