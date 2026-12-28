import adapter from '@sveltejs/adapter-vercel';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [sveltekit({ adapter: adapter() })],
  server: { port: 5191, strictPort: true },
  preview: { port: 5190, strictPort: true },
  test: { include: ['src/**/*.test.ts'] },
});
