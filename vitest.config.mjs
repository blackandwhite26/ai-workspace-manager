import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    projects: [
      {
        test: {
          name: 'node',
          include: ['packages/*/tests/**/*.test.ts', 'scripts/**/*.test.mjs'],
        },
      },
      'apps/desktop/vitest.config.ts',
    ],
    coverage: {
      provider: 'v8',
      reporter: ['text', 'html'],
      include: ['packages/*/src/**', 'scripts/lib/**', 'apps/desktop/src/**'],
      exclude: ['**/*.test.*', 'apps/desktop/src/main.tsx'],
    },
  },
});
