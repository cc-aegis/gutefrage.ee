<script setup lang="ts">
import { Skeleton } from '@/components/ui/skeleton'
</script>

<template>
  <div class="bg-white border rounded-xl p-4 flex gap-4">
    <div><Skeleton class="w-12 h-12 border rounded-full" /></div>
    <div class="flex flex-col grow gap-4">
      <div class="flex flex-row gap-2">
        <Skeleton class="w-[80px] h-5" />
        <Skeleton class="w-[40px] h-5" />
      </div>
      <div class="flex flex-col gap-2">
        <Skeleton class="w-full h-5" />
        <Skeleton class="w-full h-5" />
        <Skeleton class="w-1/2 h-5" />
      </div>
      <div class="flex justify-between pt-2" />
    </div>
  </div>
</template>
