// Computes the Chrome extension ID from the manifest "key" (SHA-256 of the DER public key,
// first 16 bytes, hex digits mapped 0-f -> a-p). Used to pin native-messaging allowed_origins.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const manifestPath = fileURLToPath(new URL('../apps/extension/manifest.json', import.meta.url));
const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));

if (typeof manifest.key !== 'string' || manifest.key.length < 100) {
  console.error('manifest.json has no valid "key"; the extension ID would not be stable.');
  process.exit(1);
}

const der = Buffer.from(manifest.key, 'base64');
const hex = createHash('sha256').update(der).digest('hex').slice(0, 32);
const id = [...hex].map((c) => String.fromCharCode('a'.charCodeAt(0) + parseInt(c, 16))).join('');

if (!/^[a-p]{32}$/.test(id)) {
  console.error('Computed extension ID is malformed:', id);
  process.exit(1);
}

if (process.argv.includes('--check')) {
  console.log(`extension ID stable and well-formed: ${id}`);
} else {
  console.log(id);
}
