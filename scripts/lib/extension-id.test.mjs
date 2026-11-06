import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { computeExtensionId } from './extension-id.mjs';

const manifest = JSON.parse(
  readFileSync(new URL('../../apps/extension/manifest.json', import.meta.url), 'utf8'),
);

describe('computeExtensionId', () => {
  it('produces a 32-character a-p ID', () => {
    expect(computeExtensionId(manifest.key)).toMatch(/^[a-p]{32}$/);
  });

  it('is deterministic and matches the ID recorded in DEC-016', () => {
    expect(computeExtensionId(manifest.key)).toBe('bffbefajnnmbfldnpgdndhaalggahalh');
  });

  it('changes when the key changes', () => {
    expect(computeExtensionId(manifest.key)).not.toBe(computeExtensionId('AAAA'));
  });
});

describe('extension manifest', () => {
  it('is Manifest V3 with minimal permissions and no host access yet', () => {
    expect(manifest.manifest_version).toBe(3);
    expect([...manifest.permissions].sort()).toEqual(['nativeMessaging', 'storage']);
    expect(manifest.host_permissions).toEqual([]);
  });
});
