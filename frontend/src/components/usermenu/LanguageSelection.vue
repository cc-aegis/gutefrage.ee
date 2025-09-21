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
import { LanguagesIcon } from 'lucide-vue-next'
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <Button variant="secondary">
        <LanguagesIcon class="size-4 mr-px" />{{ $t('menu.language.menu-option') }}</Button
      >
    </DropdownMenuTrigger>
    <DropdownMenuContent class="w-56">
      <DropdownMenuLabel>{{ $t('menu.language.options-label') }}</DropdownMenuLabel>
      <DropdownMenuSeparator />
      <DropdownMenuRadioGroup v-model="$i18n.locale">
        <DropdownMenuRadioItem value="en">{{
          $t('menu.language.options.en')
        }}</DropdownMenuRadioItem>
        <DropdownMenuRadioItem value="ee">{{
          $t('menu.language.options.ee')
        }}</DropdownMenuRadioItem>
        <DropdownMenuRadioItem value="de">{{
          $t('menu.language.options.de')
        }}</DropdownMenuRadioItem>
        <DropdownMenuRadioItem value="jp">{{
          $t('menu.language.options.jp')
        }}</DropdownMenuRadioItem>
        <DropdownMenuRadioItem value="sq">{{
            $t('menu.language.options.sq')
          }}</DropdownMenuRadioItem>
      </DropdownMenuRadioGroup>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
