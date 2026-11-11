import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { Markdown } from './Markdown';

describe('Markdown', () => {
  it('renders common formatting', () => {
    render(<Markdown>{'# Title\n\n- one\n- **two**\n\n`code`'}</Markdown>);
    expect(screen.getByRole('heading', { name: 'Title' })).toBeInTheDocument();
    expect(screen.getAllByRole('listitem')).toHaveLength(2);
    expect(screen.getByText('two').tagName).toBe('STRONG');
    expect(screen.getByText('code').tagName).toBe('CODE');
  });

  it('shows raw HTML as text instead of running it', () => {
    const { container } = render(
      <Markdown>
        {'<script>window.hacked = 1</script>\n\n<img src=x onerror="window.hacked = 2">'}
      </Markdown>,
    );
    expect(container.querySelector('script')).toBeNull();
    expect(container.querySelector('img')).toBeNull();
    expect(container.querySelector('[onerror]')).toBeNull();
    expect((window as unknown as { hacked?: number }).hacked).toBeUndefined();
  });

  it('never creates a navigating link, including javascript: URLs', () => {
    const { container } = render(
      <Markdown>
        {'[docs](https://example.com/a) and [bad](javascript:alert(1)) and <https://auto.example>'}
      </Markdown>,
    );
    expect(container.querySelector('a')).toBeNull();
    expect(screen.getByText('docs')).toBeInTheDocument();
    expect(screen.getByText('(https://example.com/a)')).toBeInTheDocument();
    expect(container.innerHTML).not.toMatch(/href=/);
  });

  it('does not load images', () => {
    const { container } = render(<Markdown>{'![diagram](https://example.com/x.png)'}</Markdown>);
    expect(container.querySelector('img')).toBeNull();
    expect(screen.getByText('[image: diagram]')).toBeInTheDocument();
  });
});
