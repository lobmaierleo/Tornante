// Oberfläche für LG und Samsung. Dort liegt die App als Datei vor (`file://`), und darüber lädt Chromium keine Module:
// also ein einziges Skript, Schriften eingebettet, für Chromium 108 (webOS 24, Tizen 8). Aufruf über `tv/baue.mjs`.
import { mergeConfig } from 'vite';
import basis from './vite.config.ts';

export default mergeConfig({ ...basis, plugins: basis.plugins!.slice(0, 1) }, {
  build: {
    outDir: '../target/tv/web', emptyOutDir: true, target: 'chrome108', cssTarget: 'chrome108', assetsInlineLimit: 1e7, modulePreload: false,
    chunkSizeWarningLimit: 2000,
    rolldownOptions: { output: { format: 'iife', codeSplitting: false }, checks: { emptyImportMeta: false } },
  },
});
