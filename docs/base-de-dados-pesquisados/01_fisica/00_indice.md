# Etapa 1 — Física da sala de bolas: índice e convenções

## Objetivo
Reunir **toda** a matemática e a física necessárias para simular, com realismo, bolas de vários tipos lançadas dentro de uma sala cúbica de 3 m de aresta, antes de escrever código. Cada arquivo traz, para cada fórmula:

- o que cada símbolo significa e a unidade;
- quando a fórmula vale (e quando é desprezível);
- uma **conta de sanidade** com números reais;
- de onde vem (ver [referencias.md](referencias.md)).

Valores marcados **⚠ confirmar** vieram de fonte secundária ou da memória e precisam ser checados na fonte primária antes de virarem teste automatizado.

## Mapa dos arquivos

| # | Arquivo | Pergunta que responde |
|---|---|---|
| 01 | [dinâmica de corpo rígido](01_dinamica_corpo_rigido.md) | Como a bola se move e gira em voo? Massa, inércia, energia. |
| 02 | [aerodinâmica](02_aerodinamica.md) | O que o ar faz: arrasto, Magnus (efeito), empuxo, perda de spin. |
| 03 | [contato normal](03_contato_normal.md) | O que acontece no instante do quique: força, compressão, restituição, tempo de contato. |
| 04 | [bolas pressurizadas](04_bolas_pressurizadas.md) | Como a pressão interna (cheia ↔ murcha) muda rigidez, quique e tempo de contato. |
| 05 | [atrito, spin, rolamento](05_atrito_spin_rolamento.md) | Por que a bola ganha ou inverte o spin ao quicar; rolar no chão. |
| 06 | [bola contra bola](06_bola_contra_bola.md) | Colisões entre bolas de tipos diferentes. |
| 07 | [integração numérica](07_integracao_numerica.md) | Como transformar as fórmulas em passos de simulação estáveis e sem atravessar paredes. |
| 08 | [catálogo de bolas](08_catalogo_bolas.md) | Os números de cada bola e de cada material de parede. |
| 09 | [validação](09_validacao.md) | Os resultados que a simulação **tem** de reproduzir. |
| 10 | [geometria procedural](10_geometria_procedural.md) | A matemática para desenhar bolas e texturas por código e deformar a malha. |
| 11 | [lançamento](11_lancamento.md) | Mão, chute, raquete, taco, canhão e soltar: como cada gesto vira velocidade e spin. |
| — | [referências](referencias.md) | Artigos, livros, regulamentos e código existente. |

## Convenções

### Unidades
SI em todo lugar: m, kg, s, N, Pa, rad. Pressão de bola sempre como **pressão manométrica** `p_man` (acima da atmosférica), salvo indicação `p_abs = p_atm + p_man`.

Conversões úteis:

- 1 bar = 100 kPa
- 1 atm = 101,325 kPa
- 1 psi = 6,895 kPa
- 1 kgf/cm² = 98,07 kPa
- 1 rpm = 2π/60 rad/s ≈ 0,1047 rad/s
- 1 mph = 0,447 m/s

### Sistema de coordenadas (igual ao Bevy)
- **Y para cima**, mão direita.
- Sala: cubo de aresta `L = 3 m`. Origem no **centro do piso**.
  - piso `y = 0`, teto `y = 3`;
  - paredes em `x = ±1,5` e `z = ±1,5`.
- Cada superfície é um plano `n̂·x = d` com normal `n̂` **apontando para dentro da sala**:

| Superfície | n̂ | d |
|---|---|---|
| piso | (0, 1, 0) | 0 |
| teto | (0, −1, 0) | −3 |
| parede −x | (1, 0, 0) | −1,5 |
| parede +x | (−1, 0, 0) | −1,5 |
| parede −z | (0, 0, 1) | −1,5 |
| parede +z | (0, 0, −1) | −1,5 |

Distância do centro `c` de uma bola ao plano: `s = n̂·c − d`. Há contato quando `s < R`, e a compressão é `δ = R − s`.

### Constantes padrão
| Símbolo | Valor | Significado |
|---|---|---|
| g | 9,80665 m/s² | gravidade padrão |
| ρ_ar | 1,204 kg/m³ | densidade do ar a 20 °C, 1 atm |
| μ_ar | 1,81·10⁻⁵ Pa·s | viscosidade dinâmica do ar a 20 °C |
| p_atm | 101 325 Pa | pressão atmosférica |
| R_esp | 287,05 J/(kg·K) | constante do ar seco |
| T | 293,15 K | 20 °C |
| γ | 1,4 | razão de calores específicos do ar |

### Símbolos recorrentes
| Símbolo | Significado |
|---|---|
| m, R, D | massa, raio e diâmetro da bola |
| α | fator de inércia: `I = α·m·R²` |
| v, ω | velocidade linear e angular (vetores) |
| n̂ | normal de contato (da superfície para a bola) |
| δ, δ̇ | compressão e taxa de compressão |
| e | coeficiente de restituição normal |
| e_x | restituição tangencial (Cross) |
| μ | coeficiente de atrito de deslizamento |
| μ_r | coeficiente de resistência ao rolamento |
| E, ν | módulo de Young, coeficiente de Poisson |
| t | espessura de casca |
| C_d, C_L | coeficientes de arrasto e de sustentação (Magnus) |
| S | parâmetro de spin `R·|ω|/|v|` |
| Re | número de Reynolds |
| t_c | tempo de contato |

## Ordem de leitura sugerida
01 → 02 → 03 → 04 → 05 → 06 → 07 dão a física.
08 e 09 dão os números e as metas.
10 e 11 servem visual e interação.
