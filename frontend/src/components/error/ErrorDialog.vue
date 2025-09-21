<script setup lang="ts">
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogClose,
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
          {{ $t(`error.${props.errorCode}.title`) }}
        </DialogTitle>
        <DialogDescription>
          {{ $t(`error.${props.errorCode}.description`) }}
        </DialogDescription>
      </DialogHeader>
      <DialogFooter>
        <DialogClose as-child>
          <Button variant="destructive"> {{ $t('error.dismiss') }} </Button>
        </DialogClose>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
