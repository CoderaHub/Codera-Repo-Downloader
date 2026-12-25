import {defineConfig} from "vite"
import react from "@vitejs/plugin-react"
import tailwindcss from "@tailwindcss/vite"
export default defineConfig({server:{watch:{ignored:["**/*.tmp","**/src-tauri/**"]}},cacheDir:".vite-cache",plugins:[react(),tailwindcss()]})
