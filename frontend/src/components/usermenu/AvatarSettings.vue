<script setup lang="ts">
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import LanguageSelection from './LanguageSelection.vue'
import { CircleUserIcon } from 'lucide-vue-next'
</script>

<template>
  <div class="z-70">
    <Popover>
      <PopoverTrigger class="rounded-full">
        <div class="size-16 border rounded-full bg-gray-100 flex justify-center items-center">
          <CircleUserIcon class="size-10 text-gray-400" />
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
            <span class="font-semibold">{{ $t('home.anonymous') }}</span>
            <span class="text-sm font-light">{{ $t('home.anonymous') }}@ut.ee</span>
          </div>
          <div class="size-16" aria-label="spacer for profile picture" />
        </div>

        <div class="p-3 w-full flex flex-col justify-stretch">
          <LanguageSelection />
        </div>
      </PopoverContent>
    </Popover>
  </div>
</template>
