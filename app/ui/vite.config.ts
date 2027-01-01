import { svelte } from '@sveltejs/vite-plugin-svelte';
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { defineConfig, type Plugin } from 'vite';

/** Schreibt den Service Worker mit der Liste aller gebauten Dateien; ihre Prüfsumme ist die Version. */
function offline(): Plugin {
  let ordner = '';
  return {
    name: 'offline',
    apply: 'build',
    configResolved: (c) => { ordner = `${c.root}/${c.build.outDir}`; },
    closeBundle() {
      const dateien = (readdirSync(ordner, { recursive: true, withFileTypes: true }))
        .filter((d) => d.isFile() && !['sw.js', 'lizenzen.txt'].includes(d.name))
        .map((d) => `${d.parentPath}/${d.name}`.slice(ordner.length)).sort();
      const summe = createHash('sha256');
      for (const d of dateien) summe.update(d).update(readFileSync(ordner + d));
      const liste = dateien.map((d) => (d === '/index.html' ? './' : `.${d}`));
      const vorlage = readFileSync(new URL('sw.js', import.meta.url), 'utf8');
      writeFileSync(`${ordner}/sw.js`, vorlage.replace('__DATEIEN__', JSON.stringify(liste)).replace('__VERSION__', summe.digest('hex').slice(0, 16)));
    },
  };
}

const { version } = JSON.parse(readFileSync(new URL('package.json', import.meta.url), 'utf8'));

// Die App nennt sich so lange Testversion, wie es auch der Text zur Veröffentlichung tut.
const notiz = new URL('../../.github/release.md', import.meta.url);
const testversion = existsSync(notiz) && readFileSync(notiz, 'utf8').startsWith('**Test version');

export default defineConfig({
  define: { __VERSION__: JSON.stringify(version), __TESTVERSION__: JSON.stringify(testversion) },
  base: './', // läuft auch in einem Unterordner
  plugins: [svelte(), offline()],
  clearScreen: false,
  server: { port: 5199, strictPort: true, host: '127.0.0.1' },
  preview: { port: 5198, strictPort: true, host: '127.0.0.1' },
  build: { target: 'es2022' },
});
