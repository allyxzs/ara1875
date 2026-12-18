<p align="center"><img src="assets/demo.gif" alt="ARA 1875 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1875 logo" width="120"></p>

# ARA 1875 — Coastal Road Planner

**Curvas de acantilado, miradores y ventanas de marea en la carretera costera.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1875/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1875 planifica una carretera costera tramo a tramo: encadena horas de llegada desde tu salida, comprueba cada mirador con su ventana segura de marea, pondera exposición del acantilado y aparcamiento y ordena las paradas que valen el desvío.

- Dark premium dashboard with its own cliff road curve hero, accent `#38bdf8`
- Trilingual interface EN (default) / PT / ES with selector and saved preference
- CLI (`demo`, `plan`, `grafico`, `serve`, `--version`) + local JSON API
- Deterministic offline demo, zero dependencies, standard library only (Rust)

## Interfaz

![ARA 1875](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

```bash
./bin/ara1875 demo
./bin/ara1875 plan exemplo/segments.json
./bin/ara1875 grafico assets/grafico.svg
./bin/ara1875 serve   # http://127.0.0.1:18750
make check
```

## Demo determinista

```text
ARA 1875 — Coastal Road Planner (demo, 2026-12-18)
- Cliff Gate             score  70.6  wind      18 km · arrive 09:26 · tide 07–17h · viewpoint 92 · 12 parking
- Harbour Bend           score  74.6  ok        12 km · arrive 10:03 · tide 06–19h · viewpoint 78 · 40 parking
- Dune Straight          score  60.2  ok        22 km · arrive 10:34 · tide 08–16h · viewpoint 64 · 25 parking
- Lighthouse Point       score  74.3  ok        9 km · arrive 10:47 · tide 09–15h · viewpoint 97 · 8 parking
- Estuary Crossing       score  73.4  ok        15 km · arrive 11:29 · tide 07–18h · viewpoint 71 · 55 parking
Best: Harbour Bend · 76 km · 2.5 h · warnings: exposed_cliff, scarce_parking
```

## Ejemplo de entrada

See [`exemplo/segments.json`](exemplo/segments.json). Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Edita el JSON y pásalo al comando `plan`, o envíalo por POST a `/api/plan`.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1875","porta":18750}` |
| GET | `/api/demo` | resultado de la demo determinista |
| POST | `/api/plan` | planifica desde un JSON como el ejemplo |

## Pruebas

```bash
make check
```

Las pruebas cubren el núcleo de dominio, la API local, la interfaz trilingüe (diccionarios EN/PT/ES con claves idénticas, selector, preferencia guardada, inglés por defecto) y estos tres README enlazados entre sí.

## Privacidad

Local y privado por diseño: el servidor escucha solo en `127.0.0.1`, sin cuenta, sin telemetría, sin CDN y sin peticiones externas. Tus datos nunca salen de esta máquina.

## Límites honestos

Solo ayuda de planificación: mareas y estado de la carretera son locales y cambian a diario. Consulta información oficial de mareas y carreteras antes de ir; nunca camines por orillas cortadas por la marea solo por esta herramienta.

## Licencia

MIT — ver [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
