# ARA 2047 · AI Safety Checklist Builder

[Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**No gate, no launch.**

A local-first ARA agent. It runs only on your machine, with zero dependencies and no external network.

## What it does

Build a pre-deployment safety checklist for AI systems: control coverage, evidence, testing depth and monitoring decide whether each gate opens.

## How scoring works

Each item is scored 0–100 as a weighted mean of its four metrics (inverted metrics count as `100 − value`). Bands: ≥80 excellent, ≥65 good, ≥50 watch, below that critical. Any metric whose effective value is under 40 is flagged.

Control coverage 30%, Evidence 25%, Testing depth 25%, Monitoring 20%.

## Demo (deterministic, offline)

`./bin/ara2047 demo` — fixed fictional data, same output every run:

| Safety gates | Control coverage | Evidence | Testing depth | Monitoring | Score | Band |
|---|---|---|---|---|---|---|
| Data Review | 92 | 88 | 76 | 64 | **81.4** | Excellent |
| Red Team | 84 | 79 | 95 | 58 | **80.3** | Excellent |
| Access Control | 96 | 91 | 83 | 87 | **89.7** | Excellent |
| Incident Plan | 71 | 66 | 59 | 73 | **67.2** | Good |
| Model Card | 88 | 94 | 62 | 49 | **75.2** | Good |
| Rollback Drill | 77 | 72 | 88 | 81 | **79.3** | Good |

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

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

## Tests

```sh
make check   # tests (incl. EN/PT/ES i18n) + deterministic chart diff + demo + example
```

## Privacy

The server binds only to `127.0.0.1`. No account, no telemetry, no CDN, no external requests: your inputs never leave this machine.

## Honest limits

Honest limits: checklist scores come from your self-assessment. This builder does not audit real systems and does not replace independent safety, security or regulatory review; demo gates are fictional.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
