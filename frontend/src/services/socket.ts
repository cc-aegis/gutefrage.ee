import type { apiThoughtType, thoughtType } from '@/components/thought/types'
import { reactive } from 'vue'
import http from './http'

export const state = reactive({
  likeMap: new Map<number, [number, number]>(),
  removedPosts: [] as number[],
  addedPosts: [] as thoughtType[],
})

const URL = import.meta.env.VITE_BACKEND_URL ?? 'ws://localhost:8000'

type WebSocketMessage =
  | {
      message_id: 'vote_update'
      message_data: UpdateVoteMessage
    }
  | {
      message_id: 'post_add'
      message_data: PostMessage
    }
  | {
      message_id: 'post_remove'
      message_data: PostMessage
    }

type UpdateVoteMessage = {
  post_id: number
  upvotes: number
  downvotes: number
}

type PostMessage = {
  post_id: number
}

const handleVoteUpdate = (data: UpdateVoteMessage) => {
  state.likeMap.set(data.post_id, [data.upvotes, data.downvotes])
}

const handlePostAddition = (data: PostMessage) => {
  addPostById(data.post_id)
}

export const addPostById = (id: number) => {
  if (state.addedPosts.find((e) => e.id === id)) {
    // when a previous version of the now created post already exists then remove it
    // this is a precaution for when editing posts would be allowed
    // eventhough this is currently not the case
    state.addedPosts.splice(
      state.addedPosts.findIndex((e) => e.id == id),
      1,
    )
  }
  http
    .get(`/thought/${id}`)
    .then((res) => {
      const data = res.data as apiThoughtType
      state.addedPosts.push({
        ...data,
        created_at: new Date(data.created_at),
      })
    })
    .catch((e) => console.error('error fetching added post: ', e))
}

const handlePostRemoval = (data: PostMessage) => {
  if (state.addedPosts.find((e) => e.id === data.post_id)) {
    // remove recently added post
    state.addedPosts.splice(state.addedPosts.findIndex((e) => e.id == data.post_id))
  } else {
    state.removedPosts.push(data.post_id)
  }
}

const connect = () => {
  const socket = new WebSocket(URL + '/stream')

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

  socket.onclose = () => {
    console.log('socket connection was closed, trying to reconnect')
    connect()
  }

  socket.onerror = () => {
    console.log('websocket error')
    socket.close()
  }
}

connect()

export const resetPostOverrides = () => {
  state.removedPosts.length = 0
  state.addedPosts.length = 0
}
