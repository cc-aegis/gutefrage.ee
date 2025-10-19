import axios from 'axios'
import { authState } from './auth'

export default axios.create({
  baseURL: import.meta.env.VITE_BACKEND_URL ?? 'http://localhost:8000',
  params: {
    // API params - if we had some - would go here
  },
  headers: {
    common: {
      Authorization: authState.loginToken ? `Bearer ${authState.loginToken}` : undefined,
    },
  },
})
