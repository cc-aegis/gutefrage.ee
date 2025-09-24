// partly taken from https://tailwindcss.com/docs/dark-mode

// On page load or when changing themes, best to add inline in `head` to avoid FOUC
function applyThemeClass() {
  document.documentElement.classList.toggle(
    'dark',
    localStorage.theme === 'dark' ||
      (!('theme' in localStorage) && window.matchMedia('(prefers-color-scheme: dark)').matches),
  )
}

export type availableThemes = 'light' | 'dark' | 'default'

export const getTheme = (): availableThemes =>
  (localStorage.getItem('theme') as availableThemes) ?? 'default'

export default function setTheme(theme?: availableThemes) {
  if (theme === 'light' || theme === 'dark') {
    localStorage.setItem('theme', theme)
  }
  if (theme === 'default') {
    localStorage.removeItem('theme')
  }
  applyThemeClass()
}
