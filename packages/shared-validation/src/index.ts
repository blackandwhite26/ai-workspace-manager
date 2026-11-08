import { z } from 'zod';

/**
 * TypeScript mirror of crates/awm-core/src/validation.rs.
 * Both are tested against fixtures/validation-cases.json: change them together.
 */

export const MAX_NAME_CHARS = 100;
export const MAX_SETTING_VALUE_BYTES = 64 * 1024;

/** `^[a-z][a-z0-9_.]{0,63}$` */
export const settingKeySchema = z.string().regex(/^[a-z][a-z0-9_.]{0,63}$/, 'Invalid setting key');

// `\s` plus BOM matches Rust's `char::is_whitespace` plus U+FEFF used in the core.
const trimBlank = (s: string): string => s.replace(/^[\s\uFEFF]+|[\s\uFEFF]+$/g, '');
// eslint-disable-next-line no-control-regex
const CONTROL_CHARS = /[\u0000-\u001f\u007f]/;

/** Trims, then requires 1 to 100 code points with no control characters. */
export const entityNameSchema = z
  .string()
  .transform(trimBlank)
  .pipe(
    z
      .string()
      .min(1, 'Name must not be empty')
      .refine((s) => [...s].length <= MAX_NAME_CHARS, 'Name is too long')
      .refine((s) => !CONTROL_CHARS.test(s), 'Name must not contain control characters'),
  );

/** A setting value is JSON text of at most 64 KB. */
export const jsonValueSchema = z
  .string()
  .refine(
    (s) => new TextEncoder().encode(s).length <= MAX_SETTING_VALUE_BYTES,
    'Value is too large',
  )
  .refine((s) => {
    try {
      JSON.parse(s);
      return true;
    } catch {
      return false;
    }
  }, 'Value must be valid JSON');

/** Shapes returned by the native side, validated at the boundary. */
export const providerSchema = z.object({
  id: z.string().min(1),
  name: z.string().min(1),
  supportedDomains: z.array(z.string()),
  isBuiltin: z.boolean(),
});
export type Provider = z.infer<typeof providerSchema>;

export const settingSchema = z.object({
  key: z.string(),
  valueJson: z.string(),
  trust: z.enum(['local', 'imported_unconfirmed']),
  updatedAt: z.string(),
});
export type Setting = z.infer<typeof settingSchema>;

export const appInfoSchema = z.object({
  appVersion: z.string(),
  schemaVersion: z.number().int().nonnegative(),
  databasePath: z.string(),
});
export type AppInfo = z.infer<typeof appInfoSchema>;
