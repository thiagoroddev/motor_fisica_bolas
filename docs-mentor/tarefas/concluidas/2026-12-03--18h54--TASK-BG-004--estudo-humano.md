# TASK-BG-004 · Igualar inclinação da rampa interna da torre ao trilho e elevar pino-trava (1:1)

## Decisoes tomadas

- Igualamos a inclinação da rampa interna da torre (`z_tras_m = 0,0803` até `z_meio_m = 0,1517`) à do trilho frontal em V (`7,83°`), ajustando `y_tras_m` de `0,7643 m` para `0,7434 m` em `assets/sorteio/globo_stresa.json`.
- Em `src/physics/globe.rs`, unificamos o piso da torre e o trilho frontal em um **único trilho em V contínuo** (`z_tras_m → z_frente_m`, `7,83°`), mantendo a rampa dentro da torre e eliminando o degrau lateral de `+2,75 mm` da transição plana→V.
- Elevamos o `pino_trava` físico e visual em **`+8 mm`** (`17,24 → 25,24 mm`, topo em `y_pino_topo_m = 0,7318 m`, ficando `22,5 mm` acima da base da bola — próximo ao equador `R = 25 mm`, eliminando o efeito rampa) e aumentamos `curso_pino_m` de `20 mm` para **`28 mm`** (recolhe totalmente abaixo do fundo `0,7077 m`). No visual (`src/sorteio/mod.rs`), aplicamos `scale.y = 25.24 / 17.24` com deslocamento `+4 mm` para manter a base do pino ancorada no trilho em alinhamento `1:1` com o colisor.

## O que nao foi feito, e por que

- Não alteramos o material da bola nem do acrílico (`cor_retention`), pois o problema era puramente geométrico (rampa íngreme de `23,3°` + pino abaixo do equador).

## Testes de descoberta

- **Re-simulação completa (`spike_reteste_pino_completo`, `--release`, `365,7 s`) — `110` sorteios completos (`660` bolas capturadas):**
  - **Modo B · Ambiente Aberto (São Paulo, Manaus, La Paz, Oslo, Cairo × 10 sementes):** **`50/50` (`6/6` bandeja, `0` pulou pino, `0` fora, `0` duplas, `0` vazias, tubos `0,35 s`)**;
  - **Modo B2 · Só Atrito RH/Poeira (La Paz, Oslo, Cairo × 10 sementes):** **`30/30` (`6/6` bandeja, `0` pulou pino, `0` fora, `0` duplas, `0` vazias, tubos `0,35 s`)**;
  - **Estresse Exagerado (`e(T)` amplo + `μ ±15%` em La Paz, Oslo, Cairo × 10 sementes):** **`30/30` (`6/6` bandeja, `0` pulou pino, `0` fora, `0` duplas, `0` vazias, tubos `0,35–0,40 s`)**.

## Aprendizados

- Questionar o sintoma ("a bola nunca pularia o pino só por umidade na vida real") revelou a causa geométrica verdadeira: rampa interna de `23,3°` + pino de `14,5 mm` (`10,5 mm` abaixo do equador da bola). Corrigida a geometria, até o modo de estresse exagerado (`±15%` atrito e `e(T)` amplo) passou **`110/110`** sem um único pulo de pino nem captura vazia.
- Evitar junção placa plana → trilho em V em baixa inclinação: o trilho em V contínuo desde a torre auto-centraliza a bola sem degrau lateral.

## Roteiro Sugerido de Validacao Manual (Usuario)

- Abrir `--sorteio`, iniciar um sorteio e observar no close da `CAM 2` a bola rolando suavemente pelo trilho até encostar no `pino_trava` (agora mais alto, próximo ao meio da bola) e o pino descendo totalmente abaixo do trilho na liberação.

## Desfecho e Validacao Real

Executados `110` sorteios completos em `--release` (`365,7 s`) nos modos B, B2 e Estresse Exagerado com **`110/110` perfeitos (`0` pulos de pino, `0` vazias, `0` fora)** + bateria oficial de gates (`tipos`, `lint`, `testes`, `build`) e `mentor verificar` aprovados.

```json mentor:memoria
{
  "resultado": "Rampa interna igualada a 7,83 graus em trilho V continuo + pino_trava elevado em +8 mm (fisico e visual 1:1, curso 28 mm). Re-simulacao completa de 110 sorteios em --release (Modo B 50, Modo B2 30, Estresse Exagerado 30) fechou 110/110 perfeitos com 0 pulos de pino, 0 capturas vazias e 0 bolas fora.",
  "aprendizados": [
    "O pino anterior (14,5 mm acima da base, 10,5 mm abaixo do equador R = 25 mm) somado a rampa interna de 23,3 graus criava efeito rampa; elevar o pino para 22,5 mm acima da base e suavizar a rampa para 7,83 graus em V continuo zerou 100% dos pulos ate no estresse exagerado.",
    "Com a geometria corrigida, a calibracao do globo suporta inclusive variacoes de umidade/atrito e temperatura no modo Ambiente Aberto sem quebrar a retencao no pino-trava."
  ],
  "limites_conhecidos": [
    "O alongamento visual do pino (+8 mm) e feito em runtime via scale.y mantendo a base fixa; futuramente pode ser incorporado diretamente no .blend se houver nova exportacao de globo_stresa_th.glb."
  ]
}
```
