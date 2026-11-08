import type {
  AppInfo,
  ChromePaths,
  ChromeProfileEntry,
  ChromeStatus,
  Provider,
  RegisterWorkspaceInput,
  Setting,
  UpdateWorkspaceInput,
  Workspace,
} from '@awm/shared-validation';

export type {
  AppInfo,
  ChromePaths,
  ChromeProfileEntry,
  ChromeStatus,
  Provider,
  RegisterWorkspaceInput,
  Setting,
  UpdateWorkspaceInput,
  Workspace,
};

/** Everything the UI may ask the native side. Components depend on this, never on Tauri directly. */
export interface Services {
  getAppInfo(): Promise<AppInfo>;
  listProviders(): Promise<Provider[]>;
  getSetting(key: string): Promise<Setting | null>;
  /** `value` is serialized to JSON. */
  setSetting(key: string, value: unknown): Promise<Setting>;

  /** Chrome location, discovered profiles joined with registered workspaces, and problems. */
  getChromeStatus(): Promise<ChromeStatus>;
  getChromePaths(): Promise<ChromePaths>;
  /** Empty or null values clear the user-chosen path. */
  setChromePaths(paths: ChromePaths): Promise<void>;
  /** Opens an existing profile; rejects with a specific code if Chrome or the profile is missing. */
  launchChromeProfile(profileDirectory: string): Promise<void>;

  listWorkspaces(): Promise<Workspace[]>;
  registerWorkspace(input: RegisterWorkspaceInput): Promise<Workspace>;
  updateWorkspace(id: string, input: UpdateWorkspaceInput): Promise<Workspace>;
}

/** Mirrors the Rust `CommandError`: a stable code plus a message. */
export class ServiceError extends Error {
  readonly code: string;
  constructor(code: string, message: string) {
    super(message);
    this.name = 'ServiceError';
    this.code = code;
  }
}

export function toServiceError(error: unknown): ServiceError {
  if (error instanceof ServiceError) return error;
  if (typeof error === 'object' && error !== null && 'code' in error && 'message' in error) {
    const { code, message } = error as { code: unknown; message: unknown };
    return new ServiceError(String(code), String(message));
  }
  return new ServiceError('unknown', error instanceof Error ? error.message : String(error));
}
