import {
  Activity,
  Gauge,
  HeartPulse,
  LayoutDashboard,
  ListChecks,
  MonitorSmartphone,
  FolderKanban,
  Settings,
  Timer,
  type LucideIcon,
} from 'lucide-react';

export interface NavItem {
  path: string;
  label: string;
  icon: LucideIcon;
  description: string;
  /** Story that delivers the real page. */
  story: string;
}

export interface NavGroup {
  label: string;
  items: NavItem[];
}

export const NAV_GROUPS: NavGroup[] = [
  {
    label: 'Workspace',
    items: [
      {
        path: '/overview',
        label: 'Overview',
        icon: LayoutDashboard,
        description: 'Workspace cards, active sessions and project status.',
        story: 'US-0807',
      },
      {
        path: '/profiles',
        label: 'Profiles',
        icon: MonitorSmartphone,
        description: 'Chrome profiles assigned to AI workspaces.',
        story: 'US-0206',
      },
      {
        path: '/projects',
        label: 'Projects',
        icon: FolderKanban,
        description: 'Independent projects for each workspace.',
        story: 'US-0302',
      },
      {
        path: '/sessions',
        label: 'Sessions',
        icon: Timer,
        description: 'Manual work sessions and history.',
        story: 'US-0505',
      },
      {
        path: '/activity',
        label: 'Activity',
        icon: Activity,
        description: 'Recent events across workspaces.',
        story: 'US-0507b',
      },
    ],
  },
  {
    label: 'Manage',
    items: [
      {
        path: '/tasks',
        label: 'Tasks',
        icon: ListChecks,
        description: 'Backlog and sprint tasks in List and Kanban views.',
        story: 'US-0404',
      },
      {
        path: '/quota-history',
        label: 'Quota History',
        icon: Gauge,
        description: 'Quota events and reset history.',
        story: 'US-0711',
      },
    ],
  },
  {
    label: 'System',
    items: [
      {
        path: '/diagnostics',
        label: 'Diagnostics',
        icon: HeartPulse,
        description: 'Chrome, native host and database health.',
        story: 'US-0110',
      },
      {
        path: '/settings',
        label: 'Settings',
        icon: Settings,
        description: 'Theme, Chrome, Git, notifications and backups.',
        story: 'US-0808',
      },
    ],
  },
];

export const ALL_NAV_ITEMS: NavItem[] = NAV_GROUPS.flatMap((g) => g.items);
