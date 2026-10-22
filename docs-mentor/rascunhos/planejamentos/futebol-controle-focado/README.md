# Épico · Controle focado de chute de futebol com corpo físico e contato real

## Objetivo

Entregar uma prova jogável de chute em que o jogador prepara a perna, equilibra o corpo e produz o chute pelo contato físico do pé com a bola. A quantidade de ações disponíveis varia conforme a fase e os movimentos que ainda são possíveis naquela pose.

## Problema

O protótipo atual simula a bola e um golpe articulado instantâneo, sem um jogador cujo corpo e cuja perna respondam continuamente à entrada. Isso não permite observar a preparação do chute, o equilíbrio sobre a perna de apoio nem a direção resultante do contato real.

## Hipótese do épico

Um modelo físico articulado, executado junto ao passo do solver especializado da bola, permitirá controlar os movimentos de preparação e produzir um chute cuja força e direção resultem do estado físico do pé no contato. O personagem geométrico provisório será suficiente para avaliar a mecânica antes de otimizações ou arte final.

## Sinal de desvio

A direção precisa ser revista se a primeira fatia não conseguir demonstrar uma autoridade única para o contato pé–bola, compatibilidade com o Bevy realmente usado, ou resposta articular controlável sem uma animação predefinida. Nesse caso, nenhuma fatia de produto que dependa dessa arquitetura começa antes de uma nova aprovação.

## Contrato entre fatias

- Cada fase de gameplay expõe ações semânticas que podem ser executadas naquele estado e dentro dos limites das juntas; a quantidade de ações não é fixada em quatro.
- O jogador pode controlar, no mínimo, movimentos independentes de extensão do quadril para trás e flexão do joelho, levando o calcanhar aos glúteos. A abertura lateral da perna de chute, para a direita local do boneco, é uma ação adicional candidata. A inclinação do tronco será avaliada como controle ou resposta de equilíbrio.
- Sem entrada de preparação, a perna não sobe por conta própria; o chute resultante é fraco porque a velocidade do pé é baixa.
- A perna de apoio e o tronco participam do equilíbrio. A pose visual deriva do estado físico, com interpolação para apresentação em câmera lenta; não há animação gravada como autoridade da mecânica.
- O contato físico do pé é a única origem do impulso da bola. A física da bola continua sob autoridade do solver existente.
- O temporizador começa com 5 segundos como parâmetro de experimento. Valor final e relação entre relógio real e relógio de jogo permanecem decisões abertas até os testes.
- Nenhuma otimização prematura, dependência nova ou substituição do solver da bola é presumida pelo épico.

## Fatias candidatas — planejamento em ondas

1. **SPIKE de acoplamento**: em ambiente descartável, avaliar um modelo articulado mínimo, o passo compartilhado e a transferência recíproca do contato para a bola e o jogador. Produzir relatório e recomendação arquitetural; não alterar o produto.
2. **Base física do jogador**: com a arquitetura aprovada, implementar a pose física provisória, a perna de apoio, a perna de chute e a resposta dos movimentos sem entrada predefinida. Refinar arquivos e testes à luz do SPIKE.
3. **Fases, entrada e relógio**: ligar a sequência jogável, ações variáveis por fase, captura de entrada e temporizador inicial de 5 segundos; comparar a semântica do relógio e a inclinação do tronco.
4. **Contato e avaliação jogável**: conectar o contato físico do pé à bola, expor a resposta visual em câmera lenta e validar força, direção, ausência de preparação e equilíbrio em cenários manuais reproduzíveis.

As fatias 2–4 são resultados futuros, não autorizações de execução. Cada uma receberá plano individual e revisão do escopo antes de entrar no ciclo.

## Alternativas consideradas

- **Solver articulado próprio**: mantém o contato e a reação da bola sob uma única autoridade física e pode operar no passo especializado atual. Cobra implementar e calibrar as juntas, o equilíbrio e a resposta do corpo.
- **Avian 0.8.0**: oferece corpos rígidos, juntas e integração ECS no pacote publicado para Bevy 0.20. A compatibilidade com o fork local `0.20.0-dev` e o acoplamento ao solver próprio da bola ainda precisam ser demonstrados.
- **Rapier/bevy_rapier3d 0.37.0**: oferece corpos rígidos, juntas e parâmetros do passo para Bevy 0.20. A compatibilidade com o fork local `0.20.0-dev` e o acoplamento ao solver próprio da bola ainda precisam ser demonstrados.
- **Esqueleto cinemático/animação com golpe instantâneo**: reduz o esforço de construção, mas não valida a resposta física contínua pedida e fica fora da recomendação do épico.

### Revisão de planejamento aprovada em 21/10/2026

A primeira comparação foi baseada em páginas desatualizadas e concluiu incorretamente que Avian e Rapier não tinham versões publicadas para Bevy 0.20. A consulta atualizada encontrou o [Avian 0.8.0](https://docs.rs/crate/avian3d/0.8.0), publicado em 20/10/2026 e dependente de Bevy `^0.20`, e o [bevy_rapier3d 0.37.0](https://docs.rs/crate/bevy_rapier3d/0.37.0), publicado em 10/10/2026 e também dependente de Bevy `^0.20`. O [guia oficial de integração do Rapier](https://www.rapier.rs/docs/user_guides/bevy_plugin/integration_parameters/) descreve parâmetros de integração configuráveis.

Essa evidência muda as alternativas que devem ser comparadas, não o objetivo do épico. O SPIKE aprovado agora verificará as duas crates contra o fork local `../bevy` (versão `0.20.0-dev`), comparará cada uma com uma linha de base própria e testará se um contato do pé pode transferir impulso à bola existente sem criar uma segunda autoridade persistente para ela. Dependências e código de prova ficam exclusivamente em `.mentor-saidas/spikes/futebol-controle-focado/`, ignorado pelo Git. Não há autorização para adicionar plugins ao `Cargo.toml` do produto.

Fontes primárias consultadas em 21/10/2026: [Avian 0.8.0](https://docs.rs/crate/avian3d/0.8.0), [Rapier 0.37.0](https://docs.rs/crate/bevy_rapier3d/0.37.0), [repositório do Avian](https://github.com/avianphysics/avian), [PR de atualização do Avian para Bevy 0.20](https://github.com/avianphysics/avian/pull/1070) e [parâmetros de integração no plugin Bevy do Rapier](https://www.rapier.rs/docs/user_guides/bevy_plugin/integration_parameters/).

### Atualização da base Bevy

A fatia `TASK-CHORE-002` migra o produto para Bevy 0.20.0 estável pelo crates.io. O primeiro gate de tipos passou sem mudanças em `src/main.rs`. Os artefatos e logs do SPIKE continuam sendo resultados históricos contra o checkout local `../bevy` em `0.20.0-dev`; não comprovam compatibilidade dos candidatos com o release estável nem escolhem a física articulada do produto. `TASK-SPIKE-001` permanece pausada. Antes de retomar seus resultados para uma decisão de integração, replanejar o SPIKE para o Bevy estável e executar sua própria validação.

O Bevy 0.20.0 exige Rust 1.97.1. A migração declara esse mínimo no pacote e nos padrões do projeto; ambientes Rust 1.85 deixam de ser compatíveis. O build verificado nesta tarefa usa Rust 1.99.0.
