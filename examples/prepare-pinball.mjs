// Run from the repository root with Node and FFmpeg on PATH.
// Input: Freesound HQ previews target/4502NN.mp3, see CREDITS.md.
// Output: mono 24 kHz signed 16-bit little-endian PCM, embedded in the game.
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';

const cuts = [
  // name, source suffix, search window in ms, attack RMS in dBFS
  ['flip1', 70, 2528, 2705, -25],
  ['flip2', 70, 6740, 6950, -25],
  ['return1', 70, 3490, 3630, -31],
  ['return2', 70, 7035, 7190, -31],
  ['pop1', 65, 1460, 1622, -26.4],
  ['pop2', 65, 1981, 2175, -26.4],
  ['pop3', 65, 3500, 3705, -26.4],
  ['launch', 67, 1395, 1720, -24],
  ['drain', 66, 783, 1150, -26],
  ['reel', 68, 6293, 6410, -29],
  ['tick', 68, 2093, 2166, -34],
];
const folder = 'assets/pinball';
mkdirSync(folder, { recursive: true });
const sources = new Map();
const peak = a => a.reduce((p,x) => Math.max(p, Math.abs(x)), 0);
const rms = a => Math.sqrt(a.reduce((s,x) => s+x*x, 0)/a.length);
const db = x => (20*Math.log10(x)).toFixed(1);
for (const [name, id, start, end, level] of cuts) {
  if (!sources.has(id)) {
    const raw = execFileSync('ffmpeg', ['-loglevel', 'error', '-i', 'target/4502'+id+'.mp3',
      '-af', 'highpass=f=65', '-ac', '1', '-ar', '24000', '-f', 'f32le', 'pipe:1'],
      {maxBuffer: 4000000});
    sources.set(id, new Float32Array(raw.buffer, raw.byteOffset, raw.length/4));
  }
  const source = sources.get(id);
  const window = source.subarray(start*24, end*24);
  const threshold = peak(window)*0.22;
  const attack = start*24 + window.findIndex(x => Math.abs(x) >= threshold);
  // Keep 0.75 ms of pre-roll and fade before the next mechanism fires.
  const a = source.slice(attack-18, end*24);
  for (let i=0; i<a.length; i++) {
    const fade = Math.min(1, i/14, (a.length-1-i)/480);
    a[i] *= fade*fade*(3-2*fade);
  }
  const head = a.subarray(0, 1440);
  const gain = Math.min(0.235/peak(a), 10**(level/20)/rms(head));
  const pcm = Buffer.alloc(a.length*2);
  for (let i=0; i<a.length; i++) pcm.writeInt16LE(Math.round(a[i]*gain*32767), i*2);
  writeFileSync(folder+'/'+name+'.pcm', pcm);
  console.log(name, (a.length/24).toFixed(1)+'ms', db(rms(head)*gain)+' RMS', db(peak(a)*gain)+' peak');
}
