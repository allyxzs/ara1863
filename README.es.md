<p align="center"><img src="assets/demo.gif" alt="ARA 1863 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1863 logo" width="120"></p>

# ARA 1863 — Historic Roads Atlas

**Carreteras antiguas y rutas históricas — edad, densidad patrimonial y qué preservar primero.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1863/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1863 hace atlas de carreteras históricas: calcula la edad de cada carretera, sitios patrimoniales por 100 km, tiempo realista de conducción por superficie (asfalto, grava o tierra) y una puntuación de prioridad de preservación por densidad, estado y edad.

- Héroe de señal antigua: haz clic en una tabla para inspeccionar una carretera
- Prioridad de preservación por densidad patrimonial, estado y edad
- Tiempo de conducción por superficie, avisos de mal estado y tramos de tierra
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1863](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1863 demo
./bin/ara1863 roads exemplo/roads.json
./bin/ara1863 grafico assets/grafico.svg
./bin/ara1863 serve   # http://127.0.0.1:18630
make check
```

## Demo determinista

```text
ARA 1863 — Historic Roads Atlas (demo, 2026-12-18)
- Old Salt Route             1903 · age 123 y · 268 km · drive 14.9 h · 10.8 sites/100km · cond 2/5 · priority 34.8
- Royal Ridge Road           1877 · age 149 y · 412 km · drive 13.7 h · 9.2 sites/100km · cond 2/5 · priority 31.9
- Coastal Post Road          1926 · age 100 y · 356 km · drive 6.5 h · 6.7 sites/100km · cond 4/5 · priority 20.4
- Imperial Stone Highway     1898 · age 128 y · 890 km · drive 16.2 h · 3.5 sites/100km · cond 3/5 · priority 17.3
- Desert Telegraph Road      1911 · age 115 y · 624 km · drive 34.7 h · 2.7 sites/100km · cond 3/5 · priority 15.6
- Forest Timber Road         1948 · age 78 y · 290 km · drive 9.7 h · 3.1 sites/100km · cond 5/5 · priority 10.0
6 roads · 2840 km of old road · oldest 1877 · 148 heritage sites · avg priority 21.7
warnings: warn_condition, warn_long, warn_dirt
```

## Entrada de ejemplo

Consulta [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1863","porta":18630}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/roads` | puntuar carreteras históricas (JSON) |

## Pruebas

```bash
make check
```

Las pruebas cubren el núcleo de dominio, la API HTTP y la interfaz trilingüe (diccionarios EN/PT/ES con claves idénticas, selector de idioma, tres README enlazados).

## Privacidad

Todo se ejecuta en tu máquina: el servidor escucha solo en `127.0.0.1`, sin telemetría, sin CDN y sin llamadas de red externas. Tus datos nunca salen del ordenador.

## Límites honestos

Solo ayuda de atlas, a partir de los datos que introduces: el estado de la carretera, los cierres y los listados patrimoniales cambian y algunos tramos pueden ser privados o inseguros — no busca datos viales en vivo, consulta fuentes oficiales y respeta las normas locales de acceso.

## Licencia

MIT — consulta [LICENSE](LICENSE).
