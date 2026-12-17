<p align="center"><img src="assets/demo.gif" alt="ARA 1271 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1271 logo" width="120"></p>

# ARA 1271 — Consultor de Recrutamento

**Encontre a etapa em que seu funil de contratação perde candidatos — e corrija ela primeiro, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1271/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1271 diagnostica um funil de contratação: para cada etapa (`name`, `entered`, `passed`, `avg_days`, `waiting`) calcula a taxa de conversão, sinaliza conversão baixa / etapas lentas / filas longas, pontua cada etapa pela pressão de gargalo (60% queda + 25% atraso + 15% fila), destaca o pior gargalo, dá ao funil uma nota de saúde de 0 a 100 e recomenda melhorias concretas (ficha de avaliação estruturada, prazos por etapa, triagem da fila, atualizações aos candidatos…).

- Funil visual com a etapa gargalo brilhando em neon fuchsia
- Nota de saúde do funil, conversão geral, dias médios totais, candidatos aguardando
- Recomendações acionáveis guiadas pelo problema real do gargalo
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1271](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1271 demo
./bin/ara1271 demo --lang pt        # também: --lang es
./bin/ara1271 diagnose exemplo/funnel.json
./bin/ara1271 grafico assets/grafico.svg
./bin/ara1271 serve   # http://127.0.0.1:12710
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/funnel.json`](exemplo/funnel.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline:

```json
{"stages": [{"name": "Application", "entered": 480, "passed": 210, "avg_days": 3.2, "waiting": 64}, {"name": "Screening", "entered": 210, "passed": 96, "avg_days": 6.8, "waiting": 58}]}
```

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1271","porta":12710}` |
| GET | `/api/demo` | diagnóstico da demo determinística |
| POST | `/api/diagnose` | diagnostica `{"stages":[...]}` |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

Os testes cobrem a matemática do núcleo, sinalizações/recomendações, casos de erro, o gráfico determinístico, a página trilíngue (mesmo conjunto de chaves i18n em EN/PT/ES, seletor de idioma, preferência salva) e os três READMEs linkados.

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados de contratação nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um diagnóstico local a partir de números que você fornece. **Não** substitui um profissional de RH e não garante nenhuma contratação. Nunca decide sobre pessoas: decisões de contratação são humanas e devem respeitar a lei e as regras antidiscriminação. Trate a nota de saúde e as recomendações como ponto de partida para uma conversa, não como veredito sobre candidatos ou etapas.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
