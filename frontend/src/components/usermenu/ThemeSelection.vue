<script setup lang="ts">
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '../ui/dropdown-menu'
import { Button } from '../ui/button'
import { SunMoonIcon } from 'lucide-vue-next'
import { ref, watch } from 'vue'
import setTheme, { getTheme } from '../../lib/theme'
const selectedTheme = ref(getTheme())
watch(selectedTheme, () => setTheme(selectedTheme.value))
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <Button variant="secondary">
        <SunMoonIcon class="size-4 mr-px" />{{ $t('menu.theme.menu-option') }}</Button
      >
    </DropdownMenuTrigger>
    <DropdownMenuContent class="w-56">
      <DropdownMenuLabel>{{ $t('menu.theme.options-label') }}</DropdownMenuLabel>
      <DropdownMenuSeparator />
      <DropdownMenuRadioGroup v-model:model-value="selectedTheme">
        <DropdownMenuRadioItem value="light">{{
          $t('menu.theme.options.light')
        }}</DropdownMenuRadioItem>
        <DropdownMenuRadioItem value="dark">{{
          $t('menu.theme.options.dark')
        }}</DropdownMenuRadioItem>
        <DropdownMenuRadioItem value="default">{{
          $t('menu.theme.options.default')
        }}</DropdownMenuRadioItem>
      </DropdownMenuRadioGroup>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
