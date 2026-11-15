# Roteiro geral de pesquisa por modo de jogo

**Estado:** método de pesquisa; não é resultado físico de uma bola nem especificação de código.
**Unidade principal:** modo de jogo e suas interações.

## Objetivo

Pesquisar cada modo como um sistema completo: bola, corpo ou objeto controlado, superfícies de contato, ação do jogador, objetivo e regras do cenário. As pesquisas existentes em `pesquisa-bolas/` continuam sendo a fonte dos dados próprios de cada bola. Os dossiês de modo referenciam esses dados e estudam o que muda quando aquela bola encontra um corpo, uma raquete, um taco, uma cesta, uma trave ou outro objeto.

O motor físico geral será definido depois que os modos previstos tiverem pesquisas suficientes para revelar quais mecanismos realmente se repetem. A arquitetura não deve ser generalizada a partir de uma única interação.

## Visão dos modos já identificados

| Família | Controle principal | Exemplos e particularidades |
|---|---|---|
| Ação focada em câmera lenta | Controlar fases e eixos de um gesto, força, velocidade, ponto de contato, direção e spin | Futebol e futsal: corrida de aproximação, preparação da perna e chute; faltas com ou sem barreira, pênaltis e escanteios. Tênis e pingue-pongue: controlar raquete e golpe. Basquete: mão, punho e braço. Vôlei: lançamento, salto e saque. Beisebol: acertar a bola em aproximação. |
| Controle livre do corpo inteiro | Locomoção e orientação de um humanoide com contatos físicos contínuos | No futebol de campo, inclui chute de bico, trivela e colocado, além de puxar, empurrar e dar socos. É um modo distinto do chute focado. |
| Sandbox | Experimentar movimentos e impactos sem uma modalidade esportiva | Superball. |
| Obstáculos, futuro | Deslocar um humanoide por obstáculos e impactos de lançadores | Maratonas em arenas; pesquisa própria quando o modo entrar no escopo. |
| Demonstração física, sem jogador | O operador só liga a mistura e a captura | Sorteio: globo de referência Stresa da Ryo-Catteau com as 60 bolas da Caixa; muitas bolas em contato ao mesmo tempo. Pasta `Sorteio/` (acrescentado em 15/11/2026). |

Esses são grupos de controle, não uma afirmação de que todos usam a mesma mecânica. Cenários como falta, pênalti e escanteio são variações dentro do modo focado de futebol; devem ganhar casos de pesquisa e validação próprios quando os contatos mudarem.

## Fronteira entre pesquisa da bola e pesquisa do modo

**Na pasta da bola:** dimensões, massa, inércia, materiais, deformação, aerodinâmica, spin, rolamento e colisões próprias da bola, conforme as fontes disponíveis.

**Na pasta do modo:** entidades que interagem com a bola, seus graus de liberdade, controle, apoio e equilíbrio, geometrias e materiais de contato, regras do cenário, objetivos, eventos de colisão e resposta observável.

Quando um valor da bola já foi pesquisado, referencie o documento original. Não copie tabelas ou constantes para cada modo. Um dado compartilhado só deve ser alterado na fonte canônica da bola.

## Método de pesquisa

### 1. Definir o cenário e a ação

Registrar o modo, objetivo, posição inicial, estados antes e depois da ação, sequência controlada pelo jogador e o que conta como acerto ou erro. Separar o modo das suas variações: por exemplo, chute focado e corrida livre são modos distintos; falta com barreira e pênalti são cenários do primeiro.

### 2. Inventariar corpos e contatos

Listar cada corpo dinâmico, corpo fixo, junta e superfície que pode tocar a bola ou o personagem. Para cada contato, anotar geometria, ponto de aplicação, massa/inércia relevantes, atrito, restituição, duração e se há movimento imposto ou livre. Registrar também as condições de apoio necessárias para a pose existir.

### 3. Reunir evidência pública

Separar claramente:

- **Medido:** dado experimental com unidade, método, população/objeto, condição e incerteza quando publicada.
- **Normativo:** dimensão, limite ou procedimento definido por uma entidade oficial.
- **Documentado:** comportamento de biblioteca ou ferramenta descrito pela documentação oficial.
- **Observado em jogo:** comportamento visível em versão e cenário identificados; não prova a implementação interna.
- **Inferência ou hipótese:** proposta de modelagem que ainda precisa de evidência ou calibração.
- **Desconhecido:** dado importante sem fonte suficiente.

Jogos servem para comparar controle e comportamento observável. Não atribuir a eles técnicas internas sem publicação técnica que sustente a afirmação. Uma lista de fontes candidatas é pauta de busca, não resultado de pesquisa.

### 4. Comparar técnicas e propor um modelo

Comparar opções para detecção de contato, movimento, controle e apresentação. Para cada opção, dizer que caso atende, que dado a sustenta, custo e limite. Controle do jogador deve produzir forças, torques, velocidades-alvo ou comandos limitados compatíveis com a técnica escolhida; não teleportar a geometria que colide. A pose desenhada deve acompanhar o estado que participou da física.

### 5. Derivar cenários de validação

Criar casos reproduzíveis de aproximação, contato central e excêntrico, raspão, erro, perda de equilíbrio, rebote e spin. Definir quais grandezas observar — velocidade, rotação, ponto e duração de contato, penetração, impulso, energia e erro de trajetória — e quais medidas públicas permitem comparar. Se não existir intervalo publicado, marcar o critério como qualitativo ou pendente; não inventar tolerância física.

### 6. Só então extrair o que é comum

Após estudar os modos, comparar os contratos de contato e controle que realmente se repetem. O núcleo geral pode compartilhar integração, detecção de contato, impulso bilateral, juntas, controle e telemetria; perfis de bola, geometrias, atuadores e objetivos continuam específicos quando a evidência pedir.

## Questões transversais que cada modo deve responder

- Como a câmera lenta altera o tempo de simulação, a entrada e a visualização sem criar resultado dependente da taxa de quadros?
- Que método impede a bola ou o objeto de atravessar uma geometria durante contatos curtos e movimentos rápidos?
- O contato aplica resposta coerente nos dois participantes e considera velocidade linear e angular no ponto de contato?
- Como o controle é limitado por amplitude, velocidade, aceleração, torque e força disponíveis?
- Qual suporte mantém o corpo ou objeto em equilíbrio? Se a superfície não será pesquisada agora, qual plano rígido provisório permite testar sem alegar que é grama, areia ou quadra?
- A animação vem da pose simulada ou apenas mostra uma pose que não participou da colisão?
- Quais partes precisam de resposta física e quais podem ser apresentação visual interpolada?
- Que dados e casos demonstram que o resultado está dentro do comportamento esperado?

## Ordem recomendada

1. Consolidar os dados da bola a partir da pasta `pesquisa-bolas/`.
2. Pesquisar um modo e seus contatos, mantendo achados, inferências e lacunas separados.
3. Derivar um conjunto pequeno de cenários de validação do dossiê.
4. Implementar e calibrar o modo só quando a tarefa de implementação for aberta e aprovada.
5. Repetir nos outros modos e comparar antes de consolidar o motor geral.

Não pesquisar todas as bolas e personagens como um inventário genérico sem cenário. O modo define qual interação precisa de evidência.
