# Física dinâmica de bolas de boliche ten-pin reais

Fiz o levantamento de novo com um critério mais rígido: **não vou transformar teste de pista, nota de review ou dado de uma bola anônima em constante física de um modelo comercial específico**.

O resultado principal é este:

> Para **Onyx Polyester, TZone, Storm Mix, Pitch Black, Crown 78U, Phaze II, Venom Shock, Black Widow 3.0 e Energize**, não localizei um estudo público que forneça, para o mesmo exemplar comercial, a matriz completa `rigidez + COR + μs + μk + duração do impacto + deformação + rolling resistance + spin + trajetória`.

O que existe é uma combinação muito útil de três níveis de evidência:

| Nível | O que temos |
|---|---|
| **A — mesmo modelo** | testes reais em pista, algumas velocidades/RPM, breakpoint, flare e formato da trajetória |
| **B — mesma família** | experimentos USBC com polyester, urethane e reactive, muitas vezes com modelos anonimizados |
| **C — bola de boliche genérica** | experimentos instrumentados e modelos físicos de slip, spin, torque, precessão, RG, atrito, óleo e contato |

Isso já é suficiente para construir uma `BowlingBallPhysics` realista, desde que essas categorias não sejam misturadas.

---

# 1. Evidência dinâmica para cada bola identificada

| Modelo | Evidência do próprio modelo | Dados dinâmicos disponíveis | O que **não** encontrei específico |
|---|---|---|---|
| **900 Global Onyx Polyester** | sem estudo instrumentado localizado; descrita/testada como spare ball praticamente reta | comportamento de baixo hook coerente com polyester + diff 0,006 | μ, COR, rigidez, contato, RPM, flare medido |
| **Brunswick TZone Berry Blast** | fabricante caracteriza como low-hook/spare; não localizei ensaio físico instrumentado | trajetória praticamente reta/baixo hook | μ, COR, `F(δ)`, RPM, duração |
| **Storm Mix Black/Silver** | relatos de pista apontam reação urethane suave e contínua, com pouco backend | comportamento controlado; baixo diff | μ, COR, força, duração, slip quantitativo |
| **Storm Pitch Black** | teste independente do modelo em diferentes padrões | reação precoce e suave, melhor em seco/curto | μ, COR, rigidez, duração |
| **Brunswick Crown 78U** | teste independente do modelo | mais continuação e um pouco mais hook que outras 78D | μ, COR, força/deformação |
| **Storm Phaze II** | vários testes independentes; há teste com velocidade/RPM/entry angle | 18 mph, 350 RPM em um ensaio; entry angle médio ~7° | μ, COR, rigidez, duração |
| **MOTIV Venom Shock** | teste independente | leitura de midlane e movimento contínuo | μ, COR, força, duração |
| **Hammer Black Widow 3.0** | vários testes; medição de flare em pista | até ~7,5" de flare em uma configuração publicada | μ, COR, contato |
| **Brunswick Energize** | teste do modelo por jogador experiente | 17,5 mph, 375 RPM, 4000 grit em um teste publicado | μ, COR, rigidez, duração |

A diferença é importante: uma avaliação em pista pode nos dizer que a **Black Widow 3.0 produz muito flare**, mas não permite deduzir algo como `μk = 0,18`. [Bowling This Month](https://www.bowlingthismonth.com/bowling-ball-review/hammer-black-widow-3-0/?utm_source=chatgpt.com)

---

# 2. 900 Global Onyx Polyester

Para a Onyx não apareceu um estudo acadêmico/instrumentado específico do modelo. O que há publicamente confirma seu papel de bola praticamente reta: coverstock polyester, RG alto e differential extremamente pequeno. Uma base independente a coloca no extremo de baixo hook, mas isso é uma classificação de desempenho e não uma medição de atrito. [Tribe Bowling](https://tribebowling.com/balls/900-global/onyx-polyester/?utm_source=chatgpt.com)

Portanto, para a Onyx:

| Fenômeno | Situação |
|---|---|
| coeficiente de atrito individual | **não localizado** |
| COR individual | **não localizado** |
| deformação dinâmica | **não localizada** |
| duração de impacto | **não localizada** |
| rolling resistance | **não localizada** |
| slide→roll | aplicável por física geral |
| efeito do óleo | aplicável por família polyester, mas sem coeficiente individual |
| RG/differential | pode ser usado diretamente no modelo inercial |

A melhor fonte dinâmica para ela acaba sendo a pesquisa USBC que inclui **plastic/polyester dentro do conjunto de bolas testadas**, mas os modelos são anonimizados. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/08ballmotionstudy.pdf)

---

# 3. Brunswick TZone Berry Blast

A Brunswick descreve explicitamente a TZone como uma bola de **baixo potencial de hook**, voltada para spare shooting e condições extremamente secas. Isso é coerente com polyester e construção de baixo desempenho rotacional, mas não constitui ensaio de laboratório. [Brunswick Bowling](https://brunswickbowling.com/products/balls/current/tzone-berry-blast?utm_source=chatgpt.com)

Também não encontrei para a Berry Blast 2025 valores publicados de:

\[
\mu_s,\quad \mu_k,\quad e,\quad k,\quad c,\quad t_c
\]

Então ela pode ser usada como seu **extremo quase-reto de validação**, mas ainda não como fonte de constantes materiais.

---

# 4. Storm Mix Black/Silver

A Mix é interessante porque troca polyester por **urethane**, mantendo uma construção de 3 peças com RG alto e differential de apenas `0,006"`. O fabricante a posiciona explicitamente como uma opção mais reta/previsível, e um teste de usuário experiente descreve uma passagem limpa pela parte intermediária da pista seguida de movimento suave e contínuo. [Storm Bowling](https://www.stormbowling.com/storm-mix-bowling-ball-black-silver?utm_source=chatgpt.com)

Isso é excelente para o videogame porque permite separar:

\[
\text{efeito do core}
\]

de

\[
\text{efeito do coverstock}
\]

Comparar **Onyx ↔ Mix** é quase um pequeno experimento conceitual: inércia relativamente semelhante, química superficial diferente.

Mas, novamente, não apareceu `μ` ou COR medido especificamente na Mix.

---

# 5. Storm Pitch Black

A Pitch Black possui evidência de pista bem melhor. Em teste independente, os jogadores tiveram maior sucesso no padrão seco e apresentaram trajetórias semelhantes. O urethane produziu uma reação **precoce, suave e direta**, característica muito diferente de reactive resin agressiva. [Bowling This Month](https://dev.bowlingthismonth.com/bowling-ball-review/storm-pitch-black/?utm_source=chatgpt.com)

Isso nos permite registrar para validação:

```text
Pitch Black
→ começa a responder relativamente cedo
→ mudança de direção suave
→ menor angularidade no backend
→ boa previsibilidade em pouco óleo
```

Mas não:

```text
PitchBlack.muK = ...
PitchBlack.COR = ...
```

porque esses coeficientes não foram medidos/publicados naquele teste.

---

# 6. Brunswick Crown 78U

A Crown é particularmente boa para estudar a interação **urethane × core mais agressivo**.

O teste independente encontrou mais continuação downlane e um pouco mais de hook que outras bolas 78D, apesar do coverstock duro. O differential de `0,046"` é muito maior que o da Mix e da Pitch Black. [Bowling This Month](https://www.bowlingthismonth.com/bowling-ball-review/brunswick-crown-78u/?utm_source=chatgpt.com)

Isso reforça uma regra importante para o jogo:

> `coverstockType = urethane` não determina sozinho o hook.

A distribuição interna de massa pode alterar muito a forma de resposta.

---

# 7. Storm Phaze II — um dos melhores modelos para validação

Para a Phaze II achei um teste mais útil quantitativamente.

Um ensaio independente da bola utilizou um jogador aproximadamente com:

\[
v_0 \approx18\ mph
\]

\[
\omega_0\approx350\ RPM
\]

em um padrão de 40 pés e 22 mL.

O teste registrou aproximadamente:

\[
\text{entry angle médio}\approx7^\circ
\]

com target médio por volta do board 17 nas setas e breakpoint próximo ao board 7. [Tamer Bowling](https://tamerbowling.com/storm-phaze-ii-bowling-ball-review/?utm_source=chatgpt.com)

Convertendo apenas as condições iniciais:

\[
18\ mph\approx8,05\ m/s
\]

\[
350\ RPM\approx36,65\ rad/s
\]

Esses dados são muito bons para um **caso de validação do seu simulador**, mesmo não sendo laboratório metrológico.

Você poderia futuramente configurar:

```text
Phaze II
v0 = 8.05 m/s
ω0 ≈ 36.65 rad/s
padrão ≈ 40 ft
```

e verificar se o motor gera uma trajetória e entry angle da mesma ordem.

A Bowling This Month também observou maior tração no óleo, menos skid no midlane e uma resposta contínua e controlada no breakpoint. Importante: o campo chamado **“Torque”** nas reviews deles é uma nota proprietária de desempenho, **não torque físico em N·m**. [Bowling This Month](https://dev.bowlingthismonth.com/bowling-ball-review/storm-phaze-ii/?utm_source=chatgpt.com)

---

# 8. MOTIV Venom Shock

O teste independente da Venom Shock encontrou seu melhor comportamento em padrão médio. Os três jogadores observaram boa leitura de midlane seguida de movimento forte e contínuo a partir do breakpoint. [Bowling This Month](https://www.bowlingthismonth.com/bowling-ball-review/motiv-venom-shock/?utm_source=chatgpt.com)

Isso serve como alvo de trajetória:

```text
low RG
moderate differential
+
reactive solid
=
midlane read + continuous backend
```

Não há, porém, publicação de:

\[
\mu(v),\quad COR(v),\quad F(\delta),\quad t_c
\]

para o modelo.

---

# 9. Hammer Black Widow 3.0

A Black Widow 3.0 é a mais interessante para estudar **precessão, track flare e tensor de inércia**.

Em testes independentes, o coverstock mostrou forte tração no midlane e movimento contínuo no backend em óleo pesado. [Bowling This Month](https://www.bowlingthismonth.com/bowling-ball-review/hammer-black-widow-3-0/?utm_source=chatgpt.com)

Em outro ensaio de pista, o flare foi medido em aproximadamente:

\[
7,5"\approx190,5\ mm
\]

naquela configuração específica. O autor também observou que a bola começava a rolar mais “para frente” quando era enviada longe demais do pocket. [Fill The Frames](https://www.filltheframes.com/2024/02/13/hammer-black-widow-3-0-comparison/?utm_source=chatgpt.com)

Esse `7,5"` **não é constante intrínseca da Black Widow**. Flare depende de:

- layout de furação;
- PAP;
- axis tilt;
- axis rotation;
- velocidade;
- óleo;
- superfície;
- differential/int. differential.

Mas é uma referência excelente para saber a ordem de grandeza que um modelo extremo pode atingir.

---

# 10. Brunswick Energize

Para a Energize encontrei um teste do próprio modelo com boas condições iniciais registradas:

\[
v_0=17,5\ mph\approx7,82\ m/s
\]

\[
\omega_0=375\ RPM\approx39,27\ rad/s
\]

massa de 15 lb, layout `55 × 4.5 × 35`, PAP informado e superfície em 4000 grit.

O comportamento relatado foi **hook tardio no midlane + arco forte no backend**, com necessidade de óleo suficiente para gerar comprimento antes da reação. [Bowling Ball](https://www.bowlingball.com/userReviews.aspx?User=cc45240c-ed32-4f37-96af-3d55c120b166\&utm_source=chatgpt.com)

Esse é outro ótimo caso de validação para sua física.

---

# 11. Experimento USBC: movimento controlado por robô

Agora entram os dados realmente fortes.

No **USBC Ball Motion Study**, as bolas foram padronizadas em 15 lb e preparadas em **1000 grit Abralon**. A USBC mediu antes dos lançamentos:

- RG;
- differential;
- intermediate differential;
- spin time;
- coefficient of friction;
- oil absorption.

Os lançamentos ocorreram sobre **AMF HPL 9000 sintético**, com Kegel Offence HV. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/08ballmotionstudy.pdf)

O robô Harry foi ajustado para:

| Parâmetro | Valor |
|---|---:|
| velocidade | **17 mph ≈ 7,60 m/s** |
| rev rate | **275 RPM ≈ 28,80 rad/s** |
| axis rotation | **55°** |
| axis tilt | **13°** |
| superfície da bola | 1000 grit |
| pista | AMF HPL 9000 sintética |

A repetibilidade-alvo era aproximadamente `1/3"` na posição e `0,1 mph` na velocidade a 11 pés. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/08ballmotionstudy.pdf)

Isso é provavelmente o melhor **benchmark geral de lançamento controlado** para o seu jogo.

---

# 12. Um detalhe importante: skid → hook → backend não é exatamente slide → hook → pure roll

A USBC divide visualmente a trajetória em:

\[
\text{skid}\rightarrow\text{hook}\rightarrow\text{backend}
\]

usando regressões de linearidade da trajetória. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/08ballmotionstudy.pdf)

Já a literatura de dinâmica descreve fisicamente:

\[
\text{rolling with sliding}
\rightarrow
\text{transição}
\rightarrow
\text{rolling without sliding}
\]

Essas duas classificações **não devem ser tratadas como perfeitamente idênticas**.

O “backend” da USBC é uma região onde a trajetória volta a ficar aproximadamente linear. O pure roll é definido cinematicamente pela velocidade relativa do ponto de contato se aproximando de zero.

Essa distinção é muito boa para seu motor.

---

# 13. Velocidade de deslizamento

A forma correta é calcular a velocidade do ponto da bola que toca a pista:

\[
\mathbf v_P=
\mathbf v_{CM}
+
\boldsymbol{\omega}\times\mathbf r_P
\]

Esse vetor é justamente a velocidade relativa de deslizamento quando a pista está parada.

King et al. usam essa relação e mostram que a força de atrito é dirigida no sentido oposto a \(\mathbf v_P\). [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Então:

\[
|\mathbf v_P|>0
\]

significa slip.

Quando:

\[
|\mathbf v_P|\rightarrow0
\]

a bola se aproxima de rolling without sliding.

Não encontrei séries públicas `v_slip(t)` para nenhum dos nove modelos comerciais.

---

# 14. Spin medido diretamente dentro de uma bola

O experimento de **King, Perkins, Churchill & Hickland** colocou uma IMU sem fio dentro de uma bowling ball real.

Para um jogador profissional, registraram no fim do lançamento:

\[
305\ RPM
=
31,9\ rad/s
\]

e verificaram que o rev rate **continuou aumentando enquanto a bola percorria a pista**, principalmente antes do impacto com os pinos. A transição entre rolamento com slip e sem slip também foi confirmada por vídeo de **300 fps**. [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Isso responde diretamente a um ponto importante:

> a velocidade angular não deve ficar congelada depois que a bola sai da mão.

O atrito da pista transfere movimento linear para rotação.

---

# 15. Transferência velocidade linear ↔ rotação

Durante o slip, a força de atrito produz simultaneamente:

\[
m\frac{d\mathbf v}{dt}
=
\mathbf F_f
\]

e

\[
\frac{d\mathbf L}{dt}
=
\boldsymbol{\tau}
\]

com:

\[
\boldsymbol{\tau}
=
\mathbf r\times\mathbf F_f
\]

Portanto parte da energia cinética translacional é dissipada, mas o atrito também altera o estado rotacional.

O experimento instrumentado mostrou justamente crescimento de RPM durante a passagem pela pista. [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Para seu jogo, isso significa que:

```text
linearVelocity
angularVelocity
```

não podem ser atualizadas independentemente.

---

# 16. Atrito longitudinal e lateral

King et al. apresentam uma aproximação em que:

\[
\mathbf F_f
=
\mu_kmg
\left(
-\cos\alpha\,\hat e_t
+
\sin\alpha\,\hat e_n
\right)
\]

onde \(\alpha\) descreve a diferença entre a direção da velocidade do centro e a velocidade do ponto de contato.

Assim:

\[
F_{\parallel}
=
-\mu_kmg\cos\alpha
\]

produz **desaceleração**, enquanto:

\[
F_{\perp}
=
\mu_kmg\sin\alpha
\]

é a componente responsável por curvar a trajetória. [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Esse é um conceito extremamente útil para o jogo: o hook não precisa ser uma força lateral inventada.

Ele emerge do vetor de slip.

---

# 17. Mudança do eixo de rotação

A mesma pesquisa mostrou que o torque da pista altera:

- o módulo do momento angular;
- sua direção;
- a localização instantânea do spin axis.

O eixo migra sobre a superfície da bola. A intensidade dessa migração depende fortemente do **tensor de inércia** e da diferença entre os momentos principais. [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Isso explica o track flare.

O paper também destaca que flare coloca regiões ainda secas do coverstock em contato com a pista, aumentando novamente o atrito disponível. [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Portanto uma Black Widow 3.0 ou Energize não deveria ser simulada simplesmente com:

```ts
I = scalar
```

O correto seria algo como:

```ts
Ibody = mat3(
  Ixx, 0,   0,
  0,   Iyy, 0,
  0,   0,   Izz
)
```

---

# 18. Influência experimental do RG

A USBC colocou isso à prova com câmera de alta velocidade e **37 jogadores**.

O primeiro estudo extremo mostrou que um jogador típico de aproximadamente 300 RPM podia apresentar cerca de **37 RPM de diferença** entre bolas de RG extremamente baixo e extremamente alto, mantendo massa equivalente. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf)

Quando a USBC restringiu a comparação a uma faixa mais prática:

\[
RG=2,46"\rightarrow2,62"
\]

a diferença típica encontrada ficou em aproximadamente:

\[
\boxed{19\ RPM}
\]

para um jogador de 300 RPM. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf)

Isso é dado experimental excelente.

---

# 19. Por que RG muda a rotação

Como:

\[
I=mk^2
\]

uma bola de mesmo peso com \(k\) menor apresenta menor momento de inércia sobre aquele eixo.

Para um mesmo torque:

\[
\boldsymbol{\alpha}
=
\mathbf I^{-1}\boldsymbol{\tau}
\]

Logo, uma bola low-RG responde rotacionalmente mais facilmente.

A USBC descreve justamente isso: low RG permite que o atrito adicione rotação mais cedo, enquanto high RG resiste mais à aceleração rotacional. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf)

Isso é diretamente aplicável a:

```text
Onyx/Mix       ~ high RG
Pitch Black    ~ medium RG
Crown 78U      ~ medium-low RG
Black Widow    ~ low RG
Phaze II       ~ low RG
Venom Shock    ~ low RG
Energize       ~ low RG
```

---

# 20. Differential RG — experimento controlado

A USBC construiu bolas experimentais com:

\[
RG=2,5,\ 2,6,\ 2,7"
\]

e:

\[
\Delta RG=0,030,\ 0,060,\ 0,080"
\]

para separar os efeitos. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf)

O resultado geral foi que differential teve forte efeito sobre hook/flare. Na combinação `RG = 2,7"`, alterar:

\[
0,030"\rightarrow0,080"
\]

gerou aproximadamente:

\[
\text{quase 3 boards de diferença}
\]

e:

\[
\boxed{1,35^\circ}
\]

de diferença no entry angle. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf)

`0,080"` está acima do limite atual de differential, mas foi usado experimentalmente justamente para quantificar o fenômeno.

---

# 21. Aplicando isso aos nossos modelos

| Modelo | RG | Diff | Tendência inercial |
|---|---:|---:|---|
| Onyx | ~2,68 | 0,006 | rotação mais resistente, flare mínimo |
| Mix | ~2,68 | 0,006 | idem |
| Pitch Black | ~2,56 | ~0,023 | resposta moderada |
| Venom Shock | 2,48 | 0,034 | low-RG, flare moderado |
| Crown 78U | 2,549 | 0,046 | bastante potencial de flare para urethane |
| Energize | 2,478 | 0,048 | low-RG assimétrica |
| Phaze II | 2,48 | 0,051 | low-RG/high-diff |
| Black Widow 3.0 | 2,500 | 0,058 | differential próximo do extremo regulamentar |

Essa tabela permite reproduzir a **resposta rotacional relativa** sem conhecer a geometria secreta exata dos cores.

---

# 22. Óleo: efeito experimental fortíssimo

No Ball Motion Study, a USBC concluiu que três dos fatores mais importantes para prever trajetória eram:

\[
\text{coefficient of friction}
\]

\[
\text{oil absorption}
\]

\[
RG
\]

Na fase II, o atrito foi ainda separado em dry-lane COF, rugosidade `Ra`, espaçamento da textura `RS` e **on-lane friction**. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/08ballmotionstudy.pdf)

O on-lane friction não era apenas uma nota subjetiva: era inferido pela **mudança de velocidade da bola ao longo da pista**, medida pelo sistema CATS até 38 pés. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/08ballmotionstudy.pdf)

Infelizmente, a versão pública não lista os valores individuais ligados aos nomes das bolas.

---

# 23. Quanto óleo reactive e urethane removem da pista

A USBC realizou uma simulação de liga com jogadores reais durante três jogos.

A remoção total medida foi:

| Categoria | óleo removido | relativo |
|---|---:|---:|
| reactive moderno | **1483** | **100%** |
| reactive reduzido | **1421** | **96%** |
| urethane | **917** | **62%** | :chatgpt-content-reference{index="29"}


Isso mostra que o contato bola–pista é historicamente dependente.

A bola:

\[
\text{remove / transporta / absorve óleo}
\]

e então muda:

\[
\mu(x,y,t)
\]

para os lançamentos seguintes.

Para um jogo indie isso poderia ser simplificado como:

```ts
laneOil[x][y]
```

em baixa resolução.

---

# 24. Urethane: primeiro lançamento versus bola contaminada com óleo

Outro experimento USBC encontrou que bolas urethane recém-limpas apresentavam mais hook nos primeiros lançamentos.

À medida que o coverstock acumulava óleo, a reação diminuía e se estabilizava. [Bowl.com](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/2023usbc_footprint-research-report.pdf)

Isso é perfeito para explicar por que:

```text
friction ≠ constante da bola
```

Mais correto seria algo como:

\[
\mu_{\rm effective}
=
f(
coverstock,\ surface,\ oil_{lane},\ oil_{ball},
v_{slip},T
)
\]

mesmo que você simplifique bastante essa função.

---

# 25. Valores de atrito — o que realmente temos

Banerjee & McPhee usam em sua simulação representativa aproximadamente:

\[
\mu_{\text{oiled}}\approx0,04
\]

\[
\mu_{\text{dry}}\approx0,20
\]

com bola de 16 lb e 0,217 m de diâmetro. [ResearchGate](https://www.researchgate.net/publication/275540094_A_Volumetric_Contact_Model_to_Study_the_Effect_of_Lane_Friction_and_the_Radii_of_Gyration_on_the_Hook_Shot_in_Indoor_Bowling)

Mas estes números precisam ficar etiquetados como:

> **parâmetros representativos de modelo**, não medições da Phaze II, Pitch Black ou qualquer uma das nossas bolas.

Eles são excelentes como **valores iniciais para protótipo**, não como dados certificados por modelo.

---

# 26. Atrito estático e cinético

Não localizei pares confiáveis:

\[
(\mu_s,\mu_k)
\]

para nenhum dos nove modelos.

King et al. trabalham explicitamente com **coeficiente de atrito cinético** durante a fase de sliding. [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Banerjee & McPhee usam um modelo de contato mais sofisticado, incluindo modelo de bristles capaz de representar:

- dependência com sliding speed;
- efeito Stribeck;
- spin friction;
- transição contínua de regime. [ResearchGate](https://www.researchgate.net/publication/275540094_A_Volumetric_Contact_Model_to_Study_the_Effect_of_Lane_Friction_and_the_Radii_of_Gyration_on_the_Hook_Shot_in_Indoor_Bowling)

Para videogame isso provavelmente é melhor que uma troca instantânea `μk → μs`.

---

# 27. Madeira versus pista sintética

Aqui temos uma diferença entre evidência direta e generalização.

O estudo USBC controlado foi executado em:

\[
\boxed{\text{AMF HPL 9000 sintética}}
\] :chatgpt-content-reference{index="34"}


A literatura teórica trata bowling em madeira ou sintético, mas não localizei uma tabela confiável para nossas bolas do tipo:

| Modelo | madeira | sintético |
|---|---:|---:|
| Pitch Black | μ=? | μ=? |
| Phaze II | μ=? | μ=? |

Portanto, madeira e sintético devem continuar sendo **material pairs separados** no motor.

---

# 28. Concreto, aço, parede, vidro etc.

Não localizei ensaio primário dos nove modelos específicos contra:

- concreto;
- aço;
- vidro;
- paredes;
- obstáculos genéricos.

O vidro aparece na pesquisa USBC de footprint, mas é usado para observar **área de contato estática**, não atrito ou colisão. :chatgpt-content-reference{index="35"}

Logo, não seria correto pegar:

\[
\mu_{\text{dry lane}}=0,20
\]

e usar automaticamente:

```text
bowlingBall × concrete = 0.20
```

Esse é um estudo separado que vale fazer depois.

---

# 29. Deformação: existe um experimento muito útil, mas estático

A USBC colocou bolas urethane sobre **vidro borossilicato** e observou o footprint através de um microscópio.

As amostras apresentaram footprints entre aproximadamente:

\[
2,55\ mm\rightarrow4,12\ mm
\]

no estudo de repetibilidade. [Bowl.com](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/2023usbc_footprint-research-report.pdf)

Foi encontrada forte correlação entre dureza de fabricação e footprint:

\[
d_{\rm footprint}
=
-0,0077H_D+0,7268
\]

em polegadas, com:

\[
R^2=0,8751
\] :chatgpt-content-reference{index="37"}


Isso é evidência clara de **deformabilidade/contact patch**, mas:

> footprint diameter não é profundidade de indentação, não é compressão dinâmica e não fornece diretamente rigidez \(k\).

---

# 30. Exemplo para a Crown 78U — somente como estimativa de família

Inserindo:

\[
H_D=78
\]

na regressão USBC:

\[
d
=
-0,0077(78)+0,7268
\]

\[
d\approx0,1262"
\]

ou:

\[
\boxed{d\approx3,21\ mm}
\]

Isso seria um **footprint estático esperado de uma urethane 78D segundo a regressão**, não uma medição da Crown 78U.

Não use esse `3,21 mm` como deformação vertical.

É o **diâmetro da área de contato**.

---

# 31. Rigidez dinâmica

Para nenhuma das nossas bolas encontrei ensaio público:

\[
F(\delta)
\]

ou:

\[
k_{\rm eff}
=
\frac{dF}{d\delta}
\]

nem:

- força máxima;
- deformação máxima;
- loading/unloading;
- histerese;
- `k` em N/m.

Banerjee & McPhee possuem uma formulação de fundação elástica com springs/dampers distribuídos, mas o próprio artigo indica a necessidade de **identificação experimental dos parâmetros** da bowling ball. [ResearchGate](https://www.researchgate.net/publication/275540094_A_Volumetric_Contact_Model_to_Study_the_Effect_of_Lane_Friction_and_the_Radii_of_Gyration_on_the_Hook_Shot_in_Indoor_Bowling?utm_source=chatgpt.com)

Então eu deixaria `stiffness` ainda como parâmetro de calibração.

---

# 32. Duração do contato

Também não localizei valor laboratorial confiável para:

\[
t_{contact,\ ball-lane}
\]

ou:

\[
t_{contact,\ ball-pin}
\]

dos modelos selecionados.

O experimento IMU detecta claramente o instante em que a bola toca a pista e o instante do primeiro contato com o pino, mas não mede o evento em resolução suficiente para extrair a duração da compressão do contato. [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Portanto não inventaria `1 ms`, `5 ms`, `10 ms` etc.

---

# 33. COR bola–pino — experimento real da USBC

A antiga máquina oficial da USBC é muito interessante para nosso objetivo.

Ela lançava a bowling ball contra um pino a aproximadamente:

\[
6\ mph\approx2,68\ m/s
\]

e media através de quatro feixes:

- velocidade incidente da bola;
- velocidade da bola depois;
- velocidade do pino depois.

Depois calculava:

\[
e=
\frac{
v_{\text{pin,after}}
-
v_{\text{ball,after}}
}{
v_{\text{ball,before}}
}
\]

Cada amostra sofria **10 impactos**, e o pino era girado entre colisões. [Bowl](https://bowl.com/getmedia/9bce1a72-ed62-4378-8122-c65f453c3fe8/jan2024-cor-suspension-research-report.pdf)

Isso é uma caracterização real de **bola–pino**, mas a publicação não fornece os dados brutos correspondentes às nossas nove bolas.

---

# 34. Por que a USBC abandonou esse COR

A máquina antiga apresentava problemas de repetibilidade de longo prazo provocados por fatores como:

- desgaste do pino;
- desgaste da base;
- dificuldade de calibração.

Por isso a USBC desenvolveu outro dispositivo. [Bowl](https://bowl.com/getmedia/9bce1a72-ed62-4378-8122-c65f453c3fe8/jan2024-cor-suspension-research-report.pdf)

Isso é um aviso importante para seu jogo: até medir COR de bowling ball é mais complicado que parece porque **o outro corpo da colisão também se deforma e envelhece**.

---

# 35. Novo teste de COR

O novo equipamento deixa cair uma esfera de aço de:

\[
1\frac78"
\]

sobre a bowling ball e mede velocidade antes/depois do impacto.

Cada resultado é uma média de dez pontos diferentes da superfície. [Bowl](https://bowl.com/getmedia/9bce1a72-ed62-4378-8122-c65f453c3fe8/jan2024-cor-suspension-research-report.pdf)

Em quatro bolas anônimas utilizadas no estudo Bowlscore:

| tipo | COR no novo aparelho |
|---|---:|
| urethane | **0,668** |
| reactive | **0,701** |
| zero-balance | **0,750** |
| polyester | **0,800** | :chatgpt-content-reference{index="43"}


Esses valores **não são**:

```text
PitchBlack.COR = 0.668
PhazeII.COR = 0.701
Onyx.COR = 0.800
```

Os modelos são anônimos e o impacto é **steel-ball → bowling-ball**, não bowling-ball → pin.

---

# 36. Perda de energia derivada do COR

Se isolarmos apenas o modo normal relativo idealizado:

\[
\frac{E_{rel,f}}{E_{rel,i}}=e^2
\]

então o percentual não recuperado seria:

\[
1-e^2
\]

Usando as amostras anônimas:

| Família do exemplar | e | \(e^2\) | perda normal relativa idealizada |
|---|---:|---:|---:|
| urethane | 0,668 | 0,446 | **55,4%** |
| reactive | 0,701 | 0,491 | **50,9%** |
| polyester | 0,800 | 0,640 | **36,0%** |

Isso é **derivado**, e só se refere ao grau de liberdade normal naquele ensaio.

Não representa “55% da energia da bola desaparece”, porque numa colisão real há:

- translação da bola;
- rotação;
- movimento do pino;
- rotação do pino;
- deformação;
- vibração;
- som;
- contatos subsequentes.

---

# 37. Impactos oblíquos bola–pino

A USBC fez um experimento gigante com o sistema automatizado **Bowlscore**.

Foram usados:

\[
23\ offsets:
0\rightarrow5,5"
\]

em passos de:

\[
0,25"
\]

e:

\[
11\ entry\ angles:
0^\circ\rightarrow10^\circ
\]

em passos de:

\[
1^\circ
\]

com 10 lançamentos em cada combinação:

\[
23\times11\times10
=
\boxed{2530\ impactos}
\]

por conjunto. [Bowl](https://bowl.com/getmedia/9bce1a72-ed62-4378-8122-c65f453c3fe8/jan2024-cor-suspension-research-report.pdf)

Cada uma das quatro bolas teve duas séries completas:

\[
5060\ impactos/bola
\]

Isso é uma excelente base experimental de colisão oblíqua.

---

# 38. Mas faltam \(e_t\) e atrito de impacto

Apesar de variar geometricamente o impacto, o relatório não fornece:

\[
e_n(\theta)
\]

\[
e_t(\theta)
\]

\[
\mu_{\rm impact}
\]

ou impulso tangencial por lançamento.

Ou seja, sabemos o **resultado do sistema bola+pinos**, mas não a decomposição física completa do contato oblíquo.

Para o motor será melhor usar:

\[
J_n
\]

e:

\[
J_t
\]

com limite:

\[
|J_t|\le\mu J_n
\]

e calibrar contra os resultados reais.

---

# 39. COR versus trajetória na derrubada dos pinos

Misturando todos os ângulos/offsets, a USBC encontrou:

- polyester: `2244 / 5060 = 44,3%` de strikes;
- urethane: `2120 / 5060 = 41,9%`.

Apesar do COR muito diferente, a diferença ficou em apenas aproximadamente 2,5 pontos percentuais. [Bowl](https://bowl.com/getmedia/9bce1a72-ed62-4378-8122-c65f453c3fe8/jan2024-cor-suspension-research-report.pdf)

Quando a USBC restringiu os ângulos a valores típicos de cada família:

- polyester: aproximadamente `1–2°`;
- urethane: `3–4°`;
- reactive: `5–6°`;

reactive passou a produzir mais strikes, depois urethane, e polyester ficou atrás. [Bowl](https://bowl.com/getmedia/9bce1a72-ed62-4378-8122-c65f453c3fe8/jan2024-cor-suspension-research-report.pdf)

Isso mostra algo fundamental:

\[
\boxed{
\text{trajetória + entry angle}
>
\text{COR isolado}
}
\]

para desempenho real de bowling.

---

# 40. Impulso e transferência de momento

Como a antiga máquina media as velocidades, o princípio físico é:

\[
\mathbf J
=
m
(\mathbf v_f-\mathbf v_i)
\]

Para o pino:

\[
\Delta\mathbf p_p
=
\mathbf J
\]

Enquanto impacto fora do centro também produz:

\[
\Delta\mathbf L_p
=
\mathbf r\times\mathbf J
\]

Então o pino pode simultaneamente:

- transladar;
- girar;
- inclinar;
- atingir outros pinos.

Isso explica por que seu futuro pin model precisa ser um rigid body completo, não um objeto que simplesmente “voa” após receber velocidade.

---

# 41. Resistência ao rolamento

Não encontrei um:

\[
C_{rr}
\]

medido para os nove modelos.

Banerjee & McPhee modelam rolling resistance por uma **distribuição assimétrica de forças normais dentro da área de contato**, produzindo um torque resistente. O modelo também contempla damping vertical e fricção de spin. [ResearchGate](https://www.researchgate.net/publication/275540094_A_Volumetric_Contact_Model_to_Study_the_Effect_of_Lane_Friction_and_the_Radii_of_Gyration_on_the_Hook_Shot_in_Indoor_Bowling?utm_source=chatgpt.com)

Isso é mais físico do que simplesmente:

```text
ω *= 0.99
```

a cada frame.

Mas os parâmetros específicos ainda precisam ser calibrados.

---

# 42. Desaceleração

A USBC mede diretamente a redução de velocidade ao longo da pista no Ball Motion Study.

Entre suas variáveis dinâmicas estavam:

- velocity decrease a 48 ft;
- velocity decrease a 58 ft;
- primeiro ponto de transição;
- segundo ponto;
- hook-zone length;
- breakpoint;
- total angle change. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/08ballmotionstudy.pdf)

O relatório público, porém, não associa uma tabela completa desses valores às nove bolas modernas do nosso conjunto.

Mesmo assim, isso define muito bem quais métricas seu simulador deveria exportar.

---

# 43. Aerodinâmica

Para bowling convencional ela realmente é secundária.

No experimento instrumentado de King et al., durante o curto período em que a bola estava em voo depois de sair da mão, **não foi detectado momento aerodinâmico mensurável** sobre o centro de massa; o momento angular ficou essencialmente conservado nesse curto intervalo. [ResearchGate](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit)

Banerjee & McPhee incluíram drag no modelo completo e concluíram que seu efeito sobre a trajetória em pista era pequeno comparado principalmente com atrito e propriedades inerciais. [ResearchGate](https://www.researchgate.net/publication/275540094_A_Volumetric_Contact_Model_to_Study_the_Effect_of_Lane_Friction_and_the_Radii_of_Gyration_on_the_Hook_Shot_in_Indoor_Bowling)

Não localizei:

\[
C_D
\]

experimental de nenhum dos nove modelos.

Para seu jogo, se a bola puder voar dezenas de metros, aí vale estudar separadamente uma **esfera rugosa de ~218 mm em função de Reynolds**.

---

# 44. Resumo final dos dados quantitativos aproveitáveis

| Fenômeno | Dado | Natureza |
|---|---:|---|
| lançamento robótico | **17 mph / 275 RPM** | USBC experimental |
| axis rotation | **55°** | USBC experimental |
| axis tilt | **13°** | USBC experimental |
| pista | **AMF HPL 9000** | USBC experimental |
| Phaze II, teste independente | **18 mph / 350 RPM / ~7° entry angle** | mesmo modelo, campo |
| Energize, teste independente | **17,5 mph / 375 RPM** | mesmo modelo, campo |
| Black Widow 3.0 flare | **~7,5"** numa configuração | mesmo modelo, campo |
| bowler profissional IMU | **305 RPM / 31,9 rad/s** no release | instrumentado |
| RPM cresce downlane | **sim** | instrumentado |
| axis migration | **sim** | instrumentado |
| RG 2,46→2,62 | **~19 RPM** | USBC experimental |
| RG extremo low→high | **~37 RPM** | USBC experimental |
| Diff .030→.080 | **~3 boards / 1,35°** | USBC experimental |
| μ oiled | **~0,04** | parâmetro de literatura/modelo |
| μ dry | **~0,20** | parâmetro de literatura/modelo |
| urethane oil depletion | **62% do reactive moderno** | USBC experimental |
| reactive reduzido | **96% do reactive moderno** | USBC experimental |
| urethane footprint | **~2,55–4,12 mm** nas amostras iniciais | USBC estático |
| COR urethane anônima | **0,668** | aço→bola |
| COR reactive anônima | **0,701** | aço→bola |
| COR polyester anônima | **0,800** | aço→bola |
| ball-pin COR device | impacto a **~6 mph** | USBC experimental |
| Bowlscore | **0–10°**, `0–5,5"` | USBC experimental |
| Bowlscore | **2530 impactos/run** | USBC experimental |
| rigidez por modelo | **não localizada** | — |
| duração do contato | **não localizada** | — |
| μs/μk por modelo | **não localizado** | — |
| rolling resistance por modelo | **não localizada** | — |
| Cd por modelo | **não localizado** | — |
| μ contra concreto/aço | **não localizado** | — |

---

# 45. O que já dá para construir no motor

Com esses dados, eu já trataria uma bowling ball como um rigid body completo:

```ts
interface BowlingBallPhysics {
  mass: number;
  radius: number;

  position: Vec3;
  orientation: Quat;

  linearVelocity: Vec3;
  angularVelocity: Vec3;

  inertiaTensor: Mat3;
  centerOfMassOffset: Vec3;

  lowRG: number;
  highRG: number;
  differentialRG: number;
  intermediateDifferential: number;

  coverstock: "polyester" | "urethane" | "reactive";

  hardnessD: number;
  roughnessRa?: number;

  oilOnSurface: number;

  kineticFriction: number;
  staticFriction: number;

  rollingResistance: number;

  normalRestitution: number;
  impactFriction: number;

  dragCoefficient?: number;
}
```

E principalmente não criaria:

```ts
state = "HOOK";
```

para artificialmente fazer a bola virar.

O hook deveria emergir de:

\[
\mathbf v_P
=
\mathbf v+
\boldsymbol\omega\times\mathbf r
\]

\[
\mathbf F_f
\parallel-\mathbf v_P
\]

\[
\boldsymbol\tau
=
\mathbf r\times\mathbf F_f
\]

junto com:

\[
\mathbf I
\]

e a distribuição espacial de óleo.

Isso produz naturalmente:

\[
\boxed{
slide
\rightarrow
aceleração\ rotacional
\rightarrow
hook
\rightarrow
rolling
}
\]

e permite que Onyx, Mix, Pitch Black, Crown, Phaze II e Black Widow se comportem diferentemente **sem scripts especiais para cada bola**.

### Fontes principais localizadas

[USBC Ball Motion Study — relatório completo](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/08ballmotionstudy.pdf?utm_source=chatgpt.com)

[USBC Bowling Technology Study — relatório completo](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf?utm_source=chatgpt.com)

[USBC COR Suspension Research Report — 2024](https://bowl.com/getmedia/9bce1a72-ed62-4378-8122-c65f453c3fe8/jan2024-cor-suspension-research-report.pdf?utm_source=chatgpt.com)

[USBC Footprint Research Report](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/2023usbc_footprint-research-report.pdf?utm_source=chatgpt.com)

[King et al. — Bowling ball dynamics with embedded IMU](https://www.researchgate.net/publication/226273373_Bowling_ball_dynamics_revealed_by_miniature_wireless_MEMS_inertial_measurement_unit?utm_source=chatgpt.com)

[Banerjee & McPhee — volumetric contact model](https://www.sciencedirect.com/science/article/pii/S1877705814005918?utm_source=chatgpt.com)

**Dica:** o próximo levantamento que mais acrescentaria ao seu projeto é especificamente **contato bowling-ball × superfícies genéricas**: concreto, madeira, aço e vidro, procurando `COR(v)`, `μ(v)`, força–deformação e duração de impacto. Para pista de boliche já temos informação suficiente para construir um primeiro modelo convincente; esse novo levantamento é o que falta para a bola continuar realista quando o jogador resolver arremessá-la contra parede, chão, objetos ou personagens fora da pista.