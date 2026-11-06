// Prints or checks the Chrome extension ID derived from apps/extension/manifest.json ("key").
// Used to pin native-messaging allowed_origins.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { computeExtensionId } from './lib/extension-id.mjs';

const manifestPath = fileURLToPath(new URL('../apps/extension/manifest.json', import.meta.url));
const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));

if (typeof manifest.key !== 'string' || manifest.key.length < 100) {
  console.error('manifest.json has no valid "key"; the extension ID would not be stable.');
  process.exit(1);
}

const id = computeExtensionId(manifest.key);
if (!/^[a-p]{32}$/.test(id)) {
  console.error('Computed extension ID is malformed:', id);
  process.exit(1);
}

console.log(process.argv.includes('--check') ? `extension ID stable and well-formed: ${id}` : id);
