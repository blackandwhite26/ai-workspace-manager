// Generates the app icons (PNG, ICO, ICNS) from apps/desktop/src-tauri/icon-source.svg.
// The icons are build outputs and are not committed. Tauri needs icons/icon.ico to compile on Windows.
import { spawnSync } from 'node:child_process';
import { rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const out = 'src-tauri/icons';

const result = spawnSync(
  'pnpm',
  ['--filter', '@awm/desktop', 'exec', 'tauri', 'icon', 'src-tauri/icon-source.svg', '-o', out],
  { cwd: root, stdio: 'inherit', shell: true },
);
if (result.status !== 0) {
  console.error('Icon generation failed. Run `pnpm install` first.');
  process.exit(result.status ?? 1);
}

// The tool also writes mobile icon sets, which this desktop-only app does not use.
for (const dir of ['android', 'ios']) {
  rmSync(fileURLToPath(new URL(`../apps/desktop/${out}/${dir}`, import.meta.url)), {
    recursive: true,
    force: true,
  });
}
console.log('Icons generated in apps/desktop/src-tauri/icons');
