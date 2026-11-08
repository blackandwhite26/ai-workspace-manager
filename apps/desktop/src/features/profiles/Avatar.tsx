/** Chrome's own avatar images are not reachable from here, so show initials on a stable color. */
export function Avatar({ name, index }: { name: string; index: number | null }) {
  const initials = [...name.trim()].slice(0, 2).join('').toUpperCase() || '?';
  const hue = ((index ?? [...name].reduce((a, c) => a + c.codePointAt(0)!, 0)) * 47) % 360;
  return (
    <span
      aria-hidden="true"
      className="inline-flex size-8 items-center justify-center rounded-full text-xs font-semibold text-white"
      style={{ backgroundColor: `hsl(${hue} 45% 38%)` }}
    >
      {initials}
    </span>
  );
}
