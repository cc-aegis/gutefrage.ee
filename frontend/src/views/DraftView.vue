<script setup lang="ts">
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { Textarea } from '@/components/ui/textarea'
import { Button } from '@/components/ui/button'
import { ref } from 'vue'
import LoadingIndicator from '../components/LoadingIndicator.vue'

const loading = ref(false)
</script>

<template>
  <div class="bg-white border p-4 rounded-xl space-y-4">
    <h1 class="text-lg font-semibold">Create a new thought</h1>

    <div class="grid w-full max-w-sm items-center gap-1.5">
      <Label for="name">Name</Label>
      <Input id="name" type="text" placeholder="Name" />
    </div>

    <div class="flex items-center space-x-2">
      <Switch id="post-ananymous" />
      <Label for="post-ananymous">Anonymous?</Label>
    </div>

    <div class="grid w-full gap-1.5">
      <Label for="message-content">Content</Label>
      <Textarea id="message-content" placeholder="Type your thoughts here." />
    </div>

    <Button @click="loading = !loading" class="w-20">
      <template v-if="!loading">Submit</template>
      <LoadingIndicator v-if="loading" />
    </Button>
  </div>
</template>
