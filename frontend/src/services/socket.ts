import { reactive } from "vue";
import { io } from "socket.io-client";

export const state = reactive({
  connected: false,
  likeMap: new Map<number, number>()
});

const URL = import.meta.env.VITE_BACKEND_URL ?? 'http://localhost:8000';

export const socket = io(URL);

socket.on("connect", () => {
  state.connected = true;
});

socket.on("disconnect", () => {
  state.connected = false;
});

socket.on("update_like", (postId: number, count: number) => {
  state.likeMap.set(postId, count)
})