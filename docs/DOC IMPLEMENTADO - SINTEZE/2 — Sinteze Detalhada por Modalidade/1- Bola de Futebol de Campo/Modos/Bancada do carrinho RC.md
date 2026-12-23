# Modo bancada de impacto com carrinho RC (`--carrinho`)

> **Bola de origem:** futebol de campo (`CANONICAL_FOOTBALL`) · **Código:** `src/carrinho/`, `crates/nucleo_bolas/src/rc_car.rs`, `crates/nucleo_bolas/src/implements.rs` ·
> **Tarefas:** TASK-RF-002, TASK-RF-003, TASK-RF-004, TASK-RF-064

```bash
cargo run -- --carrinho
```

Quadra de futsal (40 × 20 m) dentro de uma sala de 44 × 24 × 8 m, com gols de 3 × 2 m nos dois lados, e um carrinho RC 1:10 de plástico ABS (~0,45 m, 1,5 kg) com física própria (`crates/nucleo_bolas/src/rc_car.rs`, modelo de bicicleta em f64). A bola é a de futebol de campo e roda **com os mesmos sistemas do simulador principal**: física, visual, comandos de lançamento, prévia, régua, trilha, HUD e câmera. O modo fica em `src/carrinho/`.

A bola começa parada no chão, no centro da quadra, 4 m à frente do carrinho: é só acelerar para bater nela.

**`Enter`** alterna entre os dois modos. O carrinho fica onde foi deixado. Para lançar a bola: `Enter`, depois `ESPAÇO` (no modo carrinho, o `ESPAÇO` é o freio de mão).

**Modo carrinho**

| Tecla | Ação |
| :--- | :--- |
| **`W` / `↑`** | Acelerar (com o carrinho em ré, freia) |
| **`S` / `↓`** | Frear; parado, engata a ré |
| **`A` / `D`** ou **`←` / `→`** | Virar para a esquerda / direita |
| **`ESPAÇO`** | Freio de mão |
| **`R`** | Voltar o carrinho e a bola ao início (solta também a bola que o lançador deixou armada) |
| **`M`** | Trocar a massa do carrinho: 0,75 / 1,5 / 3 / 6 kg (mais a do implemento) |
| **`N`** | Trocar o material das faces de impacto do implemento: ABS, borracha, madeira, aço |
| **`Tab`** | Trocar o implemento: placa fixa → pistão de soco → lâmina → escavadeira |
| **`F`** / **`G`** | Pistão: socar / trocar a velocidade do soco (2, 4, 6, 8 m/s) |
| **`I/K`**, **`J/L`** | Lâmina: inclinar (para trás vira rampa) / girar o ângulo |
| **`J/L`**, **`I/K`**, **`U/O`**, **`Y/H`** | Escavadeira: giro da base, lança, braço e caçamba |
| **`P`** | Pausar / continuar tudo (carrinho e bola) |
| **`C`**, **`-` / `+`** | Câmera lenta, a mesma escala de tempo do simulador principal |
| **Botão direito do mouse** | Arrastar para girar a câmera (volta para trás do carrinho depois de 2 s) |
| **Roda do mouse** | Aproximar / afastar a câmera |

**Modo lançador:** as teclas do mapa de teclas do `README.md` (§4), com o HUD e a câmera do simulador principal. Diferenças na arena: o lançamento parte do chão, no centro da quadra, mirando o gol leste; a sala fica sempre na medida da quadra, sem céu aberto (`T` e `9` não mudam a sala), e a posição de lançamento fica dentro dela (os presets de 15 m e 35 m ficam abaixo do teto de 8 m). O `P`, o `R` e o `ESPAÇO` do lançador valem só para a bola: o carrinho continua andando enquanto a bola espera o lançamento. O placar conta um gol uma vez até a bola voltar à quadra, e o modo não salva a telemetria em `telemetry/`.

**Contato com a bola e as traves (TASK-RF-003).** A bola bate no carrinho (no chassi e na placa fixa de 30 × 12 × 1,5 cm à frente dele) e nas traves e travessões, redondos de 8 cm. O contato é o mesmo contato contínuo do quique: o tempo de contato, a direção e o giro de saída saem da mola da bola, e o carrinho recebe a força oposta, perdendo velocidade e girando conforme o ponto do impacto. O carrinho também bate nas traves. As redes continuam só visuais.

O rodapé mostra o último impacto: em que peça foi, o ângulo entre a normal e a velocidade relativa (0° é de frente), a velocidade relativa e a normal, a duração do contato, a compressão máxima da bola, a velocidade e o giro com que ela sai, e a reação no corpo (variação de velocidade e impulso).

**Implementos (TASK-RF-004).** Quatro objetos à frente do carrinho, trocados com `Tab`: a placa fixa da fatia 2 (padrão), um pistão de soco de 15 cm de curso na altura do centro da bola (avança na velocidade escolhida e volta devagar), uma lâmina de 34 × 14 cm com inclinação e ângulo (inclinada para trás, vira rampa) e um braço de escavadeira com giro, lança, braço e caçamba. As juntas têm atuador cinemático: seguem o comando com limite de curso e velocidade e não cedem ao impacto; a reação vai para o carrinho e o rodapé mostra o trabalho do atuador no último impacto, que fecha o balanço de energia. Cada implemento soma a sua massa à do carrinho (pistão 0,25 kg, lâmina 0,3 kg, escavadeira 0,6 kg). As peças em movimento podem entrar nas paredes e nas traves, porque o choque do carrinho usa só a carroceria e a parte da frente em repouso. A decisão está em `docs-mentor/decisoes/2026-10-26--implementos-com-atuadores-cinematicos.md`.

Os coeficientes bola–objeto (restituição e atrito do ABS, da borracha, da madeira, do aço e da trave) **não têm medição publicada** e são hipóteses a calibrar (pesquisa 5.1 da base compartilhada do futebol de campo). O carrinho é plano: a parte vertical da reação vai para o piso, sem arfagem nem capotagem. A decisão está em `docs-mentor/decisoes/2026-10-26--contato-da-bola-com-corpos-rigidos.md`.
