import { createHash } from 'node:crypto';

/** Chrome extension ID from the manifest "key": SHA-256 of the DER public key, first 16 bytes, hex 0-f mapped to a-p. */
export function computeExtensionId(keyBase64) {
  const der = Buffer.from(keyBase64, 'base64');
  const hex = createHash('sha256').update(der).digest('hex').slice(0, 32);
  return [...hex].map((c) => String.fromCharCode('a'.charCodeAt(0) + parseInt(c, 16))).join('');
}
