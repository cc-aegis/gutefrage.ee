<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { Button } from '@/components/ui/button'
import ThoughtsFeed from '@/components/thought/ThoughtsFeed.vue'
import { MessageCirclePlusIcon } from 'lucide-vue-next'
</script>

<template>
  <Button variant="transparent" as-child class="w-40 mb-20 -mt-32 flex mx-auto rounded-4xl">
    <RouterLink to="/draft" class="py-6"
      ><MessageCirclePlusIcon class="size-5" />{{ $t('home.new-thought') }}</RouterLink
    >
  </Button>
  <ThoughtsFeed />
</template>
