# ARA 2047 · Construtor de Checklist de Segurança de IA

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Sem portão, sem lançamento.**

Um agente ARA local-first. Roda só na sua máquina, com zero dependências e sem rede externa.

## O que faz

Monte um checklist de segurança pré-implantação para sistemas de IA: cobertura de controles, evidências, profundidade de testes e monitoramento decidem se cada portão abre.

## Como funciona a pontuação

Cada item recebe 0–100 como média ponderada das quatro métricas (métricas invertidas contam como `100 − valor`). Faixas: ≥80 excelente, ≥65 bom, ≥50 atenção, abaixo disso crítico. Qualquer métrica com valor efetivo abaixo de 40 é sinalizada.

Cobertura de controles 30%, Evidências 25%, Profundidade de testes 25%, Monitoramento 20%.

## Demo (determinística, offline)

`./bin/ara2047 demo` — fixed fictional data, same output every run:

| Portões de segurança | Cobertura de controles | Evidências | Profundidade de testes | Monitoramento | Score | Band |
|---|---|---|---|---|---|---|
| Data Review | 92 | 88 | 76 | 64 | **81.4** | Excelente |
| Red Team | 84 | 79 | 95 | 58 | **80.3** | Excelente |
| Access Control | 96 | 91 | 83 | 87 | **89.7** | Excelente |
| Incident Plan | 71 | 66 | 59 | 73 | **67.2** | Bom |
| Model Card | 88 | 94 | 62 | 49 | **75.2** | Bom |
| Rollback Drill | 77 | 72 | 88 | 81 | **79.3** | Bom |

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```sh
./bin/ara2047 demo
./bin/ara2047 check exemplo/items.json
./bin/ara2047 grafico assets/grafico.svg
./bin/ara2047 serve          # http://127.0.0.1:20470
./bin/ara2047 --version
```

The web interface is trilingual (EN/PT/ES) with a visible selector; English is
the default and your choice is saved in `localStorage`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2047","porta":20470}`
- `GET /api/demo` → scored demo items as JSON
- `POST /api/check` with `{"items":[{"name":"…", …metrics 0–100}]}` → scored result

## Testes

```sh
make check   # tests (incl. EN/PT/ES i18n) + deterministic chart diff + demo + example
```

## Privacidade

O servidor escuta só em `127.0.0.1`. Sem conta, sem telemetria, sem CDN, sem requisições externas: suas entradas nunca saem desta máquina.

## Limites honestos

Limites honestos: as pontuações vêm da sua autoavaliação. Este construtor não audita sistemas reais e não substitui revisão independente de segurança ou regulatória; os portões da demo são fictícios.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
