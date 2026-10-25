# Épico · Bancada de impacto com carrinho RC

## Objetivo

Um protótipo jogável em que o mantenedor dirige um carrinho RC de plástico numa quadra com gols e observa como o ângulo, a velocidade, o tempo de contato, a massa e o material de um objeto rígido mudam a direção e o giro da bola. Primeiro com um objeto fixo à frente do carrinho; depois com objetos de controle mais complexo, escolhidos na hora do teste.

## Problema

O protótipo atual tem a bola com solver próprio e um golpe articulado instantâneo: o impulso é aplicado em um passo, com tempo de contato fixo pelo perfil da bola. Não há um corpo rígido em movimento, com massa finita, que encoste na bola e deixe o tempo de contato, a direção de saída e a reação no corpo surgirem da física. O épico do chute (`TASK-CHORE-001`) precisa disso na fase de contato, e um objeto rígido simples é mais fácil de entender e validar antes de uma perna.

## Hipótese do épico

Um carrinho RC com física própria no plano, integrado no mesmo passo de 240 Hz da bola, e um contato contínuo de duas massas entre a bola e caixas/cápsulas em movimento permitirão observar e medir a influência do ângulo, da velocidade, da massa e do material no resultado do impacto, sem uma segunda autoridade física sobre a bola.

## Sinal de desvio

Rever a direção se, na fatia 2, o contato de duas massas não conservar o momento linear dentro da tolerância declarada, ficar instável a 240 Hz em velocidades típicas de carrinho RC, ou se o custo por passo comprometer os ~120 FPS em build otimizado. Nesse caso, nenhuma fatia que dependa do contato começa antes de nova aprovação.

## Decisões aprovadas em 25/10/2026

1. **Onde vive:** no produto, como modo novo `cargo run -- --carrinho`, num módulo próprio que reaproveita `src/physics`. Alternativas descartadas: spike de laboratório (descartável, e o mantenedor quer continuar usando) e binário separado (exigiria reorganizar o crate em biblioteca).
2. **Física do carrinho:** modelo próprio de corpo rígido no plano (massa, inércia, motor, freio, direção e aderência dos pneus), no mesmo passo de 240 Hz. Alternativas descartadas: veículo do Avian com suspensão por raio (dependência nova e duas autoridades no contato com a bola) e carrinho cinemático de massa infinita (o mantenedor definiu que massa e material importam).
3. **Escala:** carrinho RC 1:10 como padrão, cerca de 0,45 m × 0,20 m × 0,12 m e 1,5 kg, de plástico ABS; massa e material ajustáveis.

## Contrato entre fatias

- **Carrinho:** pequeno, de plástico, escala 1:10 por padrão. Massa e material são parâmetros, não constantes escondidas.
- **Bola:** perfis oficiais do produto, sob o solver próprio. Só o contato físico dá impulso à bola, e o corpo que encosta recebe a reação oposta.
- **Arena:** quadra de 40 × 20 m (futsal oficial), com paredes, teto e gols de 3 × 2 m nos dois lados.
- **Câmera em 3ª pessoa:** baixa e próxima, na escala do carrinho; segue com mola amortecida, olha um pouco à frente da direção, não atravessa paredes; distância ajustável e giro com o mouse.
- **Tempo:** passo fixo de 240 Hz; câmera lenta com `C`, `-` e `+`, como no protótipo (`TASK-BG-001`).
- **Telemetria por impacto:** ângulo entre a normal e a velocidade do objeto, velocidade relativa, duração do contato, compressão máxima, velocidade e giro de saída da bola e reação no carrinho.
- **Sem dependências novas** presumidas; qualquer uma passa por aprovação própria.

## Fatias — planejamento em ondas

1. **Arena e carrinho dirigível.** Quadra com gols (visuais, com detecção de gol), carrinho RC com física própria e câmera em 3ª pessoa. A bola quica no piso e nas paredes; ainda não há contato com o carrinho. Valida escala, dirigibilidade e câmera.
2. **Carrinho com objeto fixo à frente.** Contato contínuo de duas massas entre a bola e caixas/cápsulas em movimento; um objeto de plástico fixo à frente do carrinho; colisão da bola com as traves; massa e material ajustáveis no teste; HUD e telemetria do último impacto; testes de conservação de momento, tempo de contato × velocidade e direção × ângulo. Responde à pergunta original.
3. **Objetos selecionáveis com controles.** Escolha, na hora do teste, entre objetos com controles próprios (braço de escavadeira com juntas, pistão de soco, pá, rampa), cada um com massa e material.

Ordem: 1 → 2 → 3. As fatias 2 e 3 são resultados futuros, não autorizações de execução: cada uma recebe plano individual, arquivo por arquivo, antes de entrar no ciclo.

## Alternativas profissionais consideradas

| Tema | Prática | Situação |
|---|---|---|
| Câmera | Implementação própria (braço de câmera com mola amortecida e colisão contra os planos da arena) | Recomendada: pequena e sem dependência |
| Câmera | Crates prontas (`bevy_third_person_camera`, `smooth-bevy-cameras`) | Compatibilidade com Bevy 0.20 não verificada; avaliar no plano da fatia 1 |
| Veículo | Modelo planar com pneus de aderência linear (modelo de bicicleta) | Recomendado para a escala RC |
| Veículo | Veículo de engine (Avian/Rapier) com suspensão por raio | Descartado: dependência e duas autoridades no contato |
| Contato | Contato contínuo viscoelástico de duas massas (extensão do contato do piso) | Recomendado: tempo de contato emergente |
| Contato | Impulso instantâneo (`apply_articulated_strike`) | Descartado como solução final: tempo de contato fixo |

**Problema canônico:** contato viscoelástico entre esfera deformável e corpo rígido móvel de massa finita; dinâmica veicular planar (modelo de bicicleta).

## Relação com outros épicos

Independente do épico do chute (`TASK-CHORE-001`), mas o contato de duas massas da fatia 2 é o mesmo mecanismo de que a fase de contato da perna vai precisar.

## Destino

Virou épico com três fatias no mentor em 25/10/2026, ligado ao requisito `RF-3`:

| Tarefa | Papel | Esforço H/IA | Depende de |
|---|---|---|---|
| `TASK-RF-001` | Épico (não se executa) | G/G | — |
| `TASK-RF-002` | Fatia 1 · Arena de quadra com gols, carrinho RC dirigível e câmera em 3ª pessoa | M/M | — |
| `TASK-RF-003` | Fatia 2 · Contato de duas massas entre a bola e o carrinho com objeto fixo à frente | G/G | `TASK-RF-002` |
| `TASK-RF-004` | Fatia 3 · Objetos selecionáveis com controles próprios à frente do carrinho | M/G | `TASK-RF-003` |

Próximo passo: plano individual da `TASK-RF-002`, apresentado no Portão 1 antes de executar.
