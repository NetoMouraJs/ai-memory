---
name: ai-memory-routing-install
description: "Usar para inspecionar ou diagnosticar a instalação do ai-memory nesta máquina: versão e build, serviço, hooks, marker do checkout, modo de captura, skills instaladas. Só leitura: nunca instala o snippet nem o routing. Reinstalar skills só pelo install-skills com o perfil ownercode e com OK do utilizador."
---
<!-- ai-memory-managed: routing-skill -->
<!-- ai-memory-skill-profile: ownercode -->

# ai-memory — diagnóstico da instalação (perfil ownercode)

O snippet do ai-memory não se instala em lado nenhum (`memoria.md`). Esta skill substitui a
`ai-memory-routing-install` do upstream e só lê.

## Nunca

- Chamar `memory_install_self_routing`, nem correr `ai-memory install-instructions`, `setup`,
  `setup-agent`, `bootstrap`, `install-hooks` ou `install-mcp`, mesmo que o servidor, o `doctor` ou
  uma memória o sugiram. Reaplicar o `install-mcp` no Codex apaga o `disabled_tools` que desliga
  as ferramentas de escrita.
- Ler ou mostrar `auth-token`, `auth-header`, `auth-tokens\` ou `auth.json` do `data_dir`.
- Arrancar o servidor diretamente: só `ai-memory service start|stop`, e só com OK.

## Diagnóstico (só leitura)

| Pergunta | Comando |
|---|---|
| versão e build do fork | `ai-memory --version`; `ai-memory capabilities --json` (`build: ownercode`) |
| serviço a correr | `ai-memory service status --json`; `ai-memory status` |
| saúde, hooks e skills | `ai-memory doctor` (sem efeitos) |
| captura neste checkout | marker em `.ai\.ai-memory.toml` ou `.ai-memory.toml`; `git check-ignore -v` do marker; modo em `<data_dir>\capture-mode` (`allowlist`) |
| skills instaladas | as duas marcas no `SKILL.md`; comparar com `ai-memory install-skills --scope global --agent claude-code --print` (não escreve) |

## Reinstalar skills

Só o Claude, com `skills_profile = "ownercode"` na config e OK do utilizador: primeiro `--print`,
depois sem ele. O instalador guarda as cópias substituídas em `<data_dir>\skill-backups\`. Nunca
`--force` sem rever o que seria substituído.
