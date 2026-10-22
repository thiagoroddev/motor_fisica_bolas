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
- Na divisão definida após o teste visual, tronco e perna de apoio terão apresentação por animação natural. A perna direita e a bola derivam da física. O SPIKE mantém o restante do corpo em pose fixa de referência; escolher modelo, rig, clipes e combinação da animação com a base física pertence à futura fatia do personagem.
- O contato físico do pé é a única origem do impulso da bola. A física da bola continua sob autoridade do solver existente.
- Os testes interativos não têm temporizador. O operador pode alternar velocidade normal e câmera lenta; um eventual relógio de gameplay será uma decisão posterior.
- Nenhuma otimização prematura, dependência nova ou substituição do solver da bola é presumida pelo épico.

## Fatias candidatas — planejamento em ondas

1. **SPIKE de acoplamento**: em ambiente descartável, avaliar um modelo articulado mínimo, o passo compartilhado e a transferência recíproca do contato para a bola e o jogador. Produzir relatório e recomendação arquitetural; não alterar o produto.
2. **Base física do jogador**: com a arquitetura aprovada, implementar a pose física provisória, a perna de apoio, a perna de chute e a resposta dos movimentos sem entrada predefinida. Refinar arquivos e testes à luz do SPIKE.
3. **Fases, entrada e relógio**: ligar a sequência jogável, ações variáveis por fase, captura de entrada e eventual relógio de gameplay; a semântica do relógio permanece em aberto e não limita os testes da SPIKE.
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

A fatia `TASK-CHORE-002` migrou o produto para Bevy 0.20.0 estável pelo crates.io. O primeiro gate de tipos passou sem mudanças em `src/main.rs`. Os artefatos e logs anteriores do SPIKE são históricos contra o checkout local `../bevy` ou uma cópia diagnóstica com metadados normalizados; não comprovam compatibilidade dos candidatos com o release estável. Em 22/10/2026, o mantenedor aprovou replanejar e retomar `TASK-SPIKE-001` para testar Avian e Rapier contra Bevy estável e permitir validação visual interativa. A arquitetura do produto e a engine articulada continuam sem decisão.

O Bevy 0.20.0 exige Rust 1.97.1. A migração declara esse mínimo no pacote e nos padrões do projeto; ambientes Rust 1.85 deixam de ser compatíveis. O build verificado nesta tarefa usa Rust 1.99.0.

### Replanejamento aprovado em 22/10/2026

A decisão de Bevy estável remove o fork local como critério de compatibilidade. A comparação agora usa Bevy 0.20.0 do crates.io nos dois harnesses e cria uma cena graybox interativa equivalente para Avian 0.8.0 e Rapier 0.37.0. Os logs históricos não são reaproveitados como prova da árvore estável.

A validação humana ocorre no jogo renderizado: o operador controla quadril e joelho separadamente, testa abertura lateral como movimento candidato e observa tronco, perna de apoio, câmera lenta e contato. A cena é apenas uma prova de mecânica, sem malha ou colisores finais. O solver próprio continua como única autoridade do impulso da bola; o experimento verifica a reação oposta no corpo e não altera o produto. A pesquisa não escolhe automaticamente a engine de produção.

A rodada tem timebox de quatro horas. Se ambos os harnesses não puderem ser testados com interação equivalente dentro desse limite, o relatório deve registrar a comparação como parcial/inconclusiva e propor a próxima etapa sem extrapolar.


### Revisão de responsabilidade física · 22/10/2026

A validação visual reprovou o corpo inteiro livre: ambos os rigs caíram e não houve contato com a bola. O mantenedor definiu que esta etapa deve testar **somente a perna direita física e seu contato com a bola**, com tronco/pelve/perna esquerda mantidos em pose fixa de referência. O laboratório não testará equilíbrio global nem animação natural do corpo inteiro. A perna direita recebe atuação por motores e limites articulares, sem trajetória gravada ou IK; a bola permanece sob o solver próprio. A fronteira é animação para corpo/apoio e física para perna direita/bola. Modelo, rig, clipes e combinação das duas apresentações serão refinados antes da fatia de personagem.

Os testes interativos passam a ser contínuos, sem temporizador. `C` alterna 1x/0,25x para perna e bola, `P` pausa/continua e `R` reinicia preservando a velocidade escolhida. As definições anteriores de corpo inteiro físico e cinco segundos ficam como histórico da hipótese refutada, sem reger este experimento.
