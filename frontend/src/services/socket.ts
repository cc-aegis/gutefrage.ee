import { reactive } from "vue";

export const state = reactive({
  likeMap: new Map<number, [number, number]>()
});

const URL = import.meta.env.VITE_BACKEND_URL ?? 'ws://localhost:8000';

export const socket = new WebSocket(URL + "/stream_vote");

type UpdateVoteMessage = {
  post_id: number;
  upvotes: number;
  downvotes: number;
}

socket.addEventListener("message", (ev: MessageEvent<string>) => {
  const data = JSON.parse(ev.data) as UpdateVoteMessage
  state.likeMap.set(data.post_id, [data.upvotes, data.downvotes])
})
