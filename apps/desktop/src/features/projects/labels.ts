import type { Phase, Priority, ProjectStatus } from '@awm/shared-validation';

const words = (s: string) => {
  const text = s.replace(/_/g, ' ');
  return text.charAt(0).toUpperCase() + text.slice(1);
};

export const phaseLabel = (p: Phase): string => words(p);
export const priorityLabel = (p: Priority): string => words(p);
export const statusLabel = (s: ProjectStatus): string => words(s);
