<p align="center"><img src="assets/demo.gif" alt="ARA 1103 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1103 logo" width="120"></p>

# ARA 1103 — Apoio de Sono Saudável

**Um abajur quente numa noite ameixa: checklist de desaceleração com horários a partir da hora de apagar a luz, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1103/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1103 oferece suporte prático em sono saudável: diga o horário-alvo de apagar a luz, quantos minutos você tem, o quanto está tenso/acelerado (0–10) e do que precisa hoje à noite, e ele monta uma rotina de desaceleração com horários — diminuir as luzes, desligar telas, preparar o amanhã, banho morno, alongamento leve, esvaziar a cabeça no papel, respiração lenta, leitura leve, quarto fresco — terminando na cama com o abajur apagado. As durações se ajustam para caber exatamente na sua janela, a respiração cresce com a tensão e, numa janela muito curta, os passos de menor prioridade saem em vez de tudo ficar corrido.

- Checklist com horários para marcar na página; o abajur âmbar apaga conforme você avança
- Janela recomendada a partir do seu nível de tensão, com leitura honesta: curta / suficiente / generosa
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1103](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1103 demo
./bin/ara1103 demo --lang pt
./bin/ara1103 plan exemplo/rotina.json
./bin/ara1103 grafico assets/grafico.svg
./bin/ara1103 serve   # http://127.0.0.1:11030
make check
```

## Demo determinística

```text
ARA 1103 — Apoio de Sono Saudável (demo, 2026-12-17)
- 21:45    4 min  Diminuir as luzes da casa
- 21:49    4 min  Desligar telas e deixar o celular carregando longe
- 21:53    8 min  Preparar o amanhã: roupa, bolsa e lista curta
- 22:01   12 min  Banho morno sem pressa
- 22:13    8 min  Alongamento leve, sem esforço
- 22:21    8 min  Esvaziar a cabeça no papel: pendências e preocupações
- 22:29   10 min  Respiração lenta: inspirar 4, expirar 6
- 22:39   16 min  Leitura leve em papel, luz baixa
- 22:55    3 min  Quarto fresco, escuro e silencioso
- 22:58    2 min  Na cama, abajur apagado
desaceleração 21:45 → apagar a luz 23:00 · 75 min (recomendado 72 min, enough)
```

## Exemplo de entrada

Veja [`exemplo/rotina.json`](exemplo/rotina.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline:

```json
{"bedtime": "23:00", "minutes": 75, "tension": 7, "needs": ["screens_off", "prep_tomorrow", "warm_shower", "journal", "breathing", "reading", "cool_room"]}
```

Necessidades aceitas: `screens_off`, `prep_tomorrow`, `warm_shower`, `warm_drink`, `stretching`, `journal`, `breathing`, `reading`, `cool_room`. Minutos de 15 a 240, tensão de 0 a 10.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1103","porta":11030}` |
| GET | `/api/demo` | plano de desaceleração da demo determinística |
| POST | `/api/plan` | monta um plano a partir de `{"bedtime":"23:00","minutes":75,"tension":7,"needs":[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Isto é apoio prático de desaceleração a partir do que você informa — um organizador de rotina, não orientação médica. **Não** faz diagnóstico algum (sem avaliação de insônia, apneia ou outro distúrbio do sono) e **não** substitui um profissional de saúde. Se os problemas de sono persistirem — ronco alto, pausas na respiração durante o sono ou semanas de insônia — procure um médico.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
