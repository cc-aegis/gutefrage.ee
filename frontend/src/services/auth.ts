import { reactive } from 'vue'

export const authState = reactive(
  { loginToken: localStorage.getItem("loginToken") }
)

export function setLoginToken(loginToken: string) {
  localStorage.setItem("loginToken", loginToken)
  authState.loginToken = loginToken
}

export function removeLoginToken() {
  localStorage.removeItem('loginToken')
  authState.loginToken = null
}