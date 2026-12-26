import type { Ton } from './typen';

let ctx: AudioContext | undefined;
/** Muss einmal aus einem Klick oder Tastendruck kommen, sonst bleibt der Browser stumm. */
export function entsperre() {
  ctx ??= new AudioContext();
  if (ctx.state === 'suspended') void ctx.resume();
}
function piep(hz: number, ab: number, dauer: number) {
  if (!ctx) return;
  const t = ctx.currentTime + ab, o = ctx.createOscillator(), g = ctx.createGain();
  o.frequency.value = hz;
  g.gain.setValueAtTime(0, t);
  g.gain.linearRampToValueAtTime(0.35, t + 0.01);
  g.gain.setValueAtTime(0.35, t + dauer - 0.04);
  g.gain.linearRampToValueAtTime(0, t + dauer);
  o.connect(g).connect(ctx.destination);
  o.start(t);
  o.stop(t + dauer);
}
export function spiele(t: Ton) {
  if (t === 'vorwarnung') piep(740, 0, 0.14);
  else if (t === 'wechsel') piep(1110, 0, 0.45);
  else [740, 930, 1110].forEach((hz, i) => piep(hz, i * 0.18, i === 2 ? 0.5 : 0.16));
}
