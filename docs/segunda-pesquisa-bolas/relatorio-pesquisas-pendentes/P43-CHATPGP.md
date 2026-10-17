
> [!NOTE]
> Localize a publicação original de Robinson e Robinson sobre projéteis esféricos com rotação e procure a equação exata atribuída a uma lei saturante de C_L. Inclua texto integral, número da equação, página, hipóteses e domínio; procure também as fontes experimentais usadas para comparar a fórmul

Achei a fonte primária e dá para reconstruir com bastante segurança de onde veio a famosa expressão saturante de \(C_L\). Há um detalhe importante: **ela é a equação (10) de Robinson & Robinson (2013), mas não é uma “lei de Magnus universal” derivada teoricamente**. É uma parametrização empírica baseada principalmente nos experimentos de **Davies (1949) com bolas de golfe** e comparada posteriormente pelos autores com dados de Daish e Briggs. [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games?utm_source=chatgpt.com)

### Publicação original

A referência é:

**Garry Robinson & Ian Robinson (2013), “The motion of an arbitrarily rotating spherical projectile and its application to ball games”, Physica Scripta, vol. 88, 018101, 17 pp.**  
DOI: **10.1088/0031-8949/88/01/018101**. Recebido em 19 de novembro de 2012, aceito em 5 de junho de 2013 e publicado em 4 de julho de 2013. [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

[Registro bibliográfico/DOI do artigo](https://doi.org/10.1088/0031-8949/88/01/018101?utm_source=chatgpt.com)

O artigo realmente trata de uma esfera/projétil girando em torno de **um eixo arbitrário**, inclusive na presença de vento. O modelo inclui gravidade, arrasto e sustentação/Magnus. [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

### A equação saturante

A fórmula atribuída a Robinson & Robinson é:

\[ \boxed{ C_L(\omega)=0.319\left[1-\exp\left(-2.48\times10^{-3}\omega\right)\right] } \]

com

\[ \omega\quad\text{em rad s}^{-1}. \]

É a **equação (10)** do artigo de 2013. Isso é confirmado inclusive pelos próprios Robinson & Robinson num artigo posterior de 2017, em que dizem explicitamente que adotam “an exponential rise with angular velocity, \(\omega\)” e remetem à **figura 5 e equação (10)** do trabalho de 2013. [Scribd](https://www.scribd.com/document/914244296/Robinson-2017-Phys-Scr-92-043001?utm_source=chatgpt.com)

A Fig. 5 do artigo original mostra justamente \(C_L\) contra \(\omega\), e sua legenda diz que a **curva contínua corresponde à equação (10)**, enquanto a tracejada é a aproximação linear para baixas rotações. [ResearchGate](https://www.researchgate.net/figure/Lift-coefficient-CL-versus-rotational-speed-o-for-golf-balls-and-baseballs-Filled_fig5_258303995?utm_source=chatgpt.com)

Quanto à página: a equação aparece na parte inicial do artigo, na discussão do coeficiente de sustentação associada à Fig. 5. A publicação usa paginação por article-number — 018101-1 a 018101-17 — em vez de páginas convencionais. A prévia indexada que consegui consultar não conserva o marcador de página exatamente no trecho da equação; por isso prefiro **não inventar um “018101-4” ou “018101-5”** sem conseguir verificar visualmente o PDF original. O número da equação, entretanto, está confirmado independentemente: **(10)**. [UNSW Sites](https://www.unsw.edu.au/staff/garry-robinson?utm_source=chatgpt.com)

### De onde saem exatamente 0,319 e \(2,48\times10^{-3}\)?

Aqui está a parte mais interessante.

O ponto de partida é **John M. Davies, 1949, “The Aerodynamics of Golf Balls”, Journal of Applied Physics 20, 821–828**.

Davies mediu bolas de golfe girando enquanto caíam através de um fluxo horizontal no túnel de vento da B. F. Goodrich. Para as bolas padrão com dimples/mesh ele encontrou a relação experimental de sustentação

\[ L=0.064 \left[ 1-\exp(-0.00026N) \right] \]

com \(L\) em libra-força e \(N\) em rpm. As experiências foram feitas com fluxo de aproximadamente **105 ft/s**, ou cerca de **32 m/s / 115 km/h**, e rotações de até aproximadamente **8000 rpm**. [ResearchGate](https://www.researchgate.net/publication/359136055_Reply_to_Comment_on_%27The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games%27)

Agora converta rpm para rad/s:

\[ N=\frac{60}{2\pi}\omega \approx9.5493\,\omega . \]

Então:

\[ 0.00026N = 0.00026(9.5493)\omega \]\[ =0.0024828\,\omega . \]

Ou seja,

\[ 0.0024828\simeq2.48\times10^{-3}. \]

É exatamente o expoente de Robinson & Robinson.

O outro número vem de escrever a sustentação na forma aerodinâmica convencional:

\[ F_L=\frac12\rho A C_L V^2. \]

Convertendo a amplitude assintótica de Davies — \(L_\infty\simeq0.064\) lbf — para um coeficiente adimensional usando a área frontal da bola, densidade do ar e velocidade de 105 ft/s, Robinson & Robinson chegam aproximadamente a

\[ C_{L,\infty}\simeq0.319. \]

Portanto,

\[ \boxed{0.319} \]

é simplesmente o **\(C_L\) de saturação equivalente aos dados de Davies**, e não uma constante fundamental da aerodinâmica de esferas.

Isso também explica fisicamente a forma:

\[ \lim_{\omega\to\infty}C_L=0.319. \]

E, para pequenas rotações,

\[ e^{-a\omega}\approx1-a\omega, \]

portanto

\[ C_L\simeq0.319(2.48\times10^{-3})\omega \]\[ \boxed{C_L\simeq7.91\times10^{-4}\omega}. \]

Essa é justamente a **aproximação linear de baixa rotação** representada pela linha tracejada da Fig. 5. [ResearchGate](https://www.researchgate.net/figure/Lift-coefficient-CL-versus-rotational-speed-o-for-golf-balls-and-baseballs-Filled_fig5_258303995?utm_source=chatgpt.com)

---

### O que Robinson & Robinson realmente assumem

O modelo da força de sustentação/Magnus é

\[ F_L=\frac12\rho A C_LV^2, \]

com direção perpendicular tanto a \(\vec{\omega}\) quanto à velocidade relativa do ar.

Para eixo de rotação arbitrário eles assumem ainda dependência angular do tipo

\[ F_L\propto \sin\theta , \]

onde \(\theta\) é o ângulo entre

\[ \vec{\omega} \quad\text{e}\quad \vec V. \]

A direção é

\[ \vec{\omega}\times\vec V. \]

Assim:

- \(\theta=90^\circ\): Magnus máximo;
- \(\theta=0^\circ\) ou \(180^\circ\): Magnus zero;
- intermediários: escala aproximadamente com \(\sin\theta\).

A legenda original da figura é particularmente explícita: a força é assumida na direção de \(\vec\omega\times\vec V\), proporcional a \(V^2\) e \(\sin\theta\), enquanto \(C_L\) é função de \(\omega\) e **possivelmente também de \(V\)**. [ResearchGate](https://www.researchgate.net/figure/Schematic-diagram-showing-the-Magnus-or-lift-force-vec-bf-F-mathrm-L_fig4_258303995?utm_source=chatgpt.com)

Esse “possibly \(V\)” é importante. Os autores não demonstram que

\[ C_L=C_L(\omega) \]

seja universalmente verdadeiro.

Eles adotam essa simplificação para seu modelo.

---

### Domínio experimental real da fórmula

Aqui precisamos distinguir **domínio matemático** de **domínio validado experimentalmente**.

Matematicamente a função aceita qualquer

\[ \omega\ge0. \]

Experimentalmente, porém, a base principal de Davies é aproximadamente:

\[ 0\lesssim N\lesssim8000\ {\rm rpm} \]

ou

\[ 0\lesssim\omega\lesssim 8000\frac{2\pi}{60} \]\[ \boxed{0\lesssim\omega\lesssim838\ {\rm rad/s}}. \]

E, crucialmente:

\[ V\simeq105\ {\rm ft/s} \simeq32.0\ {\rm m/s}. \]

Além disso, eram **bolas de golfe rugosas/dimpled ou mesh**, não esferas geometricamente lisas.

Portanto, usar

\[ C_L=0.319[1-e^{-0.00248\omega}] \]

para:

- qualquer diâmetro,
- qualquer Reynolds,
- qualquer rugosidade,
- qualquer velocidade,
- qualquer bola esportiva,
- ou uma esfera perfeitamente lisa

é uma **extrapolação**.

Isso às vezes desaparece quando a equação é copiada em artigos posteriores.

---

## As fontes experimentais mostradas por Robinson & Robinson

A Fig. 5 do artigo é particularmente útil porque permite saber exatamente contra quais experimentos eles compararam a curva.

Ela contém três grupos.

**Davies (1949) — bolas de golfe.** Os círculos preenchidos são as médias dos resultados de Davies para bolas padrão com superfície **dimple e mesh**, todos obtidos a

\[ V=105\ {\rm ft/s} \]

ou aproximadamente 115 km/h. [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

Davies estudou rotações de até 8000 rpm e encontrou diretamente a lei exponencial de sustentação mencionada acima. [ResearchGate](https://www.researchgate.net/publication/359136055_Reply_to_Comment_on_%27The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games%27)

**Daish (1972) — bolas de golfe.** Os círculos abertos são resultados de golf balls reproduzidos por **C. B. Daish, The Physics of Ball Games (1972)**. Robinson & Robinson dizem especificamente que esses dados eram **unpublished golf-ball results obtained from Daish (1972)**. A própria Fig. 5 é baseada na Fig. 13.1 de Daish, com acréscimos. [ResearchGate](https://www.researchgate.net/figure/Lift-coefficient-CL-versus-rotational-speed-o-for-golf-balls-and-baseballs-Filled_fig5_258303995?utm_source=chatgpt.com)

**Lyman J. Briggs (1959) — baseballs.** Os quadrados abertos representam médias dos experimentos de Briggs com bolas de beisebol. Foram utilizadas rotações

\[ N=1200\ {\rm rpm} \]

e

\[ N=1800\ {\rm rpm}, \]

com velocidades do fluxo entre

\[ 75-150\ {\rm ft/s}, \]

aproximadamente

\[ 82-165\ {\rm km/h}. \]

Cada quadrado é a média de várias medições nessa faixa de velocidades; Robinson & Robinson observam que a variação entre os resultados individuais era pequena comparada ao tamanho dos símbolos no gráfico. [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

O artigo original de Briggs é **“Effect of Spin and Speed on the Lateral Deflection (Curve) of a Baseball; and the Magnus Effect for Smooth Spheres”**, American Journal of Physics, 1959. Briggs relata experimentalmente que, até 150 ft/s e 1800 rpm, a deflexão da baseball era aproximadamente proporcional à rotação e ao quadrado da velocidade do ar. [ResearchGate](https://www.researchgate.net/publication/359136055_Reply_to_Comment_on_%27The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games%27)

---

## Um detalhe que muda bastante a interpretação

Então a genealogia correta é:

\[ \boxed{\text{Davies 1949}} \]

experimento com golf ball

\[ \Downarrow \]\[ L(N)=0.064[1-e^{-0.00026N}] \]\[ \Downarrow \]

conversão \(N\,[rpm]\rightarrow\omega\,[rad/s]\)

\[ \Downarrow \]

normalização

\[ C_L=\frac{2L}{\rho AV^2} \]\[ \Downarrow \]\[ \boxed{ C_L(\omega)=0.319[1-e^{-2.48\times10^{-3}\omega}] } \]\[ \Downarrow \]

Robinson & Robinson **Eq. (10)**

\[ \Downarrow \]

comparação com Daish e Briggs.

Então dizer simplesmente:

> “Robinson's empirical law for a rotating sphere is \(C_L=...\)”

é meio enganoso.

Seria mais rigoroso dizer:

> **“Robinson & Robinson's Eq. (10) is an exponential parametrization of \(C_L(\omega)\), obtained from Davies' 1949 golf-ball measurements and compared with older golf-ball and baseball data.”**

---

## E existe uma controvérsia importante

Em 2014, **Jens Højgaard Jensen** publicou especificamente um comentário criticando a formulação dimensional usada por Robinson & Robinson. Jensen observa que R&R assumem drag e lift independentes do Reynolds e proporcionais a \(V^2\), inclusive quando a sustentação depende da velocidade angular. [ResearchGate](https://www.researchgate.net/publication/273477821_Comment_on_%27The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games%27?utm_source=chatgpt.com)

Robinson & Robinson responderam no mesmo volume, reconhecendo que a análise dimensional de Jensen é fundamentalmente correta, mas argumentando que suas expressões empíricas podem permanecer dimensionalmente consistentes quando as constantes carregam as unidades apropriadas. Mais importante, eles próprios escrevem que a forma exata das forças aerodinâmicas **“ultimately must be determined by experiment”** e está longe de estar estabelecida. [ResearchGate](https://www.researchgate.net/publication/359136055_Reply_to_Comment_on_%27The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games%27)

Isso reforça que a equação (10) deve ser vista como **modelo empírico**, não como lei fundamental.

---

### Sobre seu pedido de “texto integral”

Eu consigo localizar e citar trechos curtos do artigo, mas não posso reproduzir aqui páginas inteiras ou o texto integral de um artigo protegido por copyright que você não forneceu. Posso, porém, reconstruir **integralmente o conteúdo técnico relevante**, inclusive todas as equações, hipóteses, unidades, conversões e descrição dos experimentos, como fiz acima.

Um trecho curto especialmente importante da legenda original é:

> “The continuous curve represents equation (10) while the dashed line represents the linear approximation for low values of ω.”

E a legenda identifica explicitamente Davies, Daish e Briggs como os conjuntos experimentais plotados. [ResearchGate](https://www.researchgate.net/figure/Lift-coefficient-CL-versus-rotational-speed-o-for-golf-balls-and-baseballs-Filled_fig5_258303995?utm_source=chatgpt.com)

**Minha dica:** se você pretende implementar isso em um simulador físico, eu **não trataria Eq. (10) como \(C_L(\omega)\) universal**. O passo moderno seria modelar

\[ C_L=f(S,Re,\text{rugosidade}), \qquad S=\frac{R\omega}{V}, \]

porque isso preserva a dependência conjunta entre rotação, raio e velocidade — e evita aplicar uma curva calibrada numa golf ball a uma esfera completamente diferente. Os próprios dados posteriores de baseball, como os de Alan Nathan, apontam nessa direção: ele mediu \(50\!-\!110\) mph, \(1500\!-\!4500\) rpm, \(Re\simeq1.1\!-\!2.4\times10^5\) e spin parameter \(S=0.090\!-\!0.595\), encontrando \(C_L\) mais naturalmente organizado em função de \(S\). [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

Se quiser, no próximo passo eu posso ir mais fundo e **reconstruir numericamente a Fig. 5 de Robinson & Robinson**, incluindo os pontos de Davies/Daish/Briggs e comparar Eq. (10) com modelos modernos \(C_L(S)\).

> [!NOTE]
>
Verifique se Robinson & Robinson publicam a função C_L = 1/(2 + 1/S) ou outra lei saturante. Localize a equação exata, página, hipóteses e domínio de validade. Compare, separadamente, com as curvas experimentais/ajustes de Watts–Ferrer e Sawicki et al. Se a fórmula não estiver no artigo Robinson, informe isso e não atribua a ele.
> 

Sim. Conferindo as fontes separadamente, a conclusão é esta:

> **Não encontrei \(C_L=1/(2+1/S)\) no artigo de Robinson & Robinson (2013). Portanto, não deve ser atribuída a Robinson & Robinson.**

A fórmula que Robinson & Robinson realmente usam é outra, exponencial e em função da velocidade angular \(\omega\), enquanto **Watts–Ferrer fornecem essencialmente dados experimentais** e **Sawicki–Hubbard–Stronge propõem um ajuste bilinear em \(S\)**. [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

## 1. O que Robinson & Robinson realmente publicaram

O artigo é Garry Robinson & Ian Robinson, _The motion of an arbitrarily rotating spherical projectile and its application to ball games_, **Physica Scripta 88 (2013) 018101**, DOI 10.1088/0031-8949/88/01/018101. [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

A lei de sustentação usada por eles é

\[ \boxed{ C_L(\omega)=0.319 \left[ 1-\exp\left(-2.48\times10^{-3}\omega\right) \right] } \]

com

\[ \omega\quad\text{em rad/s}. \]

Ela é a **equação (10)** do artigo. A própria legenda da Fig. 5 diz explicitamente que a curva contínua representa a equação (10) e que a tracejada é a aproximação linear para baixos valores de \(\omega\). [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

Portanto:

\[ \boxed{ C_L=\frac{1}{2+1/S} } \]

**não é a Eq. (10), não é apresentada ali como alternativa e não encontrei essa expressão em Robinson & Robinson.**

A fórmula exponencial também é confirmada por trabalhos posteriores que citam Robinson diretamente. [ResearchGate](https://www.researchgate.net/publication/384271845_Study_of_the_asymptotic_motion_of_a_sporting_projectile_taking_into_account_the_Magnus_force?utm_source=chatgpt.com)

### Página

A paginação do artigo é do tipo

\[ 018101\text{-}1,\ldots,018101\text{-}17. \]

A Eq. (10) está na seção inicial sobre a força de sustentação/Magnus, junto da Fig. 5. O material web oficial/indexado que consegui consultar confirma inequivocamente **Eq. (10)**, mas não expõe de forma confiável o número da folha do PDF nessa passagem. Por isso não vou inventar um “018101-4” ou “018101-5”. A referência segura é:

**Robinson & Robinson (2013), Eq. (10), discussão associada à Fig. 5.**

A publicação completa tem 17 páginas numeradas 018101-1 a 018101-17. [UNSW Sites](https://www.unsw.edu.au/staff/garry-robinson?utm_source=chatgpt.com)

---

# 2. Hipóteses do modelo de Robinson

Eles escrevem a magnitude da força de sustentação na forma convencional

\[ F_L=\frac12\rho A C_LV^2. \]

Além disso, assumem que a direção é

\[ \vec F_L\parallel \vec\omega\times\vec V. \]

Se o eixo de rotação forma um ângulo \(\theta\) com a velocidade:

\[ F_L\propto\sin\theta. \]

Consequentemente:

\[ \theta=90^\circ \Rightarrow F_L\text{ máximo}, \]

enquanto

\[ \theta=0^\circ,\ 180^\circ \Rightarrow F_L=0. \]

O próprio texto diz que a sustentação é assumida proporcional a \(V^2\) e \(\sin\theta\), e que \(C_L\) é função de \(\omega\) e **possivelmente também de \(V\)**. [ResearchGate](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)

Esse último detalhe é importante: Robinson não demonstra uma lei universal

\[ C_L=C_L(\omega) \]

para qualquer esfera e qualquer regime aerodinâmico.

---

# 3. Por que a curva de Robinson “satura”

Da Eq. (10),

\[ C_L(\omega) = 0.319(1-e^{-0.00248\omega}). \]

Quando

\[ \omega\rightarrow\infty, \]

temos

\[ e^{-0.00248\omega}\rightarrow0 \]

e portanto

\[ \boxed{ C_L\rightarrow0.319. } \]

É, portanto, uma lei saturante.

Para pequena rotação,

\[ e^{-x}\simeq1-x, \]

logo

\[ C_L\simeq 0.319(0.00248)\omega \]

ou

\[ \boxed{ C_L\simeq7.91\times10^{-4}\omega. } \]

É exatamente por isso que a Fig. 5 possui uma linha tracejada aproximadamente linear na região de baixa rotação. [ResearchGate](https://www.researchgate.net/figure/Lift-coefficient-CL-versus-rotational-speed-o-for-golf-balls-and-baseballs-Filled_fig5_258303995?utm_source=chatgpt.com)

---

# 4. De onde vem a parametrização de Robinson

A Fig. 5 de Robinson não é uma nova campanha experimental dos autores.

Ela compara a curva com três fontes anteriores.

### Davies — golf balls

Os círculos preenchidos são médias dos resultados de **Davies (1949)** para bolas de golfe padrão com superfícies “dimple” e “mesh”, todas medidas a

\[ 105\ {\rm ft/s} \]

ou aproximadamente

\[ 32\ {\rm m/s}. \] :chatgpt-content-reference{index="7"} ### Daish Os círculos abertos são resultados não publicados de bolas de golfe reproduzidos por Daish. :chatgpt-content-reference{index="8"} ### Briggs — baseball Os quadrados são médias dos experimentos de Briggs com baseballs a \[ 1200\ {\rm rpm} \]

e

\[ 1800\ {\rm rpm}, \]

para velocidades entre

\[ 75-150\ {\rm ft/s}. \] :chatgpt-content-reference{index="9"} Isso é muito diferente de dizer que Robinson estabeleceu uma lei universal para “uma esfera giratória”. --- # 5. Domínio de validade de Robinson Aqui vale separar **domínio da função** de **domínio experimental**. Matematicamente, \[ C_L(\omega) = 0.319(1-e^{-0.00248\omega}) \]

pode ser avaliada para qualquer \(\omega\ge0\).

Mas Robinson **não estabelece um intervalo universal de validade em \(S\), \(Re\), tamanho da esfera e rugosidade**.

Na prática, a fundamentação experimental reúne:

- golf balls dimpled/mesh;
- baseballs;
- velocidades específicas de túnel;
- faixas específicas de rotação.

Ou seja, a extrapolação para uma esfera lisa, uma bola de tênis, futebol ou pingue-pongue não decorre automaticamente do artigo.

Existe ainda uma crítica dimensional posterior de Jensen à hipótese de sustentação proporcional simplesmente a \(V^2\) quando há dependência em \(\omega\); o comentário resume a hipótese de Robinson como independência de Reynolds e força proporcional a \(V^2\). [ResearchGate](https://www.researchgate.net/publication/273477821_Comment_on_%27The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games%27?utm_source=chatgpt.com)

---

# 6. E a fórmula \(C_L=1/(2+1/S)\)?

Ela pode ser reescrita como

\[ \boxed{ C_L=\frac{S}{1+2S} } \]

e realmente é saturante:

para

\[ S\ll1, \]\[ C_L\simeq S, \]

e para

\[ S\rightarrow\infty, \]\[ C_L\rightarrow\frac12. \]

Portanto é matematicamente muito elegante:

\[ \boxed{\text{linear para pequeno }S} \]

e

\[ \boxed{\text{saturação em }C_L=0.5}. \]

Mas há um problema histórico importante.

Encontrei trabalhos recentes chamando-a de **“Watts–Ferrer empirical model”**, inclusive um artigo de 2026 que escreve explicitamente

\[ C_L(S)=\frac{1}{2+1/S}. \] :chatgpt-content-reference{index="11"} Só que isso **não basta para atribuí-la ao artigo original de Watts & Ferrer**, e muito menos a Robinson. A literatura primária/intermediária muito mais próxima dos experimentos descreve Watts–Ferrer de outra maneira. --- # 7. Watts & Ferrer (1987): dados experimentais, não a fórmula de Robinson A publicação original é: Robert G. Watts & Ricardo Ferrer, *The lateral force on a spinning sphere: Aerodynamics of a curveball*, **American Journal of Physics 55, 40–44 (1987)**. :chatgpt-content-reference{index="12"} Eles fizeram experimentos em túnel de vento com uma baseball girando e mediram diretamente a força lateral. O resumo original diz que o coeficiente depende principalmente da razão entre a velocidade tangencial do equador da bola e a velocidade do túnel e apenas fracamente de Reynolds. :chatgpt-content-reference{index="13"} Essa razão é essencialmente o spin parameter: \[ \boxed{ S=\frac{R\omega}{V} } \]

quando \(\omega\) está em rad/s.

Alan Nathan, ao revisar esses experimentos em 2008, escreve que os dados Watts–Ferrer cobrem aproximadamente

\[ \boxed{0.4<S<1.0} \]

e velocidades de até cerca de

\[ 37\ {\rm mph}. \]

E mais importante:

> os resultados são aproximadamente consistentes com \(C_L=S\). [ResearchGate](https://www.researchgate.net/profile/Alan-Nathan/publication/259103270_The_effect_of_spin_on_the_flight_of_a_baseball/links/5be043634585150b2b9fbf49/The-effect-of-spin-on-the-flight-of-a-baseball.pdf?utm_source=chatgpt.com)

Portanto, a representação simples associada aos dados Watts–Ferrer na literatura de baseball é

\[ \boxed{C_L\simeq S} \]

na região relevante, e **não consigo justificar historicamente que Watts & Ferrer tenham publicado**

\[ C_L=\frac{S}{1+2S}. \]

Algumas fontes posteriores realmente atribuem essa racional a Watts–Ferrer, mas eu trataria essa atribuição com cautela até aparecer a equação no próprio artigo de 1987.

Isso é uma diferença importante em relação ao que apareceu na resposta anterior.

---

# 8. Sawicki, Hubbard & Stronge: esta sim tem uma fórmula explícita

Sawicki, Hubbard e Stronge publicaram em 2003:

_How to hit home runs: Optimum baseball bat swing parameters for maximum range trajectories_, **American Journal of Physics 71, 1152–1162**. DOI 10.1119/1.1604384. [CiNii Research](https://cir.nii.ac.jp/crid/1363107370413927040?utm_source=chatgpt.com)

A expressão está na **página 1156**, como **equação (29)**:

\[ \boxed{ C_L=1.5S,\qquad S\le0.1 } \]

e

\[ \boxed{ C_L=0.09+0.6S,\qquad S>0.1. } \] :chatgpt-content-reference{index="16"} Os dois ramos são contínuos em \(S=0.1\): primeiro: \[ C_L=1.5(0.1)=0.15; \]

segundo:

\[ C_L=0.09+0.6(0.1)=0.15. \]

Portanto não há salto.

## Mas Sawicki NÃO satura

Essa diferença é crucial.

Quando

\[ S\rightarrow\infty, \]

o modelo Sawicki dá

\[ C_L=0.09+0.6S \rightarrow\infty. \]

Assim:

\[ \boxed{\text{Sawicki Eq. (29) não é uma lei saturante.}} \]

Foi concebida como **ajuste empírico dentro da faixa de dados disponível**, não como comportamento assintótico físico para \(S\to\infty\).

---

# 9. O que Sawicki ajustou

O próprio artigo diz que Eq. (29) é um **bilinear best fit** aos dados \(C_L(S)\) disponíveis de:

- Watts & Ferrer;
- Alaways & Hubbard;
- dados não publicados de Sikorsky & Lightfoot. [Física do Beisebol](https://baseball.physics.illinois.edu/AJP-Nov03.pdf?utm_source=chatgpt.com)

Sawicki também ressalta que o ajuste ignora a influência da orientação das costuras, que aparece principalmente em baixo spin. [Física do Beisebol](https://baseball.physics.illinois.edu/AJP-Nov03.pdf?utm_source=chatgpt.com)

Portanto a genealogia correta é:

\[ \text{Watts–Ferrer experimental data} \]\[ +\quad \text{Alaways experimental data} \]\[ +\quad \text{Sikorsky/Lightfoot data} \]\[ \Downarrow \]\[ \boxed{\text{Sawicki et al. Eq. (29), ajuste bilinear}} \]

e não:

\[ \text{Watts–Ferrer} \Rightarrow \frac{S}{1+2S}. \]

---

# 10. Comparação direta das três coisas

|Fonte/modelo|Expressão|Variável|Saturação?|Base|
|---|---|---|---|---|
|**Robinson & Robinson 2013, Eq. (10)**|\(0.319[1-e^{-2.48\times10^{-3}\omega}]\)|\(\omega\)|Sim, \(C_L\to0.319\)|Davies + Daish + Briggs|
|**Watts–Ferrer 1987**|Não confirmei uma lei racional publicada; dados ≈ \(C_L\sim S\)|\(S=R\omega/V\)|dados não estabelecem uma saturação universal|túnel de vento/baseball|
|**Sawicki et al. 2003, Eq. (29), p.1156**|\(1.5S\) / \(0.09+0.6S\)|\(S\)|**Não**|ajuste a Watts–Ferrer + Alaways + outros|
|Fórmula \(S/(1+2S)\)|\(1/(2+1/S)\)|\(S\)|Sim, \(C_L\to0.5\)|aparece em literatura posterior; atribuição histórica a W–F requer cautela|

---

## 11. Há ainda uma diferença física profunda entre Robinson e Sawicki

Robinson usa

\[ C_L=C_L(\omega). \]

Sawicki usa

\[ C_L=C_L(S) \]

onde

\[ S=\frac{R\omega}{V}. \]

Isso significa que no modelo Robinson, mantendo \(\omega\) fixo,

\[ V\downarrow \]

não muda diretamente \(C_L\).

No modelo Sawicki,

\[ V\downarrow \Rightarrow S\uparrow \Rightarrow C_L\uparrow. \]

Essa diferença pode alterar bastante uma trajetória integrada, porque a bola perde velocidade durante o voo.

Nathan enfatiza justamente que os dados de bolas esportivas são normalmente organizados por \(S\), podendo ainda haver dependência de Reynolds:

\[ C_L=C_L(S,Re). \] :chatgpt-content-reference{index="19"} --- ## Conclusão A atribuição correta fica assim: \[ \boxed{\textbf{Robinson \& Robinson:}} \]\[ \boxed{ C_L=0.319[1-e^{-2.48\times10^{-3}\omega}] } \]

**Eq. (10), associada à Fig. 5.**

Não:

\[ \boxed{ C_L=\frac{1}{2+1/S} } \]

Essa última expressão **não deve ser chamada de “lei de Robinson”**.

E eu faria ainda uma correção mais forte: **também evitaria chamá-la de “equação de Watts–Ferrer” sem apresentar uma fonte primária que mostre Watts & Ferrer escrevendo essa fórmula.** O que está solidamente documentado é que Watts–Ferrer produziram os dados experimentais \(C_L(S)\), aproximadamente compatíveis com \(C_L\simeq S\), enquanto Sawicki et al. fizeram depois o ajuste bilinear da Eq. (29). [ResearchGate](https://www.researchgate.net/profile/Alan-Nathan/publication/259103270_The_effect_of_spin_on_the_flight_of_a_baseball/links/5be043634585150b2b9fbf49/The-effect-of-spin-on-the-flight-of-a-baseball.pdf?utm_source=chatgpt.com)

**Dica:** para simulação física moderna, eu manteria quatro modelos separados no código — `RobinsonOmega`, `WattsFerrerData`, `Sawicki2003` e `RationalSaturation` — justamente para não transformar uma conveniência matemática como \(S/(1+2S)\) numa “lei experimental” com autoria errada.