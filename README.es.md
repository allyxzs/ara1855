<p align="center"><img src="assets/demo.gif" alt="ARA 1855 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1855 logo" width="120"></p>

# ARA 1855 — Planificador de Mudanza

**Cajas, volumen, viajes y un cronograma tranquilo para el día de la mudanza — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1855/actions/workflows/ci.yml/badge.svg)

## Qué hace

Ingresa cada habitación con sus cajas y volumen; el planificador suma la carga, dimensiona los viajes del camión, estima cinta y plástico de burbujas, tiempo de carga y rango de costo, y dice con cuántas semanas de antelación empezar a empacar.

- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinista, gráfico SVG del propio código
- Sin dependencias externas. Solo biblioteca estándar. (Rust)

## Interfaz

![ARA 1855](assets/print.png)

## Demo determinista (sin conexión, datos ficticios fijos) — resultados clave

| | |
|---|---|
| Cajas en total | 75 |
| Volumen total (m³) | 17.9 |
| Viajes del camión | 1 |
| Rollos de cinta | 7 |
| Plástico de burbujas (m) | 44 |
| Horas de carga | 3.1 |
| Costo estimado (bajo) | 597 |
| Costo estimado (alto) | 806 |
| Empieza a empacar (semanas antes) | 4 |
| Cajas frágiles | 29 |

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

```bash
./bin/ara1855 demo
./bin/ara1855 plan exemplo/plano.json
./bin/ara1855 grafico assets/grafico.svg
./bin/ara1855 serve   # http://127.0.0.1:18550
make check           # verificación completa: pruebas + diff del gráfico + demo + ejemplo
```

## API JSON local

- `GET /api/health` → `{"ok":true,"agente":"ara1855","porta":18550}`
- `GET /api/demo` → demo input + result
- `POST /api/plan` with the JSON shape of `exemplo/plano.json`

## Pruebas

```bash
make test
```

Tests cover the domain calculations, the three interface languages (same
i18n key set in EN/PT/ES, selector, saved preference) and that the three
READMEs exist and link to each other.

## Privacidad

Todo corre en tu máquina: el servidor escucha solo en `127.0.0.1:18550`, sin cuentas, sin llamadas a la nube, sin CDN y sin telemetría. Tus datos nunca salen de la computadora.

## Límites honestos

Las estimaciones usan reglas simples (volumen, cajas, distancia). Los presupuestos reales dependen de escaleras, acceso, desmontaje de muebles y precios locales — pide presupuestos por escrito antes de contratar.

## Licencia

MIT — ver [LICENSE](LICENSE).
