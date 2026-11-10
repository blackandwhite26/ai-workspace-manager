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

// ---------- projects, notes, overview (Sprint 3) ----------

export const projectStatusSchema = z.enum(['active', 'paused', 'completed', 'archived']);
export const prioritySchema = z.enum(['low', 'medium', 'high', 'urgent']);
export const phaseSchema = z.enum([
  'planning',
  'research',
  'architecture',
  'development',
  'testing',
  'bug_fixing',
  'code_review',
  'deployment',
  'maintenance',
  'completed',
]);
export const noteKindSchema = z.enum(['note', 'decision', 'blocker', 'handoff', 'quick']);
export type ProjectStatus = z.infer<typeof projectStatusSchema>;
export type Priority = z.infer<typeof prioritySchema>;
export type Phase = z.infer<typeof phaseSchema>;
export type NoteKind = z.infer<typeof noteKindSchema>;

export const PROJECT_STATUSES = projectStatusSchema.options;
export const PRIORITIES = prioritySchema.options;
export const PHASES = phaseSchema.options;
export const NOTE_KINDS = noteKindSchema.options;

export const MAX_DESCRIPTION_CHARS = 2000;
export const MAX_NOTE_CHARS = 20_000;

/** `YYYY-MM-DD`, a real calendar date, years 1000 to 9999. Mirrors validation::date_only. */
export const dateOnlySchema = z
  .string()
  .regex(/^[0-9]{4}-[0-9]{2}-[0-9]{2}$/, 'Use the format YYYY-MM-DD')
  .refine((s) => {
    const [y, m, d] = s.split('-').map(Number) as [number, number, number];
    if (y < 1000) return false;
    const date = new Date(Date.UTC(y, m - 1, d));
    return date.getUTCFullYear() === y && date.getUTCMonth() === m - 1 && date.getUTCDate() === d;
  }, 'Not a valid calendar date');

/** A date field that may be left empty. */
export const optionalDateSchema = z
  .union([z.literal(''), dateOnlySchema])
  .nullable()
  .optional();

// eslint-disable-next-line no-control-regex
const NON_TEXT_CONTROLS = /[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f-\u009f]/;

export const descriptionSchema = z
  .string()
  .refine((s) => [...s.trim()].length <= MAX_DESCRIPTION_CHARS, 'Description is too long')
  .refine((s) => !NON_TEXT_CONTROLS.test(s), 'Description must not contain control characters')
  .nullable()
  .optional();

export const noteBodySchema = z
  .string()
  .refine((s) => s.trim().length > 0, 'Note must not be empty')
  .refine((s) => [...s].length <= MAX_NOTE_CHARS, 'Note is too long')
  .refine((s) => !NON_TEXT_CONTROLS.test(s), 'Note must not contain control characters');

export const projectSchema = z.object({
  id: z.string(),
  workspaceId: z.string(),
  name: z.string(),
  description: z.string().nullable(),
  status: projectStatusSchema,
  priority: prioritySchema,
  currentPhase: phaseSchema.nullable(),
  startedOn: z.string().nullable(),
  targetOn: z.string().nullable(),
  createdAt: z.string(),
  updatedAt: z.string(),
});
export type Project = z.infer<typeof projectSchema>;

export const projectListItemSchema = projectSchema.extend({
  workspaceName: z.string(),
  providerId: z.string(),
  isActive: z.boolean(),
  openTasks: z.number().int().nonnegative(),
});
export type ProjectListItem = z.infer<typeof projectListItemSchema>;

export const projectFilterSchema = z.object({
  workspaceId: z.string().optional(),
  status: projectStatusSchema.optional(),
  search: z.string().optional(),
});
export type ProjectFilter = z.infer<typeof projectFilterSchema>;

const projectFieldsInput = {
  description: descriptionSchema,
  currentPhase: phaseSchema.nullable().optional(),
  startedOn: optionalDateSchema,
  targetOn: optionalDateSchema,
};

export const createProjectInputSchema = z.object({
  workspaceId: z.string().min(1),
  name: entityNameSchema,
  priority: prioritySchema.optional(),
  ...projectFieldsInput,
});
export type CreateProjectInput = z.input<typeof createProjectInputSchema>;

export const updateProjectInputSchema = z.object({
  name: entityNameSchema,
  priority: prioritySchema,
  ...projectFieldsInput,
});
export type UpdateProjectInput = z.input<typeof updateProjectInputSchema>;

export const activeProjectSchema = z.object({
  workspaceId: z.string(),
  activeProjectId: z.string().nullable(),
});
export type ActiveProject = z.infer<typeof activeProjectSchema>;

export const noteSchema = z.object({
  id: z.string(),
  projectId: z.string(),
  kind: noteKindSchema,
  bodyMd: z.string(),
  createdAt: z.string(),
  updatedAt: z.string(),
});
export type Note = z.infer<typeof noteSchema>;

export const noteInputSchema = z.object({ kind: noteKindSchema, bodyMd: noteBodySchema });
export type NoteInput = z.input<typeof noteInputSchema>;

export const activityEventSchema = z.object({
  id: z.string(),
  workspaceId: z.string().nullable(),
  projectId: z.string().nullable(),
  entityType: z.string(),
  entityId: z.string().nullable(),
  eventType: z.string(),
  payloadJson: z.string().nullable(),
  occurredAt: z.string(),
});
export type ActivityEvent = z.infer<typeof activityEventSchema>;

export const projectOverviewSchema = z.object({
  project: projectSchema,
  workspace: z.object({ id: z.string(), name: z.string(), providerId: z.string() }),
  isActive: z.boolean(),
  sprint: z
    .object({
      id: z.string(),
      number: z.number().int(),
      name: z.string(),
      goal: z.string().nullable(),
      startOn: z.string().nullable(),
      endOn: z.string().nullable(),
      totalTasks: z.number().int(),
      doneTasks: z.number().int(),
      completionPercent: z.number().int().min(0).max(100),
    })
    .nullable(),
  tasks: z.object({
    todo: z.number().int(),
    inProgress: z.number().int(),
    blocked: z.number().int(),
    done: z.number().int(),
    total: z.number().int(),
    open: z.number().int(),
  }),
  nextAction: z.string().nullable(),
  lastSession: z
    .object({
      startedAt: z.string(),
      endedAt: z.string(),
      summary: z.string().nullable(),
      nextAction: z.string().nullable(),
      durationSeconds: z.number().int().nonnegative(),
    })
    .nullable(),
  repositoryPath: z.string().nullable(),
});
export type ProjectOverview = z.infer<typeof projectOverviewSchema>;

export const workspaceDetailSchema = z.object({
  workspace: workspaceSchema,
  activeProjectId: z.string().nullable(),
  projectCount: z.number().int().nonnegative(),
  hasRunningSession: z.boolean(),
});
export type WorkspaceDetail = z.infer<typeof workspaceDetailSchema>;
