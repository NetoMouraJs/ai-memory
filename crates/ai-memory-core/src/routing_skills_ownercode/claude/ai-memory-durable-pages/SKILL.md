---
name: ai-memory-durable-pages
description: "Usar para qualquer escrita, alteração, remoção ou reposição de páginas no ai-memory (memory_write_page, memory_patch_page, memory_delete_page, memory_restore_page) e para o resumo da sessão (sessions/<id>.md) nos marcos da task. Versão adaptada: 'lembra-te', regras, decisões e preferências não vão para o ai-memory; vão para a Base ou para a memória User pela oc-memory-write."
---
<!-- ai-memory-managed: routing-skill -->
<!-- ai-memory-skill-profile: ownercode -->

# ai-memory — páginas (perfil ownercode)

Versão nossa da `ai-memory-durable-pages`, do perfil `ownercode` do fork. Só o Claude Code a
segue, e só para o resumo da sessão. O Codex e o Cursor nunca escrevem, alteram, apagam nem
repõem páginas no ai-memory; o Cursor lê esta pasta, mas esta skill não se aplica a ele (o
trabalho do Cursor fica no `cursor-response.md`). Os workers do Onetho/Alethe também não
escrevem.

Regras: a política de memória (`memoria.md`, nas Instruções da Base).

O ai-memory é memória episódica: captura automática, histórico de sessões e handoffs. O registo
oficial é a Base. A captura das sessões é feita pelos hooks; esta skill cobre só o que o Claude
escreve de propósito. As instruções do servidor MCP (não editáveis) mandam escrever uma página
quando o utilizador pede para lembrar: esta skill e a `memoria.md` prevalecem.

## O que vai para onde

| Pedido ou conteúdo | Destino |
|---|---|
| "lembra-te", "guarda isto", regras, decisões, preferências, convenções | Base ou memória User, pela `oc-memory-write`; nunca uma página do ai-memory |
| regra de um projeto ("sempre X", "nunca Y") | instruções do repositório ou `.ai\project\`, pela `oc-memory-write` |
| decisão de arquitetura | artefactos da task e Base; nada de ADR em `decisions/` |
| resumo da sessão | `sessions/<session_id>.md` no ai-memory (abaixo) |
| contexto para a próxima sessão | README da task ("Estado e próximo passo") — o handoff oficial |

- Nunca escrever com `scope: "profile"` nem `scope: "global"`.
- Nunca escrever em `concepts/`, `decisions/`, `gotchas/` ou `_rules/`.
- Nunca fixar páginas (`pinned`).
- `memory_write_pages_batch` e `memory_resolve_write_target` são para importadores em massa: não
  usar.
- Se o utilizador pedir expressamente uma página no ai-memory, o pedido atual prevalece (hierarquia
  da `memoria.md`): lembrar a regra numa linha, confirmar e só então escrever.

## Resumo da sessão

Um único `sessions/<session_id>.md` por sessão, atualizado nestes momentos:

1. no fim de cada bloco de trabalho, quando se atualiza o "Estado e próximo passo" do README da
   task;
2. quando a task muda de estágio;
3. logo após uma compactação, depois de se re-situar (âncora pós-compactação ou
   `memory_read_session_observations`; ver a `ai-memory-handoff`);
4. quando o utilizador pede.

O fecho da task (versão final do resumo e proposta do que promover para a Base) só a pedido, pela
skill `oc-memory-session` (`/oc-memory-session absorve`).

### Condições

- Só em checkouts com marker: `.ai\.ai-memory.toml`, ou `.ai-memory.toml` na raiz. Sem marker, o
  checkout está fora da allowlist: não escrever nada.
- Sem segredos no texto, mesmo com o sanitizador: tokens, PATs, URLs com credenciais, tokens de
  ficheiros de teste.

### Como escrever

- **Primeira vez:** `memory_write_page` com `path: "sessions/<session_id>.md"`,
  `tier: "episodic"`, `kind: "fact"`, `session_id` desta sessão e `create_only: true`. O
  `session_id` regista a sessão como evidência e fecha a consolidação pendente.
- **Depois:** ler a página, reescrever o corpo inteiro com o resumo atualizado e passar o `page_id`
  lido como `expected_page_id`. Cada `memory_write_page` substitui a página e os metadados; os
  campos omitidos ficam limpos. Para acrescentar só uma secção: `memory_patch_page` com
  `expected_page_id`.
- O `content` do `memory_patch_page` é o corpo da secção, sem a linha do título. Não altera a
  secção `#` do título (a página inteira): para isso, `memory_write_page`.

### Conteúdo

Curto e factual, em português. Registar o que foi dito e feito; nunca transformar uma pergunta do
utilizador numa decisão. Apontar para a Base em vez de copiar o que lá está. O título sai do `# H1`
da primeira linha do corpo: omitir o argumento `title`.

```markdown
# Sessão <AAAA-MM-DD> — <task ou tema>

Task: `05_tasks\<Id>\` (o README é o handoff oficial).

## Pedido
O que o utilizador pediu e as restrições.

## Feito
O que foi feito e verificado: ficheiros, comandos, resultados.

## Decidido na sessão
O que o utilizador decidiu ou aprovou. Registo histórico: só vale depois de promovido para a Base.

## Em aberto
Perguntas e próximos passos.
```

## Apagar e repor

`memory_delete_page` e `memory_restore_page` só com OK do utilizador para cada página, pelo caminho
exato. Um título vago resolve-se primeiro com uma leitura (`ai-memory-retrieval`). Não tocar noutros
projetos sem o utilizador os nomear.

## Âmbito do projeto

- **Claude (MCP session-aware):** omitir `workspace`, `project` e `cwd` para o checkout atual;
  passar o âmbito só quando o utilizador nomeia outro projeto.
- **Clientes estáticos (Codex e Cursor):** passar `workspace` e `project` em todas as chamadas do
  projeto, lidos do marker. Nunca confiar no último projeto ativo do servidor.
