<script setup lang="ts">
import AvatarSettings from '@/components/usermenu/AvatarSettings.vue'
import TooltipWrapper from '../ui/TooltipWrapper.vue'
</script>

<template>
  <header class="flex justify-between">
    <TooltipWrapper :tooltip="$t('navigation.home-tooltip')">
      <RouterLink class="overflow-hidden" to="/">
        <img
          alt="gutefrage"
          class="aspect-square -rotate-90 w-full h-full object-contain max-h-30"
          src="@/assets/fish-spin.gif"
          width="100"
          height="100"
        />
      </RouterLink>
    </TooltipWrapper>
    <AvatarSettings />
  </header>
</template>
