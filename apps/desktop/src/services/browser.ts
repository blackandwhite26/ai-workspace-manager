import {
  chromeProfileDirectorySchema,
  createProjectInputSchema,
  entityNameSchema,
  jsonValueSchema,
  noteInputSchema,
  projectStatusSchema,
  settingKeySchema,
  updateProjectInputSchema,
  type ActivityEvent,
  type ChromePaths,
  type ChromeStatus,
  type Note,
  type Project,
  type ProjectListItem,
  type Provider,
  type Setting,
  type Workspace,
} from '@awm/shared-validation';
import { ServiceError, type Services } from './types';

const PROVIDERS: Provider[] = [
  ['claude', 'Claude', ['claude.ai']],
  ['chatgpt', 'ChatGPT', ['chatgpt.com', 'chat.openai.com']],
  ['deepseek', 'DeepSeek', ['chat.deepseek.com']],
  ['grok', 'Grok', ['grok.com']],
  ['gemini', 'Gemini', ['gemini.google.com']],
  ['perplexity', 'Perplexity', ['www.perplexity.ai']],
  ['custom', 'Custom provider', []],
].map(([id, name, supportedDomains]) => ({
  id: id as string,
  name: name as string,
  supportedDomains: supportedDomains as string[],
  isBuiltin: true,
}));

/** Sample Chrome profiles shown in the browser preview (two share a display name on purpose). */
const SAMPLE_PROFILES = [
  {
    directory: 'Default',
    displayName: 'Personal',
    userName: 'me@example.com',
    avatarIndex: 26,
    isLastUsed: true,
  },
  {
    directory: 'Profile 1',
    displayName: 'Work',
    userName: null,
    avatarIndex: 3,
    isLastUsed: false,
  },
  {
    directory: 'Profile 2',
    displayName: 'Work',
    userName: null,
    avatarIndex: 5,
    isLastUsed: false,
  },
] as const;

function reject(code: string, message: string): Promise<never> {
  return Promise.reject(new ServiceError(code, message));
}

/**
 * Used when the UI runs in a plain browser (pnpm dev) or in tests. There is no native side:
 * everything lives in memory and is lost on reload. It enforces the same rules as the real core.
 */
export function createBrowserServices(): Services {
  const settings = new Map<string, Setting>();
  const workspaces: Workspace[] = [];
  let paths: ChromePaths = { executable: null, userDataDir: null };
  let counter = 0;
  const archivedWorkspaces = new Set<string>();
  const projects: Project[] = [];
  const deletedProjects = new Set<string>();
  const activeByWorkspace = new Map<string, string | null>();
  const notes: Note[] = [];
  const events: ActivityEvent[] = [];
  const nextId = (prefix: string) => `${prefix}-${++counter}`;
  const liveWorkspaces = () => workspaces.filter((w) => !archivedWorkspaces.has(w.id));
  const liveProject = (id: string) => {
    const p = projects.find((x) => x.id === id && !deletedProjects.has(id));
    return p;
  };
  const record = (project: Project, eventType: string, payloadJson: string | null = null) => {
    events.unshift({
      id: nextId('ev'),
      workspaceId: project.workspaceId,
      projectId: project.id,
      entityType: 'project',
      entityId: project.id,
      eventType,
      payloadJson,
      occurredAt: new Date().toISOString(),
    });
  };

  const validProvider = (id: string) => PROVIDERS.some((p) => p.id === id);
  const label = (v: string | null | undefined) => (v && v.trim() ? v.trim() : null);

  return {
    getAppInfo: () =>
      Promise.resolve({ appVersion: 'browser preview', schemaVersion: 0, databasePath: '' }),
    listProviders: () => Promise.resolve(PROVIDERS.map((p) => ({ ...p }))),

    getSetting: (key) => {
      if (!settingKeySchema.safeParse(key).success)
        return reject('validation', 'Invalid setting key');
      return Promise.resolve(settings.get(key) ?? null);
    },
    setSetting: (key, value) => {
      const valueJson = JSON.stringify(value);
      if (!settingKeySchema.safeParse(key).success)
        return reject('validation', 'Invalid setting key');
      if (valueJson === undefined || !jsonValueSchema.safeParse(valueJson).success) {
        return reject('validation', 'Invalid setting value');
      }
      const saved: Setting = {
        key,
        valueJson,
        trust: 'local',
        updatedAt: new Date().toISOString(),
      };
      settings.set(key, saved);
      return Promise.resolve(saved);
    },

    getChromeStatus: () => {
      const status: ChromeStatus = {
        executable: {
          path: 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
          source: 'program_files',
        },
        executableProblem: null,
        userDataDir: {
          path: 'C:\\Users\\you\\AppData\\Local\\Google\\Chrome\\User Data',
          localState: '',
          isCustom: false,
        },
        userDataProblem: null,
        profiles: SAMPLE_PROFILES.map((p) => {
          const w = liveWorkspaces().find((x) => x.chromeProfileDirectory === p.directory);
          return {
            ...p,
            existsOnDisk: true,
            duplicateDisplayName:
              SAMPLE_PROFILES.filter((o) => o.displayName === p.displayName).length > 1,
            workspace: w ? { id: w.id, name: w.name, providerId: w.providerId } : null,
          };
        }),
        missingProfiles: [],
        warnings: [],
      };
      return Promise.resolve(status);
    },
    getChromePaths: () => Promise.resolve({ ...paths }),
    setChromePaths: (next) => {
      paths = { executable: label(next.executable), userDataDir: label(next.userDataDir) };
      return Promise.resolve();
    },
    launchChromeProfile: (dir) => {
      if (!chromeProfileDirectorySchema.safeParse(dir).success) {
        return reject('chrome_invalid_profile_name', 'invalid Chrome profile name');
      }
      return Promise.resolve();
    },

    listWorkspaces: () => Promise.resolve(liveWorkspaces().map((w) => ({ ...w }))),
    registerWorkspace: (input) => {
      const name = entityNameSchema.safeParse(input.name);
      if (!name.success) return reject('validation', 'Invalid name');
      if (!chromeProfileDirectorySchema.safeParse(input.chromeProfileDirectory).success) {
        return reject('validation', 'Invalid Chrome profile');
      }
      if (!validProvider(input.providerId)) return reject('validation', 'Unknown provider');
      const existing = workspaces.find(
        (w) => w.chromeProfileDirectory === input.chromeProfileDirectory,
      );
      if (existing) {
        return reject(
          'conflict',
          `Chrome profile '${input.chromeProfileDirectory}' is already assigned to '${existing.name}'`,
        );
      }
      const now = new Date().toISOString();
      const workspace: Workspace = {
        id: `preview-${++counter}`,
        name: name.data,
        providerId: input.providerId,
        providerAccountLabel: label(input.accountLabel),
        planTier: null,
        chromeProfileDirectory: input.chromeProfileDirectory,
        chromeProfileName: label(input.chromeProfileName),
        isEnabled: true,
        monitoringEnabled: true,
        createdAt: now,
        updatedAt: now,
      };
      workspaces.push(workspace);
      activeByWorkspace.set(workspace.id, null);
      return Promise.resolve({ ...workspace });
    },
    updateWorkspace: (id, input) => {
      const name = entityNameSchema.safeParse(input.name);
      if (!name.success) return reject('validation', 'Invalid name');
      if (!validProvider(input.providerId)) return reject('validation', 'Unknown provider');
      const w = workspaces.find((x) => x.id === id);
      if (!w) return reject('not_found', `workspace ${id}`);
      Object.assign(w, {
        name: name.data,
        providerId: input.providerId,
        providerAccountLabel: label(input.accountLabel),
        updatedAt: new Date().toISOString(),
      });
      return Promise.resolve({ ...w });
    },
    getWorkspaceDetail: (id) => {
      const workspace = liveWorkspaces().find((w) => w.id === id);
      if (!workspace) return reject('not_found', `workspace ${id}`);
      return Promise.resolve({
        workspace: { ...workspace },
        activeProjectId: activeByWorkspace.get(id) ?? null,
        projectCount: projects.filter((p) => p.workspaceId === id && !deletedProjects.has(p.id))
          .length,
        hasRunningSession: false,
      });
    },
    setWorkspaceEnabled: (id, enabled) => {
      const w = liveWorkspaces().find((x) => x.id === id);
      if (!w) return reject('not_found', `workspace ${id}`);
      w.isEnabled = enabled;
      w.updatedAt = new Date().toISOString();
      return Promise.resolve({ ...w });
    },
    archiveWorkspace: (id) => {
      if (!liveWorkspaces().some((w) => w.id === id)) return reject('not_found', `workspace ${id}`);
      archivedWorkspaces.add(id);
      return Promise.resolve();
    },

    listProjects: (filter) => {
      const needle = filter?.search?.trim().toLowerCase() ?? '';
      const items: ProjectListItem[] = [];
      for (const w of liveWorkspaces()) {
        if (filter?.workspaceId && filter.workspaceId !== w.id) continue;
        const mine = projects
          .filter((p) => p.workspaceId === w.id && !deletedProjects.has(p.id))
          .filter((p) => (filter?.status ? p.status === filter.status : p.status !== 'archived'))
          .filter(
            (p) => !needle || `${p.name} ${p.description ?? ''}`.toLowerCase().includes(needle),
          )
          .sort((a, b) => a.name.localeCompare(b.name, undefined, { sensitivity: 'base' }));
        for (const p of mine) {
          items.push({
            ...p,
            workspaceName: w.name,
            providerId: w.providerId,
            isActive: activeByWorkspace.get(w.id) === p.id,
            openTasks: 0,
          });
        }
      }
      return Promise.resolve(items);
    },
    getProject: (id) => {
      const p = liveProject(id);
      return p ? Promise.resolve({ ...p }) : reject('not_found', `project ${id}`);
    },
    createProject: (input) => {
      const parsed = createProjectInputSchema.safeParse(input);
      if (!parsed.success)
        return reject('validation', parsed.error.issues[0]?.message ?? 'Invalid project');
      const ws = liveWorkspaces().find((w) => w.id === input.workspaceId);
      if (!ws) return reject('not_found', `workspace ${input.workspaceId}`);
      const { name, startedOn, targetOn } = parsed.data;
      if (startedOn && targetOn && targetOn < startedOn) {
        return reject('validation', 'target date must not be before the start date');
      }
      const clash = projects.some(
        (p) =>
          p.workspaceId === ws.id &&
          !deletedProjects.has(p.id) &&
          p.name.toLowerCase() === name.toLowerCase(),
      );
      if (clash)
        return reject('conflict', `A project named '${name}' already exists in ${ws.name}`);
      const now = new Date().toISOString();
      const project: Project = {
        id: nextId('project'),
        workspaceId: ws.id,
        name,
        description: label(parsed.data.description),
        status: 'active',
        priority: parsed.data.priority ?? 'medium',
        currentPhase: parsed.data.currentPhase ?? 'planning',
        startedOn: label(startedOn),
        targetOn: label(targetOn),
        createdAt: now,
        updatedAt: now,
      };
      projects.push(project);
      record(project, 'project_created');
      if (!activeByWorkspace.get(ws.id)) {
        activeByWorkspace.set(ws.id, project.id);
        record(project, 'project_activated', '{"automatic":true}');
      }
      return Promise.resolve({ ...project });
    },
    updateProject: (id, input) => {
      const parsed = updateProjectInputSchema.safeParse(input);
      if (!parsed.success)
        return reject('validation', parsed.error.issues[0]?.message ?? 'Invalid project');
      const p = liveProject(id);
      if (!p) return reject('not_found', `project ${id}`);
      const { name, startedOn, targetOn } = parsed.data;
      if (startedOn && targetOn && targetOn < startedOn) {
        return reject('validation', 'target date must not be before the start date');
      }
      const clash = projects.some(
        (o) =>
          o.id !== id &&
          o.workspaceId === p.workspaceId &&
          !deletedProjects.has(o.id) &&
          o.name.toLowerCase() === name.toLowerCase(),
      );
      if (clash)
        return reject('conflict', `A project named '${name}' already exists in this workspace`);
      Object.assign(p, {
        name,
        description: label(parsed.data.description),
        priority: parsed.data.priority,
        currentPhase: parsed.data.currentPhase ?? null,
        startedOn: label(startedOn),
        targetOn: label(targetOn),
        updatedAt: new Date().toISOString(),
      });
      record(p, 'project_updated');
      return Promise.resolve({ ...p });
    },
    setProjectStatus: (id, status) => {
      if (!projectStatusSchema.safeParse(status).success)
        return reject('validation', 'status is not a valid value');
      const p = liveProject(id);
      if (!p) return reject('not_found', `project ${id}`);
      if (p.status === status) return Promise.resolve({ ...p });
      const from = p.status;
      p.status = status;
      p.updatedAt = new Date().toISOString();
      if (status === 'archived' && activeByWorkspace.get(p.workspaceId) === p.id)
        activeByWorkspace.set(p.workspaceId, null);
      record(
        p,
        status === 'archived' ? 'project_archived' : 'project_status_changed',
        JSON.stringify({ from, to: status }),
      );
      return Promise.resolve({ ...p });
    },
    restoreProject: (id) => {
      const p = liveProject(id);
      if (!p) return reject('not_found', `project ${id}`);
      if (p.status !== 'archived')
        return reject('conflict', 'only archived projects can be restored');
      p.status = 'active';
      p.updatedAt = new Date().toISOString();
      record(p, 'project_restored');
      return Promise.resolve({ ...p });
    },
    deleteProject: (id) => {
      const p = liveProject(id);
      if (!p) return reject('not_found', `project ${id}`);
      deletedProjects.add(id);
      if (activeByWorkspace.get(p.workspaceId) === id) activeByWorkspace.set(p.workspaceId, null);
      record(p, 'project_deleted');
      return Promise.resolve();
    },
    setActiveProject: (workspaceId, projectId) => {
      if (!liveWorkspaces().some((w) => w.id === workspaceId))
        return reject('not_found', `workspace ${workspaceId}`);
      if (projectId !== null) {
        const p = liveProject(projectId);
        if (!p) return reject('not_found', `project ${projectId}`);
        if (p.workspaceId !== workspaceId)
          return reject('validation', 'project does not belong to this workspace');
        if (p.status === 'archived')
          return reject(
            'conflict',
            'Archived projects cannot be active. Restore the project first.',
          );
      }
      activeByWorkspace.set(workspaceId, projectId);
      return Promise.resolve({ workspaceId, activeProjectId: projectId });
    },
    getProjectOverview: (id) => {
      const p = liveProject(id);
      const ws = p ? liveWorkspaces().find((w) => w.id === p.workspaceId) : undefined;
      if (!p || !ws) return reject('not_found', `project ${id}`);
      return Promise.resolve({
        project: { ...p },
        workspace: { id: ws.id, name: ws.name, providerId: ws.providerId },
        isActive: activeByWorkspace.get(ws.id) === id,
        sprint: null,
        tasks: { todo: 0, inProgress: 0, blocked: 0, done: 0, total: 0, open: 0 },
        nextAction: null,
        lastSession: null,
        repositoryPath: null,
      });
    },
    getProjectHistory: (id, limit) => {
      if (!liveProject(id)) return reject('not_found', `project ${id}`);
      return Promise.resolve(events.filter((e) => e.projectId === id).slice(0, limit ?? 50));
    },
    getHandoffContext: (projectId) => {
      const p = liveProject(projectId);
      if (!p) return reject('not_found', `project ${projectId}`);
      return Promise.resolve(
        `# Project handoff: ${p.name}\nStatus: ${p.status} | Phase: ${p.currentPhase ?? 'not set'} | Priority: ${p.priority}\nNext action: not set\n`,
      );
    },

    listNotes: (projectId) => {
      if (!liveProject(projectId)) return reject('not_found', `project ${projectId}`);
      return Promise.resolve(notes.filter((n) => n.projectId === projectId).map((n) => ({ ...n })));
    },
    createNote: (projectId, input) => {
      const parsed = noteInputSchema.safeParse(input);
      if (!parsed.success)
        return reject('validation', parsed.error.issues[0]?.message ?? 'Invalid note');
      if (!liveProject(projectId)) return reject('not_found', `project ${projectId}`);
      const now = new Date().toISOString();
      const note: Note = {
        id: nextId('note'),
        projectId,
        kind: parsed.data.kind,
        bodyMd: parsed.data.bodyMd,
        createdAt: now,
        updatedAt: now,
      };
      notes.unshift(note);
      return Promise.resolve({ ...note });
    },
    updateNote: (id, input) => {
      const parsed = noteInputSchema.safeParse(input);
      if (!parsed.success)
        return reject('validation', parsed.error.issues[0]?.message ?? 'Invalid note');
      const index = notes.findIndex((n) => n.id === id);
      const note = notes[index];
      if (!note) return reject('not_found', `note ${id}`);
      Object.assign(note, {
        kind: parsed.data.kind,
        bodyMd: parsed.data.bodyMd,
        updatedAt: new Date().toISOString(),
      });
      notes.splice(index, 1);
      notes.unshift(note);
      return Promise.resolve({ ...note });
    },
    deleteNote: (id) => {
      const index = notes.findIndex((n) => n.id === id);
      if (index < 0) return reject('not_found', `note ${id}`);
      notes.splice(index, 1);
      return Promise.resolve();
    },
  };
}
