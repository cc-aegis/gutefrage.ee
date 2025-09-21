<script setup lang="ts">
import { ref } from 'vue'
import { CarouselItem } from '../ui/carousel'

const props = defineProps<{
  url: string
}>()

const dragged = ref(false)
const mdown = () => {
  console.log('mdown')
  dragged.value = true
}
const mup = () => {
  console.log('mup')
  dragged.value = false
}
</script>

<template>
  <CarouselItem
    class="pl-4 basis-1/2 group h-60 nth-last-[1]:pr-4"
    :data-dragged="dragged"
    :onmousedown="mdown"
    :onmouseup="mup"
    :onmouseleave="mup"
  >
    <img
      :src="props.url"
      class="object-contain rounded-lg border border-border group-data-[dragged=true]:scale-95 transition-all max-h-full"
    />
  </CarouselItem>
</template>
