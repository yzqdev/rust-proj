import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import { router } from './router'
import { useAppStore } from './stores/app'
import './styles/global.scss'

const app = createApp(App)
app.use(createPinia())
app.use(router)
useAppStore().initialize()
app.mount('#app')
