import './assets/base.css'

import { createApp } from 'vue'
import { createI18n } from 'vue-i18n'
import App from './App.vue'
import router from './router'
import applyTheme from '@/lib/theme';
import en from '@/locales/en.json'
import ee from '@/locales/ee.json'
import de from '@/locales/de.json'
import jp from '@/locales/jp.json'
import sq from '@/locales/sq.json'

// estonian translation is ai-generated
const i18n = createI18n({
  locale: 'en',
  fallbackLocale: 'en',
  messages: {
    en,
    ee,
    de,
    jp,
    sq,
  },
})

const app = createApp(App)

app.use(i18n)
app.use(router)
app.mount('#app')
applyTheme()
