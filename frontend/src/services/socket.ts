import { reactive } from "vue";

export const state = reactive({
  likeMap: new Map<number, [number, number]>()
});

const URL = import.meta.env.VITE_BACKEND_URL ?? 'ws://localhost:8000';

export const socket = new WebSocket(URL + "/stream");

type WebSocketMessage = {
  message_id: "vote_update",
  message_data: UpdateVoteMessage
}

type UpdateVoteMessage = {
  post_id: number;
  upvotes: number;
  downvotes: number;
}

const handleVoteUpdate = (data: UpdateVoteMessage) => {
  state.likeMap.set(data.post_id, [data.upvotes, data.downvotes])
}

const wsHandler = {
  ['vote_update']: handleVoteUpdate
}

socket.addEventListener("message", (ev: MessageEvent<string>) => {
  const data = JSON.parse(ev.data) as WebSocketMessage

  wsHandler[data.message_id](data.message_data)
})
