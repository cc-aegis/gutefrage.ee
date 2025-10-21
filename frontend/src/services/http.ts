import axios, { type AxiosError } from 'axios'
import { authState, removeLoginToken } from './auth'
import router from '../router'

const axiosInstance = axios.create({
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

axiosInstance.interceptors.response.use(
  function onFulfilled(response) {
    console.debug(response)
    return response
  },
  function onRejected(error: AxiosError) {
    const errorCode = error.response?.data
    if (errorCode == 'invalid-token' || errorCode == 'expired-token') {
      console.log('Session expired. Logging out.')
      removeLoginToken()
      router.push('/')
    } else {
      return Promise.reject(error)
    }
  },
)

export default axiosInstance
