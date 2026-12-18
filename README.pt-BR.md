<p align="center"><img src="assets/demo.gif" alt="ARA 1855 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1855 logo" width="120"></p>

# ARA 1855 — Planejador de Mudança

**Caixas, volume, viagens e um cronograma calmo para o dia da mudança — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1855/actions/workflows/ci.yml/badge.svg)

## O que faz

Informe cada cômodo com suas caixas e volume; o planejador soma a carga, dimensiona as viagens do caminhão, estima fita e plástico-bolha, tempo de carga e faixa de custo, e diz com quantas semanas de antecedência começar a empacotar.

- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código
- Sem dependências externas. Só biblioteca padrão. (Rust)

## Interface

![ARA 1855](assets/print.png)

## Demo determinística (offline, dados fictícios fixos) — resultados principais

| | |
|---|---|
| Caixas no total | 75 |
| Volume total (m³) | 17.9 |
| Viagens do caminhão | 1 |
| Rolos de fita | 7 |
| Plástico-bolha (m) | 44 |
| Horas de carga | 3.1 |
| Custo estimado (baixo) | 597 |
| Custo estimado (alto) | 806 |
| Comece a empacotar (semanas antes) | 4 |
| Caixas frágeis | 29 |

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

```bash
./bin/ara1855 demo
./bin/ara1855 plan exemplo/plano.json
./bin/ara1855 grafico assets/grafico.svg
./bin/ara1855 serve   # http://127.0.0.1:18550
make check           # verificação completa: testes + diff do gráfico + demo + exemplo
```

## API JSON local

- `GET /api/health` → `{"ok":true,"agente":"ara1855","porta":18550}`
- `GET /api/demo` → demo input + result
- `POST /api/plan` with the JSON shape of `exemplo/plano.json`

## Testes

```bash
make test
```

Tests cover the domain calculations, the three interface languages (same
i18n key set in EN/PT/ES, selector, saved preference) and that the three
READMEs exist and link to each other.

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1:18550`, sem contas, sem chamadas à nuvem, sem CDN e sem telemetria. Seus dados nunca saem do computador.

## Limites honestos

As estimativas usam regras simples (volume, caixas, distância). Orçamentos reais dependem de escadas, acesso, desmontagem de móveis e preços locais — peça orçamentos por escrito antes de fechar.

## Licença

MIT — veja [LICENSE](LICENSE).
