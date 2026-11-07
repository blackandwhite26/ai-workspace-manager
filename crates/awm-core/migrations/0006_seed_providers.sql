-- Domains are starting points for adapters; each is validated per provider in Spike 0 / Sprint 7C.
INSERT INTO providers (id, name, supported_domains, is_builtin) VALUES
  ('claude', 'Claude', '["claude.ai"]', 1),
  ('chatgpt', 'ChatGPT', '["chatgpt.com","chat.openai.com"]', 1),
  ('deepseek', 'DeepSeek', '["chat.deepseek.com"]', 1),
  ('grok', 'Grok', '["grok.com"]', 1),
  ('gemini', 'Gemini', '["gemini.google.com"]', 1),
  ('perplexity', 'Perplexity', '["www.perplexity.ai"]', 1),
  ('custom', 'Custom provider', '[]', 1);
