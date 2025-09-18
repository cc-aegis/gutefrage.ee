import './assets/base.css'

import { createApp } from 'vue'
import { createI18n } from 'vue-i18n'
import App from './App.vue'
import router from './router'
import en from "@/locales/en.json"

const i18n = createI18n({
  locale: 'en',
  fallbackLocale: 'ee',
  messages: {
    en,
    ee: {
      message: {
        hello: 'tere!'
      }
    }
  }
})

const app = createApp(App)

app.use(i18n)
app.use(router)
app.mount('#app')