import { createRoot } from 'react-dom/client'
import App from './App'

if (location.pathname.startsWith('/display')) document.title = 'Audience display'
const root = createRoot(document.getElementById('root')!)
document.fonts
  .load('400 76px Inter')
  .catch(() => {})
  .finally(() => root.render(<App />))
if (import.meta.hot) import.meta.hot.dispose(() => root.unmount())
