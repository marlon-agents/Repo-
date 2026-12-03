# DESIGN.md — shadowdiff

Status: Fase 0/1 concluídas (core funcionando) · Nome do crate: `shadowdiff`
(`parity` e `shadow-diff` já existem no crates.io)

## 1. O que é (em 5 frases)

`shadowdiff` é um crate Rust que roda duas implementações (a original e a nova) com a
mesma entrada, compara as saídas normalizadas e registra cada divergência com um
fingerprint que agrupa bugs. A implementação original sempre é a que responde; a nova
roda em modo shadow. O objetivo é dar a devs comuns, em qualquer migração, a mesma
técnica de verificação que a Anthropic usou ao migrar a Messages API de Python para
Rust. Tudo é local: nenhum dado sai da máquina. Um servidor MCP embutido (planejado)
permitirá a um agente de código investigar e corrigir os mismatches.

## 2. Problema e motivação

- Ferramentas antigas de shadowing (ex.: Scientist do GitHub) estão desatualizadas.
- O post da Anthropic (25/11/2026) validou o método em produção.
- O que existe hoje ou é acoplado a outro produto (rust-anything), ou é corporativo
  (Bosun Parity), ou é só teoria (freeCodeCamp, daily.dev).
- Gap: um harness standalone, fácil de adotar, que resolve por padrão os casos
  difíceis.

## 3. Requisitos extraídos do case da Anthropic

| # | Técnica no case Anthropic | Status |
|---|---------------------------|--------|
| R1 | Rodar original e nova com a mesma entrada, retornando sempre a da original | ✅ core (Fase 1) |
| R2 | Comparar saída em checkpoints por etapa | ⚠️ Fase 2: `first_mismatch()`; relatório completo na Fase 2+ |
| R3 | Fingerprint de cada diff para agrupar um mesmo bug entre milhares de registros | ✅ core (Fase 1) |
| R4 | Normalização antes de comparar (JSON canônico, ordem de chaves) + tolerâncias por path | ✅ Fase 2 (`.tolerate(...)`) |
| R5 | Replay de recurso não-determinístico (roda 1x, ambas as versões recebem o mesmo valor via tupla de input) | ✅ Fase 2 (padrão coberto por teste)
| R6 | Suprimir efeitos colaterais da versão nova | ⚠️ v0.1: flag `DryRun` com aviso explícito; interceptação real na Fase 3 |
| R7 | Registrar a forma do diff, não o conteúdo sensível | ✅ paths/formatos, sem conteúdo de requisição |
| R8 | Agrupar por tipo e alertar só em tipo novo | 🔜 pós-v0.1 |
| R9 | Loop para agentes: reproduzir, corrigir, teste de regressão | 🔜 Fase 4 via MCP |
| R10 | Verificar o fix no loop externo | 🔜 pós-v0.1 |

## 4. API alvo

```rust
use shadowdiff::{shadow, SideEffects};

let report = shadow(input, legacy_fn, new_fn)
    .side_effects(SideEffects::DryRun)
    .run(); // retorna sempre a saída de legacy_fn

if report.has_mismatches() {
    for fp in report.fingerprints() {
        println!("{fp}"); // path | kind | legacy: NB | new: NB
    }
}
```

## 5. Fora de escopo no v0.1

- Comparação de concorrência/races
- Interceptação real de efeitos colaterais (DryRun avisa que não intercepta ainda)
- Coordenador com alertas (R8), loop externo (R10), UI web
- Servidor MCP

## 6. Arquitetura

- `crates/shadowdiff` (lib + CLI): comparação, normalização canônica, fingerprints,
  dry-run com aviso, binário de demo.
- Futuro: `crates/shadowdiff-mcp` com `run_parity`, `list_mismatches`,
  `get_fingerprint`, `write_regression_test`.

## 7. Roadmap

- Fase 1 ✅ core mínimo + testes
- Fase 2 ✅ tolerâncias por path (`.tolerate`), replay via tupla de input, relatório humano (`render()`) + JSON, `first_mismatch`
- Fase 3: dry-run real (R6)
- Fase 4: MCP server (R9)
- Fase 5: polimento de lançamento (README com demo, exemplos, CI)
- Fase 6: lançamento (crates.io + Show HN + r/rust)
