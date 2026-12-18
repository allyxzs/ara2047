# ARA 2047 · Constructor de Checklist de Seguridad de IA

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Sin puerta, no hay lanzamiento.**

Un agente ARA local-first. Se ejecuta solo en tu máquina, con cero dependencias y sin red externa.

## Qué hace

Crea una lista de seguridad previa al despliegue para sistemas de IA: cobertura de controles, evidencia, profundidad de pruebas y monitoreo deciden si cada puerta se abre.

## Cómo funciona la puntuación

Cada elemento recibe 0–100 como media ponderada de sus cuatro métricas (las invertidas cuentan como `100 − valor`). Bandas: ≥80 excelente, ≥65 bueno, ≥50 atención, por debajo crítico. Toda métrica con valor efectivo bajo 40 se marca.

Cobertura de controles 30%, Evidencia 25%, Profundidad de pruebas 25%, Monitoreo 20%.

## Demo (determinista, sin conexión)

`./bin/ara2047 demo` — fixed fictional data, same output every run:

| Puertas de seguridad | Cobertura de controles | Evidencia | Profundidad de pruebas | Monitoreo | Score | Band |
|---|---|---|---|---|---|---|
| Data Review | 92 | 88 | 76 | 64 | **81.4** | Excelente |
| Red Team | 84 | 79 | 95 | 58 | **80.3** | Excelente |
| Access Control | 96 | 91 | 83 | 87 | **89.7** | Excelente |
| Incident Plan | 71 | 66 | 59 | 73 | **67.2** | Bueno |
| Model Card | 88 | 94 | 62 | 49 | **75.2** | Bueno |
| Rollback Drill | 77 | 72 | 88 | 81 | **79.3** | Bueno |

## Captura de pantalla

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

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

## Pruebas

```sh
make check   # tests (incl. EN/PT/ES i18n) + deterministic chart diff + demo + example
```

## Privacidad

El servidor escucha solo en `127.0.0.1`. Sin cuenta, sin telemetría, sin CDN, sin solicitudes externas: tus entradas nunca salen de esta máquina.

## Límites honestos

Límites honestos: las puntuaciones vienen de tu autoevaluación. Este constructor no audita sistemas reales y no reemplaza la revisión independiente de seguridad o regulatoria; las puertas de la demo son ficticias.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
