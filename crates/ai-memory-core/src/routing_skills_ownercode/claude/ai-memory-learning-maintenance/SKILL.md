---
name: ai-memory-learning-maintenance
description: "Usar para rever o estado do conhecimento no ai-memory: auditoria do wiki (lint em dry-run), contradições, páginas assinaladas, o que o servidor consolidou. Só leitura; serve de entrada à oc-memory-session, que propõe o que sobe para a Base com OK item a item. Nunca consolida, poda nem aplica melhorias por iniciativa própria."
---
<!-- ai-memory-managed: routing-skill -->
<!-- ai-memory-skill-profile: ownercode -->

# ai-memory — revisão do conhecimento (perfil ownercode)

O registo oficial é a Base. O que o ai-memory consolidou é histórico: só vale depois de promovido
pela `oc-memory-session`, com OK do utilizador item a item.

## Só leitura

- `memory_lint` sempre com `dry_run: true` (sem ele, escreve `_lint/report.md`).
- Páginas assinaladas como `stale`/`wrong` e o que o servidor consolidou: ler com as ferramentas da
  `ai-memory-retrieval` (`memory_recent`, `memory_query`, `memory_read_page`).
- Entregar o resultado como lista de candidatos para a `oc-memory-session`; não escrever nada.

## Só a pedido explícito do utilizador

- `memory_consolidate` e `memory_forget_sweep`: primeiro com `dry_run: true`, mostrar o resultado,
  e só com OK correr de verdade.
- `memory_feedback`: só no Claude, como na `ai-memory-retrieval`.

## Nunca

- `memory_auto_improve`: sem `[auto_improve] require_approval = true`, aplica as propostas sem
  aprovação. Esse papel é da `oc-memory-session`.
- Transformar em páginas regras de routing, instruções de instalação ou texto de prompts.
- O Codex, o Cursor e os workers não usam esta skill.
