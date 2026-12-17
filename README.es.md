<p align="center"><img src="assets/demo.gif" alt="ARA 1271 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1271 logo" width="120"></p>

# ARA 1271 — Consultor de Reclutamiento

**Encuentra la etapa en la que tu embudo de contratación pierde candidatos — y corrígela primero, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1271/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1271 diagnostica un embudo de contratación: para cada etapa (`name`, `entered`, `passed`, `avg_days`, `waiting`) calcula la tasa de conversión, marca conversión baja / etapas lentas / colas largas, puntúa cada etapa por presión de cuello de botella (60% caída + 25% retraso + 15% cola), destaca el peor cuello de botella, da al embudo una nota de salud de 0 a 100 y recomienda mejoras concretas (ficha de evaluación estructurada, plazos por etapa, triaje de la cola, novedades a los candidatos…).

- Embudo visual con la etapa cuello de botella brillando en neón fucsia
- Nota de salud del embudo, conversión general, días promedio totales, candidatos en espera
- Recomendaciones accionables guiadas por el problema real del cuello de botella
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1271](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1271 demo
./bin/ara1271 demo --lang pt        # también: --lang es
./bin/ara1271 diagnose exemplo/funnel.json
./bin/ara1271 grafico assets/grafico.svg
./bin/ara1271 serve   # http://127.0.0.1:12710
make check
```

## Demo determinista

```text
ARA 1271 — Recruitment Consultant (demo, 2026-12-17)
- Application       480 entered ->  210 passed ( 43.8% pass,  3.2 d avg,  64 waiting)
- Screening         210 entered ->   96 passed ( 45.7% pass,  6.8 d avg,  58 waiting)  <-- BOTTLENECK
- Interview          96 entered ->   54 passed ( 56.2% pass,  9.5 d avg,  31 waiting)
- Technical test     54 entered ->   38 passed ( 70.4% pass, 12.4 d avg,  22 waiting)
- Offer              38 entered ->   29 passed ( 76.3% pass,  5.1 d avg,   7 waiting)
- Hired              29 entered ->   24 passed ( 82.8% pass,  4.0 d avg,   3 waiting)
health 61.75/100 (strained) · bottleneck Screening (score 0.4886) · overall conversion 5.0% · 41.0 total avg days · 185 waiting
recommendations: clarify_criteria, structured_scorecard, triage_queue, add_reviewers, stage_sla, candidate_updates, measure_weekly
```

## Ejemplo de entrada

Mira [`exemplo/funnel.json`](exemplo/funnel.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión:

```json
{"stages": [{"name": "Application", "entered": 480, "passed": 210, "avg_days": 3.2, "waiting": 64}, {"name": "Screening", "entered": 210, "passed": 96, "avg_days": 6.8, "waiting": 58}]}
```

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1271","porta":12710}` |
| GET | `/api/demo` | diagnóstico de la demo determinista |
| POST | `/api/diagnose` | diagnostica `{"stages":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

Las pruebas cubren las matemáticas del núcleo, marcas/recomendaciones, casos de error, el gráfico determinista, la página trilingüe (mismo conjunto de claves i18n en EN/PT/ES, selector de idioma, preferencia guardada) y los tres READMEs enlazados.

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos de contratación nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un diagnóstico local a partir de números que aportas. **No** sustituye a un profesional de RR. HH. y no garantiza ninguna contratación. Nunca decide sobre personas: las decisiones de contratación son humanas y deben respetar la ley y las normas antidiscriminación. Trata la nota de salud y las recomendaciones como punto de partida para una conversación, no como un veredicto sobre candidatos o etapas.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
