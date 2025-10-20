import type { thoughtType } from '@/components/thought/types'
import { reactive } from 'vue'

export const state = reactive({
  likeMap: new Map<number, [number, number]>(),
  removedPosts: [] as number[],
  addedPosts: [] as thoughtType[],
})

const URL = import.meta.env.VITE_BACKEND_URL ?? 'ws://localhost:8000'

export const socket = new WebSocket(URL + '/stream')

type WebSocketMessage =
  | {
    message_id: 'vote_update'
    message_data: UpdateVoteMessage
  }
  | {
    message_id: 'post_add'
    message_data: NewPostMessage
  }
  | {
    message_id: 'post_remove'
    message_data: RemovePostMessage
  }

type UpdateVoteMessage = {
  post_id: number
  upvotes: number
  downvotes: number
}

type NewPostMessage = {
  post: thoughtType
  upvotes: number
  downvotes: number
}

type RemovePostMessage = {
  post_id: number
}

const handleVoteUpdate = (data: UpdateVoteMessage) => {
  state.likeMap.set(data.post_id, [data.upvotes, data.downvotes])
}

const handlePostAddition = (data: NewPostMessage) => {
  if (state.addedPosts.find(e => e.id === data.post.id)) {
    // when a previous version of the now created post already exists then remove it
    // this is a precaution for when editing posts would be allowed
    // eventhough this is currently not the case
    state.addedPosts.splice(
      state.addedPosts.findIndex(e => e.id == data.post.id)
    )
  }
  state.addedPosts.push({
    ...data.post,
    upvotes: data.upvotes,
    downvotes: data.downvotes,
    created_at: new Date(data.post.created_at),
  })
}

const handlePostRemoval = (data: RemovePostMessage) => {
  if (state.addedPosts.find(e => e.id === data.post_id)) {
    // remove recently added post
    state.addedPosts.splice(
      state.addedPosts.findIndex(e => e.id == data.post_id)
    )
  } else {
    state.removedPosts.push(data.post_id)
  }
}

socket.addEventListener('message', (ev: MessageEvent<string>) => {
  const data = JSON.parse(ev.data) as WebSocketMessage

  switch (data.message_id) {
    case 'vote_update':
      handleVoteUpdate(data.message_data)
      break
    case 'post_add':
      handlePostAddition(data.message_data)
      break
    case 'post_remove':
      handlePostRemoval(data.message_data)
      break
  }
})

export const resetPostOverrides = () => {
  state.removedPosts.length = 0
  state.addedPosts.length = 0
}
