import type {
  ActiveProject,
  ActivityEvent,
  AppInfo,
  ChromePaths,
  ChromeProfileEntry,
  ChromeStatus,
  CreateProjectInput,
  Note,
  NoteInput,
  Project,
  ProjectFilter,
  ProjectListItem,
  ProjectOverview,
  ProjectStatus,
  Provider,
  RegisterWorkspaceInput,
  Setting,
  UpdateProjectInput,
  UpdateWorkspaceInput,
  Workspace,
  WorkspaceDetail,
} from '@awm/shared-validation';

export type {
  ActiveProject,
  ActivityEvent,
  AppInfo,
  ChromePaths,
  ChromeProfileEntry,
  ChromeStatus,
  CreateProjectInput,
  Note,
  NoteInput,
  Project,
  ProjectFilter,
  ProjectListItem,
  ProjectOverview,
  ProjectStatus,
  Provider,
  RegisterWorkspaceInput,
  Setting,
  UpdateProjectInput,
  UpdateWorkspaceInput,
  Workspace,
  WorkspaceDetail,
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
  getWorkspaceDetail(id: string): Promise<WorkspaceDetail>;
  setWorkspaceEnabled(id: string, enabled: boolean): Promise<Workspace>;
  /** Archives (never deletes) a workspace; refused while a session is running. */
  archiveWorkspace(id: string): Promise<void>;

  listProjects(filter?: ProjectFilter): Promise<ProjectListItem[]>;
  getProject(id: string): Promise<Project>;
  /** A workspace's first project becomes its active project automatically. */
  createProject(input: CreateProjectInput): Promise<Project>;
  updateProject(id: string, input: UpdateProjectInput): Promise<Project>;
  setProjectStatus(id: string, status: ProjectStatus): Promise<Project>;
  restoreProject(id: string): Promise<Project>;
  /** Soft delete. The caller is expected to have asked for confirmation. */
  deleteProject(id: string): Promise<void>;
  /** Pass null to clear. Rejected while a session is running. */
  setActiveProject(workspaceId: string, projectId: string | null): Promise<ActiveProject>;
  getProjectOverview(id: string): Promise<ProjectOverview>;
  getProjectHistory(id: string, limit?: number): Promise<ActivityEvent[]>;
  /** Plain text for pasting into a new AI conversation. */
  getHandoffContext(projectId: string): Promise<string>;

  listNotes(projectId: string): Promise<Note[]>;
  createNote(projectId: string, input: NoteInput): Promise<Note>;
  updateNote(id: string, input: NoteInput): Promise<Note>;
  deleteNote(id: string): Promise<void>;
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
