<p align="center"><img src="assets/demo.gif" alt="ARA 1863 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1863 logo" width="120"></p>

# ARA 1863 — Historic Roads Atlas

**Estradas antigas e rodovias históricas — idade, densidade de patrimônio e o que preservar primeiro.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1863/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1863 faz atlas de estradas históricas: calcula a idade de cada estrada, sítios de patrimônio por 100 km, tempo realista de direção por superfície (asfalto, cascalho ou terra) e uma pontuação de prioridade de preservação por densidade, condição e idade.

- Herói de placa antiga: clique numa placa para inspecionar uma estrada
- Prioridade de preservação por densidade de patrimônio, condição e idade
- Tempo de direção por superfície, avisos de má condição e trechos de terra
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1863](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1863 demo
./bin/ara1863 roads exemplo/roads.json
./bin/ara1863 grafico assets/grafico.svg
./bin/ara1863 serve   # http://127.0.0.1:18630
make check
```

## Demo determinística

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

## Entrada de exemplo

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1863","porta":18630}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/roads` | pontuar estradas históricas (JSON) |

## Testes

```bash
make check
```

Os testes cobrem o núcleo de domínio, a API HTTP e a interface trilíngue (dicionários EN/PT/ES com chaves idênticas, seletor de idioma, três READMEs linkados).

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1`, sem telemetria, sem CDN e sem chamadas de rede externas. Suas entradas nunca saem do computador.

## Limites honestos

Apenas ajuda de atlas, a partir dos dados que você digita: condição da estrada, interdições e tombamentos mudam e alguns trechos podem ser privados ou inseguros — não busca dados viários ao vivo, confira fontes oficiais e respeite regras locais de acesso.

## Licença

MIT — veja [LICENSE](LICENSE).
