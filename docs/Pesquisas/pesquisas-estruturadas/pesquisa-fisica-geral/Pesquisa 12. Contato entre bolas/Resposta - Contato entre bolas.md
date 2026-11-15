# Resposta · Pesquisa 12 · Contato entre bolas

Resposta às perguntas G1 a G7 de `Pergunta - Contato entre bolas.md` (`TASK-RF-026`, F3 do épico `TASK-RF-023`). Levantamento feito em 15/11/2026.

Situações: **medido**, **documentado oficialmente** (manual de código DEM), **derivado** (cálculo escrito aqui), **já sustentado no projeto**, **hipótese de projeto** ou **desconhecido**. As fontes estão numeradas no fim. Uma fonte marcada "citado, não lido" ou "só o resumo lido" sustenta a direção da escolha, não um número.

## Resumo para a F4

| Parte do contato | Recomendação | Situação |
|---|---|---|
| Normal | Hertz com grandezas efetivas do par (R*, E*, m*), pela `ElastomerPowerLaw` que o motor já usa, e amortecimento casado com a restituição; força normal nunca negativa | já sustentado no projeto (Pesquisa 3, 06_bola_contra_bola) e documentado oficialmente (DEM) |
| Tangencial | mola tangencial com histórico por par (Mindlin), limitada por Coulomb (μ · F_n), com amortecimento; reação igual e oposta e torque nas duas bolas | já sustentado para bola–superfície (05_atrito_spin_rolamento), documentado oficialmente (DEM) |
| Rolamento e pivô entre bolas | torque de rolamento pequeno (da ordem da `rolling_resistance_base`) e torque de pivô de Hertz, os dois limitados para nunca inverter o giro | parcial: família de modelos documentada, parâmetros entre bolas desconhecidos |
| Combinação de perfis | E* e R* físicos; restituição e atrito por par, com tabela por par de categorias e regra padrão | documentado oficialmente (DEM) |
| Muitos contatos e repouso | soma das forças de todos os pares, micro-passos de 20 µs, mola tangencial (sem ela a pilha escorrega devagar), repouso só quando todos os vizinhos repousam | derivado e hipótese de projeto |
| Detecção | todos os pares a cada subpasso (1.770 pares para 60 bolas), sem CCD na faixa do globo; o TOI analítico que já existe fica como proteção | derivado |
| Validação | os testes de referência de Chung e Ooi com duas esferas (1, 7, 8 e 9), conservação, pêndulo de Newton e pilha em repouso | documentado (artigo de referência) |

A recomendação fica dentro da decisão D3 do épico (penalidade viscoelástica contínua). Nada encontrado contraria a D3.

## G1 · Contato normal entre duas esferas deformáveis

**O que o projeto já sustenta.** A Pesquisa 3 já cobre:
- Hertz esfera–esfera com R* e E*;
- a lei de potência genérica;
- Kelvin–Voigt, Hunt–Crossley (inclusive parametrizado pela restituição) e Lankarani–Nikravesh;
- o problema da força negativa na separação (§18 da resposta da Pesquisa 3).

O `06_bola_contra_bola.md` já escreve as grandezas efetivas:
- m* = m₁m₂/(m₁+m₂);
- R* = R₁R₂/(R₁+R₂);
- 1/E* = (1−ν₁²)/E₁ + (1−ν₂²)/E₂.

**O que os códigos DEM fazem** [1]:
- o modelo de Hertz do LIGGGHTS (Hertz–Mindlin) calcula as rigidezes e os amortecimentos normal e tangencial a partir de E e ν de cada tipo de partícula e da **restituição por par de tipos**;
- a sobreposição é δ_n = R_i + R_j − d;
- as fórmulas aparecem como imagem na página e não foram transcritas aqui.

**Consequência para o motor.**
- **Força:** no contato bola–bola, a força é a mesma lei de potência do contato bola–superfície, com k vindo de E* e R* do par.
- **Duas bolas de sorteio iguais:** R* = R/2 e E* = E/(2(1−ν²)). Com o peso da bola, o raio de contato é o mesmo do contato com plano rígido (Pesquisa 12 confirma o cálculo do dossiê da bola, arquivo 2, §3: a = 1,45 mm a 55 Shore A).
- **Amortecimento:** escolhido para reproduzir a restituição do par na velocidade de impacto, pelo mesmo mecanismo que o solver usa hoje contra superfícies.
- **Força normal:** limitada a valores não negativos, para não colar as bolas na separação.

**Estado:** respondida. Base do projeto e manual oficial; nenhum número novo é necessário para a lei.

## G2 · Contato tangencial entre duas esferas que giram

**O que o projeto já sustenta.** O `05_atrito_spin_rolamento.md` já tem a mola tangencial de Mindlin limitada por Coulomb: F_t = min(μ · F_n, k_t · |ξ| + c_t · |u|). O catálogo confirma k_t/k_n = 2/3 para ν = 0,5. A troca de giro do par está em `06_bola_contra_bola.md`, §4, hoje no modo de impulso:
- velocidade relativa do ponto de contato com ω₁ e ω₂;
- massa tangencial efetiva 1/m_t = 1/m₁ + 1/m₂ + R₁²/I₁ + R₂²/I₂.

**O que os códigos DEM fazem.** No LIGGGHTS, o deslocamento tangencial δ_t é guardado por contato e **truncado para satisfazer o critério de escoamento por atrito** [1]. É a mola com histórico e limite de Coulomb. Os testes de referência de Chung e Ooi verificam justamente a restituição tangencial, a velocidade angular final e o ângulo de rebote [2].

**Por que a mola, e não só Coulomb regularizado.** Bolas de borracha agarram e invertem a força tangencial durante o impacto. Esse é o comportamento de "agarra e escorrega" de Cross (2002), já citado no dossiê da bola, arquivo 2, §4, com e_x de +0,1 a +0,3. Só uma mola tangencial reproduz isso. O Coulomb regularizado também não segura uma pilha em repouso (G4).

**Consequência para o motor.**
- **Estado por par:** cada par em contato guarda o vetor de deslocamento tangencial, que precisa de memória fixa por par (até 1.770 pares para 60 bolas). Pelo contrato do épico, nada de `Vec` alocado no laço de subpassos.
- **Força e torque:** aplicados nas duas bolas com sinais opostos, cada uma com o próprio torque R × F.
- **Ajuste na F5:** k_t/k_n = 2/3 como ponto de partida; μ do par pela regra de G5; a restituição tangencial calibrada contra o 0,30 do perfil.

**Estado:** respondida para o modelo. O atrito borracha–borracha medido continua lacuna do dossiê da bola (D5).

## G3 · Resistência ao rolamento e ao giro entre bolas

**Fonte.** Ai, Chen, Rotter e Ooi (2011) revisam os modelos de resistência ao rolamento usados em DEM e os classificam em quatro famílias [3]:
- torque constante na direção do giro;
- viscoso;
- mola e amortecedor elastoplástico;
- independente do contato.

Uma fonte secundária diz que o tipo mola e amortecedor elastoplástico dá torques estáveis em todos os critérios; não foi conferido no original. A ligação entre deslizamento e giro num contato seco está em Farkas, Bartels, Unger e Wolf (2003): o atrito e o torque estão acoplados, e um disco que desliza e gira para os dois movimentos no mesmo instante [4].

**Quando importa no globo.** O globo da Caixa mantém uma camada rasa de bolas no fundo (arquivo do modo Sorteio, §4). Nela, bolas rolam umas sobre as outras e sobre a parede. Sem resistência ao rolamento, a camada fica "líquida" demais e as bolas nunca se acomodam entre os golpes das barras.

**Proposta.**
- **Rolamento:** torque de rolamento com o mesmo coeficiente da bola contra superfície (`rolling_resistance_base` de 0,003, arquivo 3 do dossiê da bola) como ponto de partida.
- **Pivô:** torque de Hertz (3π/16) · μ · F_n · a, como no dossiê da bola, arquivo 2, §5.
- **Limite:** nenhum torque pode inverter o sentido do giro num subpasso.
- **Modelo:** a escolha entre torque constante e mola elastoplástica fica para o plano da F4, depois de ler Ai et al. no original.

**Estado:** parcial. Família de modelos conhecida; parâmetros entre bolas de borracha desconhecidos (hipótese de projeto).

## G4 · Muitos contatos ao mesmo tempo e bolas em repouso

**Como a penalidade trata vários contatos.** Cada par contribui com a sua força, e a força total numa bola é a soma. Não há sistema a resolver, ao contrário do contato rígido com complementaridade, descartado na D3. É por isso que os códigos DEM [1] e o modelo da D3 escalam para muitas partículas.

**Condição de passo.** O contato mais curto da bola de sorteio dura cerca de 2,4 ms (extremo rígido da faixa, dossiê da bola, arquivo 2, §2). Com micro-passos de 20 µs, isso dá ao menos 120 micro-passos por contato. Com essa resolução, a lei de potência é integrada sem ganho de energia perceptível; a Pesquisa 11 do projeto trata do passo e da estabilidade em geral. **Derivado.**

**Pilhas em repouso** (derivado e hipótese de projeto, a provar em teste na F4):
- **Escorregamento lento:** sem mola tangencial, uma bola apoiada em duas outras escorrega devagar, porque o Coulomb regularizado permite deslizamento a qualquer força tangencial. A mola de G2 segura a pilha enquanto a força tangencial fica abaixo de μ · F_n.
- **Tremor:** o amortecimento normal precisa existir também em velocidade baixa. A tabela de restituição da bola já dá 0,85 perto de zero, ou seja, há perda em todo toque.
- **Repouso:** uma bola só dorme se todos os vizinhos em contato estiverem parados, e acorda quando qualquer vizinho se mexe. O `sleep_velocity_threshold` de 0,03 m/s do perfil vale por bola, e a F4 estende a regra ao grupo.
- **Prova:** a telemetria mínima do contrato do épico (energia total, momento e contatos por passo) é o meio de provar que a pilha não ganha energia.

**Estado:** parcial. Mecanismos claros, sem número de referência para pilhas de borracha; o teste da F4 é a prova.

## G5 · Combinação de dois perfis diferentes

**O que os códigos DEM fazem** [1]:
- módulo de Young e coeficiente de Poisson são **por tipo** de partícula, combinados em E*;
- restituição e atrito são **por par de tipos**, numa matriz n × n.

Não há uma regra universal para combinar duas restituições. O `06_bola_contra_bola.md`, §3, já dizia isso e propõe a energia dissipada em cada bola na proporção da energia elástica que cada uma guarda.

**O motor hoje.** O atrito bola–superfície é a média aritmética entre a base da bola e o μ da superfície (dossiê da bola, arquivo 4, §5). O `06_bola_contra_bola.md` sugere a média geométrica para o par de bolas.

**Proposta para a D4.**
- **E*, R* e m*:** pela física (G1).
- **Restituição do par:** para duas bolas do mesmo perfil, a tabela de restituição do perfil, na velocidade normal relativa. Para perfis diferentes, a regra física do `06_bola_contra_bola.md` (energia por bola), com tabela por par de categorias quando houver medição.
- **Atrito do par:** tabela por par de categorias, com a média aritmética como regra padrão, a mesma do contato bola–superfície.
- **Duas bolas de sorteio:** qualquer média devolve a base do perfil (1,00 e 0,85). Foi por isso que o dossiê da bola escolheu a base de borracha contra borracha.

**Estado:** respondida para a regra; os valores medidos de pares de borracha continuam lacuna (D5 do dossiê da bola).

## G6 · Casos de validação

**Testes de referência de Chung e Ooi (2011)** [2]: oito testes de impacto no nível da partícula, propostos para verificar códigos DEM com soluções de Hertz e Mindlin. A documentação do Kratos lista os testes com o que cada um verifica [5]:

| Teste | Configuração | O que verifica |
|---|---|---|
| 1 | duas esferas iguais, impacto normal elástico | velocidades depois do impacto; com e = 1, iguais às de antes |
| 2 | esfera contra parede rígida, impacto normal elástico | velocidade de rebote |
| 3 | esfera contra parede, restituições diferentes | se a restituição e a razão de amortecimento batem (conservação da energia) |
| 4 | impacto oblíquo contra plano, velocidade constante, ângulos variáveis | restituição tangencial, velocidade angular final e ângulo de rebote |
| 5 e 6 | impacto oblíquo contra parede com giro inicial | velocidades linear e angular finais |
| 7 | duas esferas iguais, velocidade normal constante, giros diferentes | por simetria, velocidade tangencial final nula |
| 8 | duas esferas de tamanhos diferentes, giros variáveis | velocidades finais das duas; com a segunda bem maior, tende ao caso contra parede |
| 9 | duas esferas iguais, restituições diferentes | restituição e amortecimento casados |

Os testes com duas esferas (1, 7, 8 e 9) são os da F4; os de parede já existem em parte na suíte do motor. Os parâmetros numéricos de cada teste estão no artigo original e em figuras da documentação do Kratos, não transcritos aqui. A F4 precisa ler o artigo para fixar os números esperados.

**Outros casos para a F4:**
- **Conservação:** varredura de choques de duas bolas em ângulos e giros aleatórios com e = 1. O momento linear se conserva sempre, e a energia não pode crescer em nenhum caso.
- **Pêndulo de Newton:** com e ≈ 1, a velocidade passa para a última bola (`06_bola_contra_bola.md`, §6).
- **Choque oblíquo de Kajiyama (2019):** teoria com e = 1 (P52), útil como verificação, não como dado.
- **Pilha em repouso:** três ou quatro bolas empilhadas no fundo de uma tigela ficam paradas por 60 s simulados sem ganho de energia nem escorregamento (G4).
- **Determinismo:** a mesma semente dá a mesma trajetória bit a bit (D5 do épico).

**Medição de borracha contra borracha:** não encontrada. Para a bola contra parede em baixa velocidade, há a lacrosse (0,82 constante de 0,8 a 3,6 m/s, dossiê da bola, arquivo 2, §1); para o par de bolas, a calibração da F5 é a referência.

**Estado:** respondida para a lista; os números esperados de cada teste dependem da leitura do artigo de Chung e Ooi na F4.

## G7 · Detecção e custo

**Quantos pares.** Com 60 bolas, há 60 · 59 / 2 = 1.770 pares. Testar todos a cada subpasso (240 Hz × 4 = 960 por segundo) dá cerca de 1,7 milhão de testes por segundo simulado, uma operação simples por par. Só os pares em contato passam aos micro-passos de 20 µs. **Derivado.**

**Precisa de CCD?** A maior velocidade relativa entre bolas no globo é de cerca de 7 m/s: duas bolas caindo de lados opostos, a 3,6 m/s cada (arquivo do modo Sorteio, §4). Num subpasso de 1,04 ms, isso dá 7,3 mm, muito menos que o raio de 25 mm. Não há como uma bola atravessar outra entre dois subpassos. O `analytical_toi_sphere_sphere` que já existe no solver serve de proteção para velocidades acima disso. **Derivado.** A Pesquisa 10 (alta velocidade e CCD) continua sem resposta, mas não bloqueia o globo.

**Estrutura espacial.** O `06_bola_contra_bola.md` já recomenda a grade espacial só acima de cerca de 100 bolas; até 100 bolas, como na Stresa, todos os pares bastam.

**Estado:** respondida (derivado).

## Matriz de suficiência para a F4

| Pergunta | Evidência e condições | Proposta | Confiança | Bloqueia a F4? | Próxima ação |
|---|---|---|---|---|---|
| G1 normal | Pesquisa 3, 06_bola_contra_bola e manual do LIGGGHTS | Hertz com R* e E* e amortecimento pela restituição | alta | não | — |
| G2 tangencial | 05_atrito_spin_rolamento, LIGGGHTS, Cross 2002 | mola com histórico por par e limite de Coulomb | alta para o modelo | não | memória fixa por par no plano da F4 |
| G3 rolamento e pivô | Ai et al. 2011 (só o resumo), Farkas et al. 2003 (resumo) | torque de rolamento pequeno e pivô de Hertz | média | não | ler Ai et al. no original antes de escolher o modelo |
| G4 muitos contatos | derivado do passo e da mola tangencial | soma de forças, repouso por grupo | média | não | provar com o teste da pilha |
| G5 combinação | LIGGGHTS (por tipo e por par) | E* físico; restituição e atrito por par com regra padrão | alta para a regra | não | — |
| G6 validação | Chung e Ooi 2011 (lista conferida pelo Kratos) | testes 1, 7, 8 e 9, conservação, pêndulo, pilha, determinismo | alta | não | ler o artigo para os números esperados |
| G7 detecção | derivado | todos os pares, sem CCD | alta | não | — |

## Veredito

**Pronta para fundamentar a F4** no que é a lei de contato e os testes. A lei cabe na D3, reaproveita o que o motor já tem e não pede dependência nova.

Limites:
- Os parâmetros do par de borracha (atrito, restituição bola–bola, rolamento entre bolas) não foram medidos. Eles são da F5, e o dossiê da bola já os declara bloqueadores da F5.
- Os números esperados dos testes de Chung e Ooi precisam ser tirados do artigo na F4.
- A escolha do modelo de rolamento depende de ler Ai et al. (2011) no original.

## Fontes

1. LIGGGHTS / CFDEM, documentação do modelo granular de Hertz (gran model hertz). https://www.cfdem.com/media/DEM/docu/gran_model_hertz.html (texto lido; fórmulas em imagem)
2. Chung, Y. C.; Ooi, J. Y. (2011). "Benchmark tests for verifying discrete element modelling codes at particle impact level". *Granular Matter* 13: 643–656. doi:10.1007/s10035-011-0277-0 (existência, oito testes e escopo conferidos por busca; artigo não lido)
3. Ai, J.; Chen, J.-F.; Rotter, J. M.; Ooi, J. Y. (2011). "Assessment of rolling resistance models in discrete element simulations". *Powder Technology* 206(3): 269–282. doi:10.1016/j.powtec.2010.09.030 (só o resumo lido)
4. Farkas, Z.; Bartels, G.; Unger, T.; Wolf, D. E. (2003). "Frictional coupling between sliding and spinning motion". *Physical Review Letters* 90: 248302. arXiv:physics/0210024 (resumo lido)
5. Kratos Multiphysics, "Basic DEM Benchmarking" (lista dos testes de Chung e Ooi). https://kratosmultiphysics.github.io/Kratos/pages/Applications/Discrete_Element_Modelling_Application/General/Basic-DEM-Benchmarking.html
6. Cross, R. (2002). "Grip-slip behavior of a bouncing ball". *American Journal of Physics* 70: 1093–1102 (citado pelo dossiê da bola; não lido nesta pesquisa)

Documentos do projeto usados: `01_fisica_inicial/05_atrito_spin_rolamento.md`, `01_fisica_inicial/06_bola_contra_bola.md`, Pesquisas 3, 6 e 11 de `pesquisa-fisica-geral/`, e o dossiê `pesquisa-bolas/bola-de-sorteio/`.
