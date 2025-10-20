import { reactive } from 'vue'
import http from './http'

export const authState = reactive({
  loginToken: localStorage.getItem('loginToken'),
})

export function setLoginToken(loginToken: string) {
  localStorage.setItem('loginToken', loginToken)
  http.defaults.headers.common['Authorization'] = `Bearer ${loginToken}`
  authState.loginToken = loginToken
}

export function removeLoginToken() {
  localStorage.removeItem('loginToken')
  http.defaults.headers.common['Authorization'] = null
  authState.loginToken = null
}
