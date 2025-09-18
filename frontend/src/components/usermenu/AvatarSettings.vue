<script setup lang="ts">
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import Button from '../ui/button/Button.vue'
</script>

<template>
  <div class="z-70">
    <Popover>
      <PopoverTrigger class="rounded-full">
        <div class="w-16 h-16 border rounded-full bg-gray-100"></div>
      </PopoverTrigger>
      <PopoverContent
        :align-offset="-5"
        :side-offset="-69"
        align="end"
        class="flex flex-col gap-4 p-1 rounded-2xl"
      >
        <div class="flex w-full justify-between">
          <div class="flex flex-col p-4">
            <span class="font-semibold">Thoms</span>
            <span class="text-sm font-light">thoms@nak.de</span>
          </div>
          <div class="w-16 h-16" aria-label="spacer for profile picture" />
        </div>

        <div class="p-3 w-full flex flex-col justify-stretch">
          <Button variant="secondary">{{ $t('menu.some-action') }}</Button>
        </div>
      </PopoverContent>
    </Popover>
  </div>
</template>
