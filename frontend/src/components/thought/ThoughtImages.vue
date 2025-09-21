<script setup lang="ts">
import { Carousel, CarouselContent } from '../ui/carousel'
import CarouselImageItem from './CarouselImageItem.vue'

const props = defineProps<{
  media_urls: string[]
}>()
</script>

<template>
  <template v-if="props.media_urls.length === 0"></template>
  <div v-else-if="props.media_urls.length === 1" class="max-h-80 max-w-full">
    <img :src="media_urls[0]" class="h-full rounded-lg border border-border object-contain" />
  </div>
  <template v-else>
    <Carousel class="-ml-20 -mr-4 nth-[2]:pt-9.5">
      <CarouselContent class="-ml-4 pl-20">
        <CarouselImageItem
          v-for="media_url in props.media_urls"
          :key="media_url"
          :url="media_url"
        />
      </CarouselContent>
    </Carousel>
  </template>
</template>
