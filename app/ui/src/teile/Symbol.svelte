<script lang="ts" module>
  const PFADE = {
    note: 'M9 17.500V6l10-2v11.500M9 17.500a2.500 2.500 0 1 1-5 0a2.500 2.500 0 0 1 5 0zM19 15.500a2.500 2.500 0 1 1-5 0a2.500 2.500 0 0 1 5 0z',
    haken: 'M5 12.5l4.5 4.5L19 7.5', start: 'M7 5l12 7-12 7z', pause: 'M8 6v12M16 6v12', weiter: 'M6 6l9 6-9 6zM19 6v12', runter: 'M7 10l5 5 5-5',
    mond: 'M20 14.500A8 8 0 1 1 9.500 4a6.500 6.500 0 0 0 10.500 10.500z', person: 'M12 11.600a3.600 3.600 0 1 0 0-7.200a3.600 3.600 0 0 0 0 7.200zM5 20c.6-3.8 3.4-5.6 7-5.6s6.400 1.800 7 5.600',
    export: 'M12 4v11M7 11l5 5 5-5M5 20h14', import: 'M12 4v11M7 9l5-5 5 5M5 20h14', suche: 'M11 17.500a6.500 6.500 0 1 0 0-13a6.500 6.500 0 0 0 0 13zM16 16l4 4',
    hoch: 'M12 19V6M6 12l6-6 6 6', tief: 'M12 5v13M6 12l6 6 6-6', runde: 'M19 12a7 7 0 1 1-2.500-5.400M19 4v4h-4', zurueck: 'M14 6l-6 6 6 6', warnung: 'M12 4l9 16H3zM12 10v4M12 17v.2',
    leer: 'M12 18.500a6.500 6.500 0 1 0 0-13a6.500 6.500 0 0 0 0 13z', zu: 'M6 6l12 12M18 6L6 18', lauter: 'M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15 9.500a4 4 0 0 1 0 5M17.500 6.500a8 8 0 0 1 0 11', leiser: 'M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15 9.500a4 4 0 0 1 0 5', plus: 'M12 5v14M5 12h14', minus: 'M5 12h14', rueckgaengig: 'M9 6L4 11l5 5M4 11h9a5 5 0 0 1 0 10h-2', kopie: 'M9 9h10v10H9zM15 9V5H5v10h4', muell: 'M4.500 7h15M9.500 7V4.500h5V7M6.500 7l.9 12.500h9.200L17.500 7M10.300 11v5M13.700 11v5',
  };
  export type Name = keyof typeof PFADE;
</script>
<script lang="ts">
  let { name, voll = false, dick = false, class: klasse = '' }: { name: Name; voll?: boolean; dick?: boolean; class?: string } = $props();
</script>
<svg class="i {klasse}" viewBox="0 0 24 24" aria-hidden="true" style:fill={voll ? 'currentColor' : undefined} style:stroke-width={dick ? 4 : undefined}><path d={PFADE[name]} /></svg>
