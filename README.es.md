<p align="center"><img src="assets/demo.gif" alt="ARA 1103 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1103 logo" width="120"></p>

# ARA 1103 — Apoyo al Sueño Saludable

**Una lámpara cálida en una noche ciruela: lista de desaceleración con horarios desde tu hora de apagar la luz, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1103/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1103 ofrece apoyo práctico para un sueño saludable: dile tu hora objetivo de apagar la luz, cuántos minutos tienes, cuán tenso/acelerado te sientes (0–10) y qué necesitas esta noche, y arma una rutina de desaceleración con horarios — bajar las luces, apagar pantallas, preparar mañana, ducha tibia, estiramiento suave, vaciar la cabeza en papel, respiración lenta, lectura ligera, cuarto fresco — terminando en la cama con la lámpara apagada. Las duraciones se ajustan para encajar exactamente en tu ventana, la respiración crece con la tensión y, en una ventana muy corta, los pasos de menor prioridad salen en vez de que todo quede apurado.

- Lista con horarios para marcar en la página; la lámpara ámbar se apaga a medida que avanzas
- Ventana recomendada según tu nivel de tensión, con lectura honesta: corta / suficiente / generosa
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1103](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1103 demo
./bin/ara1103 demo --lang es
./bin/ara1103 plan exemplo/rotina.json
./bin/ara1103 grafico assets/grafico.svg
./bin/ara1103 serve   # http://127.0.0.1:11030
make check
```

## Demo determinista

```text
ARA 1103 — Apoyo al Sueño Saludable (demo, 2026-12-17)
- 21:45    4 min  Bajar las luces de casa
- 21:49    4 min  Apagar pantallas y dejar el móvil cargando lejos
- 21:53    8 min  Preparar mañana: ropa, bolso y lista corta
- 22:01   12 min  Ducha tibia sin prisa
- 22:13    8 min  Estiramiento suave, sin esfuerzo
- 22:21    8 min  Vaciar la cabeza en papel: pendientes y preocupaciones
- 22:29   10 min  Respiración lenta: inhalar 4, exhalar 6
- 22:39   16 min  Lectura ligera en papel, luz baja
- 22:55    3 min  Cuarto fresco, oscuro y silencioso
- 22:58    2 min  En la cama, lámpara apagada
desaceleración 21:45 → apagar la luz 23:00 · 75 min (recomendado 72 min, enough)
```

## Ejemplo de entrada

Mira [`exemplo/rotina.json`](exemplo/rotina.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión:

```json
{"bedtime": "23:00", "minutes": 75, "tension": 7, "needs": ["screens_off", "prep_tomorrow", "warm_shower", "journal", "breathing", "reading", "cool_room"]}
```

Necesidades aceptadas: `screens_off`, `prep_tomorrow`, `warm_shower`, `warm_drink`, `stretching`, `journal`, `breathing`, `reading`, `cool_room`. Minutos de 15 a 240, tensión de 0 a 10.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1103","porta":11030}` |
| GET | `/api/demo` | plan de desaceleración de la demo determinista |
| POST | `/api/plan` | arma un plan desde `{"bedtime":"23:00","minutes":75,"tension":7,"needs":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Corre solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Esto es apoyo práctico de desaceleración a partir de lo que indicas — un organizador de rutina, no orientación médica. **No** hace ningún diagnóstico (sin evaluación de insomnio, apnea u otro trastorno del sueño) y **no** sustituye a un profesional de salud. Si los problemas de sueño persisten — ronquidos fuertes, pausas al respirar durante el sueño o semanas de insomnio — consulta a un médico.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
