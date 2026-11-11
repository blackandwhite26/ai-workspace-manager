import ReactMarkdown from 'react-markdown';

/**
 * Renders note text. react-markdown builds React elements and ignores raw HTML, so `<script>`
 * and `<img onerror>` appear as plain text. Links never navigate: following one would replace
 * the application in the webview, so the address is shown instead. Images are not loaded.
 */
export function Markdown({ children }: { children: string }) {
  return (
    <div className="space-y-2 break-words [&_code]:rounded [&_code]:bg-surface-2 [&_code]:px-1 [&_h1]:text-base [&_h1]:font-semibold [&_h2]:font-semibold [&_h3]:font-semibold [&_ol]:list-decimal [&_ol]:pl-5 [&_pre]:overflow-x-auto [&_pre]:rounded [&_pre]:bg-surface-2 [&_pre]:p-2 [&_ul]:list-disc [&_ul]:pl-5">
      <ReactMarkdown
        components={{
          a: ({ href, children: label }) => (
            <span className="underline decoration-dotted" title={href}>
              {label}
              {href ? <span className="text-xs text-muted"> ({href})</span> : null}
            </span>
          ),
          img: ({ alt }) => <span className="text-muted">[image{alt ? `: ${alt}` : ''}]</span>,
        }}
      >
        {children}
      </ReactMarkdown>
    </div>
  );
}
