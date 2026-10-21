# Futebol de campo — pesquisa técnica do controle livre do corpo inteiro

> **Estado:** evidências reunidas; lacunas abertas. Este dossiê orienta uma futura decisão de implementação, não escolhe um solver nem define parâmetros finais do jogo.
> **Regra de escopo confirmada pelo usuário:** a partida é multiplayer e permite socos e chutes contra outros jogadores. Chutar a bola é uma ação separada. Empurrar e puxar continuam no escopo inicial do modo.

## Identificação e estado

- **Modo e escopo:** [[00 - Escopo inicial]].
- **Bola envolvida:** futebol de campo. Dimensões, massa, deformação, voo, rotação e contato da bola ficam nos dossiês de `pesquisa-bolas/Futebol de campo/`; os resultados já reunidos para bola-corpo estão em [[../00 - Base compartilhada/5.1 - Interações da bola com o corpo humano e a trave]].
- **Cenários cobertos nesta rodada:** locomoção e orientação do jogador; manutenção e recuperação do equilíbrio; chute na bola; contato passivo entre jogadores; soco, chute, empurrão e puxão contra outro jogador.
- **Fora desta rodada:** implementar código; calibrar forças finais; decidir dano, atordoamento, quedas, faltas ou restrições de alvo; decidir multiplayer local versus rede, autoridade, replicação ou rollback; calibrar grama, textura ou relevo; estudar a rede do gol.

## 1. Objetivo e sequência de controle

O modo combina uma partida de futebol com controle livre de um humanoide. Além de disputar a bola, um participante pode atacar fisicamente outro participante com socos e chutes. Isso é uma regra explícita da ideia do jogo, não uma extrapolação das regras oficiais do futebol. Empurrar e puxar também constam no escopo inicial.

Há dois alvos diferentes para uma perna em movimento:

1. **Bola:** chute de bico, trivela ou colocado, com consequência sobre velocidade e rotação da bola. Os parâmetros próprios da bola e os dados de contato já publicados são mantidos na base compartilhada e nos dossiês da bola.
2. **Outro jogador:** chute ou soco é um contato corpo-corpo. A resposta precisa incluir o alvo e o atacante quando ambos são simulados; não é um chute de bola com outro tipo de alvo.

O jogador também precisa deslocar, orientar e recuperar o corpo inteiro. A sequência exata de entradas, a seleção do alvo, o tempo de preparação, os limites dos golpes e o nível de controle de cada junta ainda não foram definidos. A pesquisa recomenda não inventar essas regras durante a implementação.

O termo “multiplayer” confirma vários participantes na partida, mas ainda não diz se todos são controlados na mesma máquina ou se algum participante chega por rede. Isso altera latência, autoridade e sincronização, portanto fica como pergunta aberta. Também não está decidido se os golpes podem atingir companheiros, apenas adversários, ou qualquer outro jogador, nem que consequências de jogo um contato produz.

## 2. Corpos, objetos e apoio

| Entidade | Estado físico e graus de liberdade | Geometria de contato | Fontes/dados |
|---|---|---|---|
| Bola de futebol | Corpo dinâmico com posição, velocidade e rotação; perfil físico é o da bola documentada no projeto. | Superfície esférica deformável no contato real; aproximação do protótipo depende do modelo já pesquisado para aquela bola. | Dossiês da bola e [[../00 - Base compartilhada/5.1 - Interações da bola com o corpo humano e a trave]]. Não duplicar valores aqui. |
| Jogador atacante | Humanoide articulado: raiz, tronco, cabeça, braços e pernas; graus de liberdade, massas, inércias e limites ainda não definidos para este modo. | Proxies das partes que podem atingir bola, piso ou outro jogador; o ponto de contato precisa corresponder à pose física. | O `src/physics/interactor.rs` atual enumera ferramentas de golpe e perfis para interagir com a bola; isso não é um modelo completo de jogador com juntas e equilíbrio. |
| Jogador atingido | Corpo dinâmico participante da mesma interação; pode estar parado, andando, correndo, atacando ou recuperando equilíbrio. | Geometrias de tronco, cabeça e membros, ainda a especificar. O contato pode ocorrer em ponto e direção diferentes. | Não há estudo reunido aqui que forneça parâmetros de impacto jogador-jogador para o jogo. |
| Plano de apoio | Plano rígido simples, fixo e genérico para sustentar os pés. | Contato dos pés com o apoio; usar atrito e resposta de apoio como parâmetros a pesquisar/calibrar. | O escopo inicial exclui propriedades de grama e campo real. Não converter o plano provisório em afirmação sobre gramado. |

Não se deve atribuir ao personagem adulto/criança do código atual uma antropometria final sem revisar a origem e o contexto dos parâmetros. O projeto está pesquisando um modo; ainda não existe, nesta área, uma especificação fechada de atleta, articulações e colisores.

## 3. Evidência e dados

| Grandeza ou afirmação | Valor/resultado | Unidade e condição | Tipo de evidência | Fonte direta | Limite e confiança |
|---|---|---|---|---|---|
| Estabilidade dinâmica e apoio | O XCoM estende a posição do CoM pela velocidade: `XCoM = CoM + vCoM · √(l/g)`. A margem de estabilidade mede a distância mínima ao limite da base de apoio; o artigo também define uma margem temporal. | Modelo de pêndulo invertido simples; apoio plano e condições de postura/caminhada do estudo. | Modelo biomecânico publicado. | [Hof, Gazendam e Sinke, 2005](https://pubmed.ncbi.nlm.nih.gov/15519333/) | Métrica candidata para diagnóstico de equilíbrio, não condição suficiente para golpes, saltos, quedas ou personagem de jogo. A hipótese simplificada precisa ser conferida no uso pretendido. |
| Recuperação após perturbação ao caminhar | 11 participantes saudáveis; 96 combinações de magnitude, direção e momento da perturbação. O momento angular de corpo inteiro e o posicionamento dos passos variaram com as três condições. As relações foram mais claras no plano frontal (R² até 0,52 no passo perturbado) que no sagital (R² ≤ 0,13); o vínculo dependeu também da fase do passo. | Translações breves da esteira durante caminhada, com estratégia de recuperação medida por colocação do pé. | Estudo experimental. | [Leestma et al., 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10112983/) | Apoia variar direção, intensidade e fase do contato ao avaliar recuperação. Não estuda socos, jogadores em colisão, corrida de futebol ou golpes intencionais. |
| Controle de locomoção de bípede simulado | SIMBICON produz marcha em várias direções e outros movimentos em simulação física; a figura do artigo mostra resposta a empurrão diagonal de 350 N durante 0,2 s. O artigo descreve modelos 2D/3D e contato resolvido com restrições. | Personagens simulados no artigo de computação gráfica; o empurrão ilustrado é uma condição de demonstração, não uma força-alvo humana. | Método publicado e demonstração de simulação. | [Yin, Loken e van de Panne, SIGGRAPH 2007](https://www.microsoft.com/en-us/research/wp-content/uploads/2007/08/Yin_SIG07.pdf) | Evidência de viabilidade de controlador por feedback e de teste com perturbações. Não fornece um jogador pronto, regra de ataque ou parâmetros diretamente aplicáveis. |
| Sequência de chute de peito do pé | 20 jogadores homens semiprofissionais; chutes para bola tamanho 5 em laboratório, com aproximações de 0°, 30–45° autoselecionados e 67,5°. A cinemática e a cinética mudam entre tronco/lombo-pelve, quadril e joelho; os autores descrevem formação e liberação em duas fases da “tension arc”. | Câmeras 3D e plataforma de força a 1.000 Hz; aproximação de 3 m; alvo a 4 m. | Estudo experimental biomecânico. | [Augustus, Hudson e Smith, 2024](https://eprints.chi.ac.uk/id/eprint/7312/1/Multiplanar%20lumbar%2C%20pelvis%20and%20kick%20leg%20sequencing%20during%20soccer%20instep%20kicking%20from%20different%20approach%20angles%20%282024%29%20Augustus%2C%20Hudson%2C%20Smith.pdf) | Sustenta que tronco, pelve, perna de apoio e perna de chute devem ser estudados como cadeia coordenada e que a aproximação importa. É chute de peito do pé em jogadores experientes, não trivela, bico, chute em pessoa ou movimento livre em partida. |
| Soco de boxe contra cabeça instrumentada | 7 boxeadores olímpicos deram 18 socos retos ao rosto/mandíbula de um manequim Hybrid III. Força média calculada: 3.427 ± 811 N; velocidade da mão: 9,14 ± 2,06 m/s; massa efetiva: 2,9 ± 2,0 kg. | Socos de boxe em alvo instrumentado; a força foi calculada a partir da resposta dinâmica do manequim. | Estudo experimental. | [Walilko, Viano e Bir, 2005](https://bjsm.bmj.com/content/39/10/710.abstract) | É dado de boxe olímpico e impacto de cabeça, associado a lesão; não é faixa segura, nem força média de soco de um personagem, nem calibração de contato corpo-corpo no jogo. Não modelar dano a partir deste número. |
| Empurrar/puxar e estabilidade do apoio | 8 adultos saudáveis sentados fizeram esforços máximos de 5 s contra uma alça estável ou instável; a força máxima de empurrar/puxar foi, em média, 38% maior com alça estável. | Ensaio ergonômico de mão-alça fixada ou articulada; não envolve alvo humano móvel. | Estudo experimental biomecânico. | [Seo e Armstrong, 2009](https://pubmed.ncbi.nlm.nih.gov/19941188/) | Mostra que as condições de apoio/contato alteram força e postura. A alça fixa e a postura sentada não são comparáveis a empurrar ou puxar um adversário durante uma partida. Não usar o percentual como parâmetro do jogo. |
| Juntas e corpos articulados no Bevy | A documentação do plugin descreve juntas esféricas para ragdolls e compara coordenadas reduzidas com restrições: a primeira não viola as juntas, enquanto o método por restrições pode violá-las se o solver não convergir. | Documentação do plugin Rapier para Bevy; não comprova compatibilidade de versão com a versão Bevy deste projeto. | Documentação técnica oficial. | [Juntas do Rapier/Bevy](https://www.rapier.rs/docs/user_guides/bevy_plugin/joints/) e [tipos de restrição](https://rapier.rs/docs/user_guides/bevy_plugin/joint_constraints/) | Opção para avaliar num protótipo futuro; não foi escolhida e não entrega controle de partida nem sincronização multiplayer. |
| Dinâmica de corpos/juntas e contatos | MuJoCo documenta modelos de corpos, juntas, geometrias, tendões, atuadores e passo de simulação, com API em C/C++. O repositório declara licença Apache-2.0. | Ferramenta de simulação, com modelo e integração próprios; não é um plugin Bevy pronto. | Documentação e código oficiais. | [Visão geral do MuJoCo](https://mujoco.readthedocs.io/en/stable/overview.html) e [licença](https://github.com/google-deepmind/mujoco/blob/main/LICENSE) | Bom comparador ou ambiente de experimento; adoção no produto exigiria estudar integração e autoridade de contato com a física de bolas já existente. |

Os valores acima descrevem experimentos, modelos e ferramentas em seus próprios contextos. Não são constantes recomendadas para o jogo. Não foi encontrada, nesta rodada, uma medição pública diretamente equivalente a socar/chutar outro jogador dentro de uma simulação física de partida, nem dados suficientes para fechar forças de empurrão/puxão entre jogadores.

## 4. Contatos e técnicas avaliadas

| Interação | Evidência disponível | Modelos considerados | Recomendação e justificativa | Lacuna |
|---|---|---|---|---|
| Pé → bola | O dossiê compartilhado já reúne estudos de duração e força do chute e a resposta atual do solver. O estudo de Augustus et al. sustenta uma sequência coordenada da cadeia corporal no chute de peito do pé. | Contato do segmento do pé com resposta de impulso e momento no ponto de contato; trajetória articulada controlada por alvos dinâmicos. | Reutilizar os dados da bola e separar o contato da bola das ações contra jogadores. Preservar o ponto e a velocidade reais do pé, pois contato excêntrico muda rotação. | O chute livre exige que apoio e tronco reajam; a atual ferramenta de golpe não substitui um atleta articulado completo. |
| Punho/pé → outro jogador | Estudo de boxe oferece um caso instrumentado de soco no manequim, mas não de adversário vivo em partida. Não há medida equivalente localizada para chute em jogador. | Corpos articulados dinâmicos, com contato entre os proxies e impulso/tendência angular aplicados aos dois participantes; ação é um alvo de movimento limitado, não teleporte de hitbox. | Tratar como contato recíproco entre jogador atacante e atingido. O resultado deve surgir da velocidade, orientação, apoio, ponto de contato e estado de ambos. Não copiar valores de boxe para dano ou força do jogo. | Zonas atingíveis, regras de alvo, bloqueio, interrupção, dano/atordoamento e limites de ação não foram especificados. |
| Tronco/membros → outro jogador sem golpe | Estudos de equilíbrio e SIMBICON sustentam testar empurrões como perturbações capazes de mudar o passo e o momento do corpo. | Colisão passiva entre os corpos articulados com resposta nos dois lados; contato do jogador também afeta a colocação do pé e recuperação. | Distinguir colisão incidental de ação deliberada, pois podem ter regras e controladores diferentes. | Falta fonte para calibração de colisão entre atletas do jogo e decisão sobre queda/recuperação. |
| Mãos → outro jogador (empurrar/puxar) | O estudo ergonômico de alça estável/instável mede esforço contra um objeto e não contra um jogador móvel; portanto não fornece valor transferível para esta partida. | Empurrar como força/impulso de contato através das mãos; puxar exige contato persistente ou mecanismo de agarrar enquanto a ação durar. | Não representar puxão como força aplicada à distância sem vínculo de contato. Separar contato contínuo de impacto rápido. | Precisam ser definidos duração, soltura, cancelamento, alvos e comportamento durante perda de equilíbrio. |
| Pé ↔ plano de apoio | A literatura de recuperação considera base de apoio, posicionamento do pé e momento angular; o modo usa plano rígido provisório. | Contato de apoio com atrito e suporte de peso. | O plano genérico permite pesquisar postura e apoio sem alegar grama real. | Coeficiente de atrito e resposta do apoio ainda precisam de hipótese e calibração próprias. |

### Invariante candidato do contato

Quando os dois participantes são dinâmicos, um impacto deve gerar uma única interação no ponto comum de contato e uma resposta compatível nos dois corpos, incluindo momento angular quando houver braço de alavanca. A solução atual de bola e interator precisa ser revisitada antes de juntar esse fluxo: o dossiê [[../00 - Base compartilhada/5.1 - Interações da bola com o corpo humano e a trave]] registra que certas rotinas atualizam a bola, mas não mantêm um personagem vivo com juntas e contatos recíprocos. Não somar um impulso aplicado à bola ou jogador a outro impulso equivalente aplicado manualmente ao mesmo evento.

## 5. Movimento, atuação e apresentação

- **Locomoção:** mapear a entrada em objetivos de direção/ritmo para um controlador que observe o estado e produza torques ou comandos limitados de junta. SIMBICON é uma referência publicada de controle por feedback para movimento físico de bípede; deve ser comparada com uma animação de referência e não adotada sem teste no caso do projeto.
- **Equilíbrio:** acompanhar suporte dos pés, estado do centro de massa e momento angular do corpo. XCoM/MoS pode ser uma métrica inicial, desde que sua hipótese e alcance sejam respeitados. A colocação do passo, o tronco e os braços podem participar da recuperação; não limitar a recuperação a teleportar o centro de massa ou a corrigir só a orientação da raiz.
- **Chute na bola:** manter a cadeia de movimento e o contato da bola como ação específica, com as propriedades da bola vindas dos dossiês existentes. A pose do pé deve ser a que participou do contato.
- **Soco/chute em jogador:** usar trajetória de membro como alvo/controlador para o atacante; o jogador atingido continua tendo estado físico próprio. A ação pode falhar ou causar contato excêntrico por erro de tempo/orientação, mas o projeto ainda não definiu a mecânica de acerto ou os efeitos de jogo.
- **Empurrão/puxão:** são ações distintas de um impacto curto. Empurrar pode manter contato por algum intervalo; puxar requer vínculo ou contato sustentado. A regra exata não está decidida.
- **Apresentação:** renderizar uma pose derivada do estado físico e das articulações/proxies. Animação pode orientar um alvo de movimento, mas não deve mostrar um golpe que colidiu numa pose diferente daquela desenhada.
- **Tempo e rede:** não escolher frequência de simulação, predição, rollback ou autoridade nesta pesquisa. Se “multiplayer” significar jogo em rede, pesquisar esses requisitos separadamente antes de alterar a arquitetura atual.

## 6. Cenários de validação derivados das fontes

| Cenário inicial | Variação controlada | Resultado a observar | Referência/alvo publicado | Pendência |
|---|---|---|---|---|
| Jogador parado e em marcha | Perturbação lateral/frontal aplicada em apoio duplo, apoio simples e transição do passo | Movimento do CoM, momento angular, passo corretivo e tempo até recuperar postura estável | Estudos de perturbação indicam que magnitude, direção e fase mudam resposta; não existe tolerância universal do jogo | Definir modelo de atleta e critério de recuperação. |
| Caminhada e corrida com comando de direção | Intensidade e direção da entrada; mudança de direção | Aderência do pé, ausência de teleportes, controle sem perda artificial de apoio | SIMBICON demonstra controle físico em várias direções; dados não prescrevem um padrão de movimento para este jogo | Escolher baseline e controlar a complexidade por etapa. |
| Dois jogadores parados, depois em movimento | Contato passivo no tronco ou membro, com variação de lado e direção | Resposta nos dois corpos, impulso e momento coerentes, sem penetração persistente, e início de recuperação | Nenhum alvo numérico direto reunido | Definir critérios do jogo e revisar conservação de momento. |
| Jogador atacante executa soco ou chute contra outro | Distância, tempo, orientação, membro, ponto central/excêntrico e estado do alvo | Contato visível e físico, reação do atacante e alvo, resultado do golpe coerente com entrada; ausência de golpe invisível | Boxe contra manequim só é referência de contexto, não alvo de força | Alvo válido, regras de acerto, dano/queda e forças continuam abertos. |
| Jogador chuta a bola | Pé de apoio, aproximação, orientação e contato de bico/peito/parte externa/colocado | Velocidade e rotação da bola; reação do atacante; apoio e recuperação depois do contato | Dossiê da bola e referências de chute de futebol | Distinguir a ação que atingiu a bola da que atingiu jogador. |
| Mãos empurram ou puxam outro jogador | Contato mantido versus soltura; alvo estável versus em movimento | Continuidade do contato, reação bilateral e encerramento da ação | Sem referência experimental diretamente equivalente | Definir restrições de agarrar/puxar e regras de interrupção. |
| Vários contatos no mesmo passo | Um jogador ataca enquanto recebe outro contato e pode tocar o chão ou a bola | Estabilidade do solver, ordenação dos contatos, resposta sem energia artificial e leitura visual | Não há referência direta reunida para combate multiplayer físico | Só validar quando o modelo com múltiplos corpos existir. |

Esses casos são uma matriz inicial, não um gate de produto aprovado. Onde não há referência numérica publicada comparável, a tolerância física permanece pendente; não atribuir um valor arbitrário como se viesse de um estudo.

## 7. Síntese

### Achados sustentados

- O equilíbrio dinâmico depende da velocidade do corpo e do suporte, não apenas da projeção estática do CoM.
- Perturbação varia com magnitude, direção e momento dentro do passo; a colocação do pé é uma resposta, mas tronco e momento angular também participam.
- Controladores por feedback para bípedes fisicamente simulados são viáveis em tempo real em pesquisas de animação física; contato com empurrão é caso demonstrado, porém não é um controlador completo do produto.
- Chutar a bola envolve uma sequência de tronco, pelve, perna de apoio e perna de chute; mudar a aproximação altera a coordenação.
- Socar/chutar jogadores é um contrato de contato diferente do contato com a bola. Os dados de boxe são uma medida de impacto contra cabeça instrumentada, não uma calibração de golpe de videogame.
- O projeto ainda não tem um modelo de jogador ECS articulado nem suporte declarado de multiplayer; o código de interator inspecionado foca ações contra a bola. A classificação atual do contexto como produto de uso local descreve o estado do projeto, não invalida a ideia agora confirmada.

### Decisões candidatas para implementação

- Manter ações dirigidas à bola e ações dirigidas a jogadores como alvos e eventos distintos, mesmo quando compartilham segmentos corporais.
- Prototipar com apoio plano genérico; não atribuir propriedades de grama nesta etapa.
- Avaliar primeiro um controle físico por feedback e uma referência de movimento/pose com corpo dinâmico; não selecionar solver ou dependência apenas por conveniência documental.
- Dar autoridade de contato a um único caminho físico para cada interação e conferir a reação de ambos os corpos.
- Separar a decisão de multiplayer local/remoto da decisão de contato físico. Se houver rede, criar pesquisa de sincronização e autoridade antes de implementação.

### Hipóteses que ainda precisam de validação

- Qual parte da pose precisa ser totalmente dinâmica para o jogador perceber controle livre sem que o modo se torne difícil de conduzir.
- Que feedback de equilíbrio, passos e recuperação o jogo precisa para que impactos sejam legíveis e jogáveis.
- Como entrada de soco/chute é iniciada, orientada, cancelada e limitada; se bloqueios ou esquivas existem.
- Se contatos podem ocorrer entre quaisquer participantes ou só entre adversários e que resultados produzem.
- Se caídas, dano, invulnerabilidade, faltas, punições ou respawn fazem parte do modo. Nada disso foi confirmado.
- Como os sistemas de contato de bola e personagem compartilham um solver sem duplicação de impulso.

### Dados ausentes e próxima pesquisa

1. Confirmar se multiplayer é local, online ou ambos; não inferir arquitetura de rede.
2. Definir classes de participante/alvo, regras de equipe e resultados esperados após soco, chute, empurrão ou puxão.
3. Pesquisar antropometria e distribuição de massa para o modelo de jogador que o produto pretende representar; decidir adulto/criança só se isso for requisito.
4. Reunir dados biomecânicos diretamente comparáveis para contato corpo-corpo e impactos de chute, incluindo incerteza e condições experimentais.
5. Definir um experimento de protótipo comparando controle por feedback, referência de pose e uma infraestrutura articulada; medir estabilidade, latência do controle e custo por personagem.

### Componentes potencialmente compartilhados com outros modos

Articulações, apoio, controle de equilíbrio, contato bilateral entre corpos e recuperação talvez se repitam em outros modos. Ainda não foram comparados com os modos de tênis, basquete, vôlei ou obstáculos; não generalizar nem criar um motor comum nesta etapa.

## Referências

1. Hof, A. L.; Gazendam, M. G. J.; Sinke, W. E. **The condition for dynamic stability.** *Journal of Biomechanics*, 38(1), 1–8, 2005. [PubMed](https://pubmed.ncbi.nlm.nih.gov/15519333/).
2. Leestma, J. K. et al. **Linking whole-body angular momentum and step placement during perturbed human walking.** *Journal of Experimental Biology*, 226(6), jeb244760, 2023. [Artigo e conjunto de dados](https://pmc.ncbi.nlm.nih.gov/articles/PMC10112983/).
3. Yin, K.; Loken, K.; van de Panne, M. **SIMBICON: Simple Biped Locomotion Control.** ACM SIGGRAPH, 2007. [Artigo](https://www.microsoft.com/en-us/research/wp-content/uploads/2007/08/Yin_SIG07.pdf).
4. Augustus, S.; Hudson, P. E.; Smith, N. **Multiplanar lumbar, pelvis and kick leg sequencing during soccer instep kicking from different approach angles.** *Journal of Biomechanics*, 163, 111920, 2024. [Artigo](https://eprints.chi.ac.uk/id/eprint/7312/1/Multiplanar%20lumbar%2C%20pelvis%20and%20kick%20leg%20sequencing%20during%20soccer%20instep%20kicking%20from%20different%20approach%20angles%20%282024%29%20Augustus%2C%20Hudson%2C%20Smith.pdf).
5. Walilko, T. J.; Viano, D. C.; Bir, C. A. **Biomechanics of the head for Olympic boxer punches to the face.** *British Journal of Sports Medicine*, 39(10), 710–719, 2005. [Resumo e método](https://bjsm.bmj.com/content/39/10/710.abstract).
6. Seo, N. J.; Armstrong, T. J. **Biomechanical analysis for handle stability during maximum push and pull exertions.** *Ergonomics*, 52(12), 1568–1575, 2009. [Artigo no PubMed](https://pubmed.ncbi.nlm.nih.gov/19941188/).
7. Rapier. **Bevy plugin: joints and joint constraints.** [Juntas](https://www.rapier.rs/docs/user_guides/bevy_plugin/joints/) · [Coordenadas reduzidas e restrições](https://rapier.rs/docs/user_guides/bevy_plugin/joint_constraints/).
8. Google DeepMind. **MuJoCo documentation: overview** and [Apache-2.0 license](https://github.com/google-deepmind/mujoco/blob/main/LICENSE). [Visão geral](https://mujoco.readthedocs.io/en/stable/overview.html).
9. Projeto `sala_bolas`: `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Roteiro geral de pesquisa por modo de jogo.md`; `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/01 - Modelo de pesquisa por modo de jogo.md`; `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Base compartilhada/5.1 - Interações da bola com o corpo humano e a trave.md`; `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/5.2 - Movimento articulado dos personagens - técnicas, dados e roteiro de pesquisa.md`; `docs-mentor/skills/bevy-articulated-mechanics/SKILL.md`; `docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md`; `src/physics/interactor.rs`.
