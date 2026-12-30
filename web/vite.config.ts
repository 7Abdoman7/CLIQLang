import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import path from 'node:path'
import { defineConfig } from 'vite'

export default defineConfig({
  // relative asset URLs: the same build works at https://cliqlang.org/ and under a sub-path
  base: './',
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      '@': path.resolve(import.meta.dirname, 'src'),
      // the circuit builder is the playground's: one component for both
      '@builder': path.resolve(import.meta.dirname, '../editors/playground/web'),
    },
  },
  server: { fs: { allow: ['.', '../editors/playground/web'] } },
})
