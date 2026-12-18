<p align="center"><img src="assets/demo.gif" alt="ARA 1875 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1875 logo" width="120"></p>

# ARA 1875 — Coastal Road Planner

**Curvas de falésia, mirantes e janelas de maré na estrada da costa.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1875/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1875 planeja uma estrada costeira trecho a trecho: encadeia horários de chegada a partir da partida, confere cada mirante com sua janela segura de maré, pesa exposição da falésia e estacionamento e ordena as paradas que valem o desvio.

- Dark premium dashboard with its own cliff road curve hero, accent `#38bdf8`
- Trilingual interface EN (default) / PT / ES with selector and saved preference
- CLI (`demo`, `plan`, `grafico`, `serve`, `--version`) + local JSON API
- Deterministic offline demo, zero dependencies, standard library only (Rust)

## Interface

![ARA 1875](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

```bash
./bin/ara1875 demo
./bin/ara1875 plan exemplo/segments.json
./bin/ara1875 grafico assets/grafico.svg
./bin/ara1875 serve   # http://127.0.0.1:18750
make check
```

## Demo determinística

```text
ARA 1875 — Coastal Road Planner (demo, 2026-12-18)
- Cliff Gate             score  70.6  wind      18 km · arrive 09:26 · tide 07–17h · viewpoint 92 · 12 parking
- Harbour Bend           score  74.6  ok        12 km · arrive 10:03 · tide 06–19h · viewpoint 78 · 40 parking
- Dune Straight          score  60.2  ok        22 km · arrive 10:34 · tide 08–16h · viewpoint 64 · 25 parking
- Lighthouse Point       score  74.3  ok        9 km · arrive 10:47 · tide 09–15h · viewpoint 97 · 8 parking
- Estuary Crossing       score  73.4  ok        15 km · arrive 11:29 · tide 07–18h · viewpoint 71 · 55 parking
Best: Harbour Bend · 76 km · 2.5 h · warnings: exposed_cliff, scarce_parking
```

## Exemplo de entrada

See [`exemplo/segments.json`](exemplo/segments.json). Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Edite o JSON e passe ao comando `plan`, ou envie via POST para `/api/plan`.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1875","porta":18750}` |
| GET | `/api/demo` | resultado da demo determinística |
| POST | `/api/plan` | planeja a partir de JSON como o exemplo |

## Testes

```bash
make check
```

Os testes cobrem o núcleo de domínio, a API local, a interface trilíngue (dicionários EN/PT/ES com chaves idênticas, seletor, preferência salva, inglês padrão) e estes três READMEs linkados entre si.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1`, sem conta, sem telemetria, sem CDN e sem requisição externa. Seus dados nunca saem desta máquina.

## Limites honestos

Apenas ajuda de planejamento: tábuas de maré e condições da estrada são locais e mudam todo dia. Confira maré e estrada oficiais antes de ir; nunca caminhe em praias cortadas pela maré só por esta ferramenta.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
