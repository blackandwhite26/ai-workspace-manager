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

/** `Default` or `Profile <digits>`. Mirrors validation::chrome_profile_directory in Rust. */
export const chromeProfileDirectorySchema = z
  .string()
  .regex(/^(Default|Profile [0-9]+)$/, "Must be 'Default' or 'Profile <number>'");

const problemSchema = z.object({ code: z.string(), message: z.string() });
export type Problem = z.infer<typeof problemSchema>;

export const workspaceSchema = z.object({
  id: z.string(),
  name: z.string(),
  providerId: z.string(),
  providerAccountLabel: z.string().nullable(),
  planTier: z.string().nullable(),
  chromeProfileDirectory: z.string(),
  chromeProfileName: z.string().nullable(),
  isEnabled: z.boolean(),
  monitoringEnabled: z.boolean(),
  createdAt: z.string(),
  updatedAt: z.string(),
});
export type Workspace = z.infer<typeof workspaceSchema>;

export const registerWorkspaceInputSchema = z.object({
  name: entityNameSchema,
  providerId: z.string().min(1),
  chromeProfileDirectory: chromeProfileDirectorySchema,
  chromeProfileName: z.string().nullable().optional(),
  accountLabel: z.string().nullable().optional(),
});
export type RegisterWorkspaceInput = z.input<typeof registerWorkspaceInputSchema>;

export const updateWorkspaceInputSchema = z.object({
  name: entityNameSchema,
  providerId: z.string().min(1),
  accountLabel: z.string().nullable().optional(),
});
export type UpdateWorkspaceInput = z.input<typeof updateWorkspaceInputSchema>;

export const chromePathsSchema = z.object({
  executable: z.string().nullable(),
  userDataDir: z.string().nullable(),
});
export type ChromePaths = z.infer<typeof chromePathsSchema>;

export const chromeProfileEntrySchema = z.object({
  directory: z.string(),
  displayName: z.string(),
  userName: z.string().nullable(),
  avatarIndex: z.number().int().nonnegative().nullable(),
  isLastUsed: z.boolean(),
  existsOnDisk: z.boolean(),
  duplicateDisplayName: z.boolean(),
  workspace: z.object({ id: z.string(), name: z.string(), providerId: z.string() }).nullable(),
});
export type ChromeProfileEntry = z.infer<typeof chromeProfileEntrySchema>;

export const chromeStatusSchema = z.object({
  executable: z
    .object({
      path: z.string(),
      source: z.enum(['custom', 'local_app_data', 'program_files', 'program_files_x86']),
    })
    .nullable(),
  executableProblem: problemSchema.nullable(),
  userDataDir: z
    .object({ path: z.string(), localState: z.string(), isCustom: z.boolean() })
    .nullable(),
  userDataProblem: problemSchema.nullable(),
  profiles: z.array(chromeProfileEntrySchema),
  missingProfiles: z.array(
    z.object({
      workspaceId: z.string(),
      workspaceName: z.string(),
      chromeProfileDirectory: z.string(),
    }),
  ),
  warnings: z.array(z.string()),
});
export type ChromeStatus = z.infer<typeof chromeStatusSchema>;
