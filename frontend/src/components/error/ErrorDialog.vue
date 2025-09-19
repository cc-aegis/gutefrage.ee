<script setup lang="ts">
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'

const props = defineProps<{
  errorCode: string
}>()
</script>

<template>
  <Dialog :default-open="true">
    <DialogContent class="sm:max-w-[425px]">
      <DialogHeader>
        <DialogTitle>
          {{ $t(`error.${props.errorCode}.title `) }}
        </DialogTitle>
        <DialogDescription>
          {{ $t(`error.${props.errorCode}.description`) }}
        </DialogDescription>
      </DialogHeader>
      <DialogFooter>
        <Button> Dismiss </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
