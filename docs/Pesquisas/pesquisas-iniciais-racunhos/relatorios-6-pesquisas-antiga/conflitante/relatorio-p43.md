Formulação Matemática e Fundamentação Empírica da Lei Saturante do Coeficiente de Sustentação em Projéteis Esféricos em Rotação segundo Robinson e Robinson (2013)

Localização da Publicação e Contextualização do Modelo Teórico

A caracterização física e matemática rigorosa da trajetória de projéteis esféricos sob rotação constitui um problema clássico na mecânica dos fluidos e na aerodinâmica esportiva [cite: 1]. A publicação original que estabelece a lei saturante empírica para o coeficiente de sustentação aerodinâmica é de autoria dos físicos Garry Robinson e Ian Robinson, intitulada _"The motion of an arbitrarily rotating spherical projectile and its application to ball games"_ [cite: 1]. O artigo foi publicado no periódico científico _Physica Scripta_, editado pela IOP Publishing em nome da Academia Real das Ciências da Suécia, figurando no Volume 88, Número 1, sob o identificador de artigo 018101 (composta por 17 páginas, pp. 018101-1 a 018101-17), tendo sido disponibilizado formalmente em 4 de julho de 2013 [cite: 1, 2, 3, 4].

O objetivo central do estudo de Robinson e Robinson consistiu em derivar e resolver numericamente as equações diferenciais tridimensionais completas que governam a translação de uma esfera rígida girando em torno de um eixo com orientação espacial arbitrária, imersa em um meio fluido sob a ação de ventos incidentes arbitrários [cite: 1]. O modelo incorpora simultaneamente o campo gravitacional uniforme, a força de arrasto aerodinâmico proporcional ao quadrado da velocidade translacional e a força de sustentação Magnus [cite: 1]. Ao aplicar essa formulação a modalidades esportivas como críquete, golfe, tênis e beisebol, os autores identificaram a necessidade de definir uma função contínua para o coeficiente de sustentação que representasse adequadamente a transição entre o regime de baixa rotação e a saturação observada experimentalmente em altas velocidades angulares [cite: 1, 5, 6].

Transcrição Integral e Caracterização da Equação Saturante

Ao examinar as medições de forças aerodinâmicas sobre esferas em rotação acumuladas na literatura experimental, Robinson e Robinson constataram que o coeficiente de sustentação ($C_L$), também denominado em diversos contextos como coeficiente de Magnus ($C_M$), não cresce indefinidamente de forma linear com o aumento da velocidade angular ($\omega$) [cite: 1, 5, 6, 7]. Para superar as limitações das aproximações lineares, que superestimam drasticamente a força Magnus em altas rotações, os autores introduziram uma formulação exponencial saturante [cite: 5, 6, 8].

A equação exata atribuída a essa lei saturante para o coeficiente de sustentação $C_L$, conforme formulada na publicação original de 2013, é expressa por:

$$C_L(\omega) = 0{,}319 \left[ 1 - \exp\left(-2{,}48 \times 10^{-3} \, \omega\right) \right]$$

Nesta representação, a variável independente $\omega$ corresponde à velocidade angular de rotação do projétil, medida rigorosamente em unidades de radianos por segundo ($\text{rad/s}$) [cite: 1, 2].

A expressão pode ser equivalentemente parametrizada através de uma constante de escala rotacional característica, $\omega_0 \approx 403{,}23 \text{ rad/s}$ (comumente arredondada na literatura derivada para $403 \text{ rad/s}$), e de um coeficiente assintótico de saturação, $C_{L,\text{sat}} = 0{,}319$ [cite: 5, 9, 10, 11]:

$$C_L(\omega) = C_{L,\text{sat}} \left( 1 - e^{-\frac{\omega}{\omega_0}} \right)$$

No artigo original de Robinson e Robinson (2013), a formulação é formalmente numerada como **Equação (10)**, e os valores dos parâmetros empíricos assim como a discussão de seu comportamento gráfico são apresentados na **Página 6** da publicação [cite: 6, 9, 10, 11]. No texto integral que acompanha a figura demonstrativa no artigo, os autores esclarecem que a curva contínua ajustada aos dados empíricos representa a Equação (10), enquanto a linha tracejada representa a aproximação linear válida exclusivamente para valores reduzidos de $\omega$, onde $C_L(\omega) \approx 7{,}91 \times 10^{-4} \, \omega$ [cite: 6].

|Parâmetro da Equação (10)|Valor Numérico|Unidade|Função Aerodinâmica|
|---|---|---|---|
|$C_{L,\text{sat}}$|$0{,}319$|Adimensional|Limite assintótico máximo do coeficiente de sustentação Magnus [cite: 5, 9, 10].|
|$k_{\text{exp}}$|$2{,}48 \times 10^{-3}$|$\text{s/rad}$|Coeficiente de decaimento exponencial de resposta ao spin [cite: 2, 5].|
|$\omega_0$ ($1/k_{\text{exp}}$)|$\approx 403{,}23$|$\text{rad/s}$|Velocidade angular característica de transição ($\sim 63{,}2\%$ do valor saturado) [cite: 9, 10, 11].|
|Limite para $\omega \to 0$|$7{,}91 \times 10^{-4} \omega$|Adimensional|Inclinação linear aproximada em regimes de baixa rotação [cite: 6].|

Premissas Físicas, Modelação Aerodinâmica e Domínio de Validade

A fundamentação teórica da Equação (10) por Robinson e Robinson baseia-se em um conjunto consistente de hipóteses mecânicas e aerodinâmicas que delimitam as condições sob as quais o modelo descreve a realidade física de forma fidedigna [cite: 1].

A primeira hipótese estabelece que a força Magnus ou de sustentação ($\vec{F}_L$) atua em uma direção estritamente perpendicular ao plano formado pelo vetor velocidade translacional instantânea do projétil ($\vec{V}$) e pelo vetor velocidade angular de rotação ($\vec{\omega}$) [cite: 1, 12]. A orientação vetorial segue rigorosamente a regra da mão direita definida pelo produto vetorial $\vec{\omega} \times \vec{V}$, garantindo que o desvio lateral ou vertical do projétil seja ortogonal à sua trajetória instantânea de voo [cite: 1, 12, 13].

A segunda premissa assume que a magnitude da força Magnus é proporcional ao quadrado da velocidade translacional da bola relativa ao ar, à densidade do fluido ($\rho$), à área da seção transversal da esfera ($A = \pi R^2$) e ao seno do ângulo $\theta$ formado entre $\vec{\omega}$ e $\vec{V}$ [cite: 1, 2, 13]. Matematicamente, a força é expressa por $F_L = \frac{1}{2} \rho A C_L(\omega) V^2 \sin\theta$ [cite: 1, 2, 13]. A partir desta formulação, a terceira hipótese assume que, dentro do intervalo de velocidades tipicamente praticado em jogos esportivos, o coeficiente $C_L$ é predominantemente uma função da velocidade angular $\omega$, exibindo uma dependência direta insignificante em relação à velocidade translacional $V$ quando o parâmetro de spin permanece fixo [cite: 1, 7].

A quarta hipótese simplificadora adota um coeficiente de arrasto constante ($C_D \approx 0{,}45$) para os projéteis esféricos analisados, operando no regime de Reynolds subcrítico [cite: 1, 2]. Finalmente, assume-se que o vetor velocidade angular $\vec{\omega}$ mantém sua orientação espacial inalterada ao longo de trajetórias de curta duração devido à ausência de torques externos assimétricos relevantes, embora o amortecimento viscoso do módulo da rotação possa ser integrado como um decaimento exponencial temporal da forma $\omega(t) = \omega_0 e^{-t/\tau}$ sem alterar a validade da Equação (10) em cada instante [cite: 9, 10, 14].

O domínio de validade da Equação (10) foi mapeado considerando as restrições operacionais do fluxo fluido e a geometria dos projéteis esportivos analisados no artigo original [cite: 1, 7, 15].

|Variável de Domínio|Intervalo Operacional|Significado e Fronteira Física|
|---|---|---|
|Velocidade Angular ($\omega$)|$100 \text{ rad/s} \le \omega \le 450 \text{ rad/s}$|Cobre de $955 \text{ rpm}$ a $4300 \text{ rpm}$, englobando lançamentos e tacadas profissionais [cite: 7, 15].|
|Velocidade Translacional ($V$)|$25 \text{ m/s} \le V \le 50 \text{ m/s}$|Faixa entre $90 \text{ km/h}$ e $180 \text{ km/h}$, típica de esportes de bola rápida [cite: 10, 15].|
|Número de Reynolds ($Re$)|$3 \times 10^3 \le Re \le 10^5$|Regime subcrítico e de transição suave da camada limite em esferas [cite: 2, 15].|
|Razão de Spin ($S = \frac{\omega R}{V}$)|$S \le 0{,}5$|Limite superior típico onde a circulação não desestabiliza a esteira turbulenta [cite: 14, 15].|
|Geometria do Projétil|Esferas lisas, alveoladas ou com costura|Aplicável a bolas de golfe, beisebol, críquete e tênis [cite: 1, 6].|

Fundamentação Empírica e Fontes Experimentais de Comparação

A derivação dos parâmetros $0{,}319$ e $2{,}48 \times 10^{-3}$ presentes na Equação (10) por Robinson e Robinson baseou-se na compilação e reanálise de dados experimentais clássicos obtidos por diferentes pesquisadores em ensaios de túnel de vento [cite: 1, 6].

A primeira fonte experimental primária utilizada consiste no trabalho pioneiro de J. M. Davies (1949), intitulado _"The aerodynamics of golf balls"_, no qual o autor realizou medições rigorosas da força de sustentação e arrasto sobre bolas de golfe padrão contendo alvéolos do tipo _dimple_ e superfície em malha (_mesh_) [cite: 1, 6]. Os testes de Davies foram conduzidos em túnel de vento sob velocidade uniforme de fluxo de $105 \text{ ft/s}$ ($115 \text{ km/h}$), variando-se amplamente a velocidade angular de rotação [cite: 1, 6]. Os dados de Davies forneceram os pontos experimentais fundamentais para mapear a resposta de $C_L$ em regimes de rotação moderada e elevada, demonstrando claramente o início do achatamento da curva de sustentação em altas velocidades angulares [cite: 1, 6].

A segunda fonte experimental decisiva foi o estudo realizado por L. J. Briggs (1959), no qual o pesquisador mediu a força Magnus exercida sobre bolas de beisebol profissionais submetidas a rotações fixas de $N = 1200 \text{ rpm}$ ($\approx 125{,}66 \text{ rad/s}$) e $N = 1800 \text{ rpm}$ ($\approx 188{,}50 \text{ rad/s}$) [cite: 1, 6]. Para cada velocidade de rotação, Briggs variou a velocidade do fluxo de ar entre $75 \text{ ft/s}$ e $150 \text{ ft/s}$ ($82 \text{ a } 165 \text{ km/h}$), descobrindo que as variações no coeficiente $C_L$ em função de $V$ eram pequenas quando comparadas com a magnitude do efeito da velocidade angular $\omega$ [cite: 1, 6]. Essa constatação empírica sustentou a hipótese de Robinson e Robinson de tratar $C_L$ como uma função dependente primariamente de $\omega$ na Equação (10) [cite: 1, 6].

A terceira referência integradora foi o livro do físico C. B. Daish (1972), _The Physics of Ball Games_, no qual o autor reuniu os dados empíricos de Davies (1949) e Briggs (1959), adicionando dados experimentais não publicados sobre bolas de golfe para construir um gráfico sintético unificado (apresentado como Figura 13.1 em sua obra) [cite: 1, 6]. Robinson e Robinson adotaram essa matriz consolidada de Daish como a referência gráfica principal para ajustar a Equação (10), plotando os pontos médios de Davies (representados por círculos preenchidos), os dados não publicados de Daish (círculos abertos) e as médias de Briggs (quadrados abertos) em contraste direto com a curva exponencial saturante contínua [cite: 1, 6].

|Estudo Experimental|Projétil Analisado|Condições de Ensaio|Contribuição para a Equação (10)|
|---|---|---|---|
|**Davies (1949)**|Bolas de golfe (_dimple_ e _mesh_)|$V = 105 \text{ ft/s}$ ($115 \text{ km/h}$); $\omega$ variável|Identificação do achatamento saturante de $C_L$ em alta rotação [cite: 1, 6].|
|**Briggs (1959)**|Bolas de beisebol profundas|$N = 1200, 1800 \text{ rpm}$; $V = 75 - 150 \text{ ft/s}$|Confirmação da fraca dependência de $C_L$ em relação a $V$ [cite: 1, 6].|
|**Daish (1972)**|Compilação multiesporte|Matriz sintética (Figura 13.1 de sua obra)|Base direta de dados digitizados usada para ajustar o parâmetro $0{,}319$ [cite: 1, 6].|

Implicações para a Mecânica dos Fluidos e Trajetórias de Voo

A formulação da lei saturante representada pela Equação (10) introduziu um avanço qualitativo no entendimento da aerodinâmica de projéteis esféricos ao conectar a resposta global do coeficiente de sustentação aos fenômenos locais da camada limite [cite: 1, 5, 14].

A origem física da força Magnus decorre do deslocamento assimétrico dos pontos de separação da camada limite nas superfícies opostas do projétil em rotação [cite: 14, 16]. No lado da esfera onde a velocidade tangencial de rotação possui a mesma direção do fluxo incidente (lado recuado), a superfície injeta momento linear no fluido dentro da camada limite, retardando o ponto de separação e deslocando-o para a jusante [cite: 14]. No lado oposto (lado avançado), a rotação opõe-se ao fluxo de ar, antecipando a separação da camada limite sob o gradiente adverso de pressão [cite: 14]. Esse deslocamento assimétrico altera o padrão de circulação do escoamento, defletindo a esteira turbulenta para um dos lados e gerando uma força de reação perpendicular sobre o corpo [cite: 14, 16].

Em regimes de baixa velocidade angular ($\omega \ll \omega_0$), pequenos acréscimos na rotação provocam deslocamentos diretamente proporcionais nos pontos de separação, resultando no crescimento linear do coeficiente $C_L$ [cite: 5, 6]. No entanto, à medida que $\omega$ aumenta, o ponto de separação no lado avançado aproxima-se do limite físico representado pelo ponto de estagnação frontal, enquanto no lado recuado a camada limite torna-se totalmente turbulenta e não pode ser deslocada indefinidamente para além do polo posterior da esfera [cite: 5, 14]. Essa restrição mecânica impõe um teto para a circulação líquida máxima que pode ser induzida ao redor do projétil, manifestando-se como o limite assintótico de $C_{L,\text{sat}} = 0{,}319$ determinado pela Equação (10) [cite: 5, 9, 10, 11].

Na computação de trajetórias esportivas, a aplicação da lei saturante previne a ocorrência de deflexões irrealistas que seriam prefeitas por modelos lineares ilimitados em altas taxas de rotação [cite: 1, 5, 6]. Além disso, a combinação da Equação (10) com a taxa de desaceleração translacional em trajetórias reais expõe fenômenos dinâmicos complexos [cite: 1, 9]. Uma vez que a velocidade translacional $V$ de uma bola de tênis ou de críquete decai ao longo do voo devido ao arrasto aerodinâmico em uma taxa muito mais rápida do que o decaimento da velocidade angular $\omega$, o parâmetro de spin instantâneo $S(t) = \frac{\omega(t) R}{V(t)}$ cresce na fase final da trajetória [cite: 9, 10, 14]. Como o coeficiente $C_L(\omega)$ permanece estável próximo do patamar saturado, a força Magnus passa a dominar proporcionalmente a dinâmica do movimento à medida que $V$ diminui, provocando uma queda vertical acentuada (_dip_) e um desvio lateral progressivo (_drift_) nos estágios finais do vôo [cite: 1, 17].

A inclusão da Equação (10) no sistema de equações diferenciais tridimensionais formulado por Robinson e Robinson permitiu também modelar com elevada precisão o comportamento de projéteis em condições de vento cruzado [cite: 1, 7]. Ao utilizar uma função saturante contínua, o modelo prevê corretamente que variações na velocidade relativa induzidas por rajadas de vento não geram flutuações desproporcionais na sustentação Magnus, fornecendo uma representação matemática estável e fisicamente realista para a mecânica de voo de esferas em rotação [cite: 1, 7].

Conclusões

A publicação original de Garry Robinson e Ian Robinson em 2013 no periódico _Physica Scripta_ (Vol. 88, 018101) estabeleceu uma contribuição definitiva para a aerodinâmica de projéteis esféricos em rotação [cite: 1, 2, 4]. A lei saturante proposta para o coeficiente de sustentação aerodinâmica é explicitada rigorosamente na **Equação (10)**, localizada na **Página 6** do artigo original, assumindo a forma exata [cite: 6, 9, 10, 11]:

$$C_L(\omega) = 0{,}319 \left[ 1 - \exp\left(-2{,}48 \times 10^{-3} \, \omega\right) \right]$$

Esta equação fundamenta-se nas hipóteses de ortogonalidade do vetor sustentação em relação ao produto $\vec{\omega} \times \vec{V}$, proporcionalidade quadrática da força em relação à velocidade translacional, constância do coeficiente de arrasto ($C_D \approx 0{,}45$) no regime subcrítico e independência primária de $C_L$ em relação a $V$ no domínio operacional de rotações ($\omega \in [100, 450] \text{ rad/s}$) e velocidades ($V \in [25, 50] \text{ m/s}$) [cite: 1, 2, 7, 13, 15].

A calibração dos parâmetros $0{,}319$ e $2{,}48 \times 10^{-3}$ foi obtida mediante a síntese de dados experimentais clássicos de **Davies (1949)** para bolas de golfe, **Briggs (1959)** para bolas de beisebol e a matriz consolidada de **Daish (1972)** [cite: 1, 6]. Ao capturar com precisão a saturação da circulação associada ao comportamento da camada limite, a Equação (10) permanece como uma formulação de referência para o cálculo de trajetórias na física dos esportes, na mecânica dos fluidos e na balística aplicada [cite: 1, 2, 5, 9].

---

1. The motion of an arbitrarily rotating spherical projectile and its application to ball games, [https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games)
2. Study of the asymptotic motion of a sporting projectile taking into account the Magnus force - arXiv, [https://arxiv.org/pdf/2409.15110](https://www.google.com/url?sa=E&q=https%3A%2F%2Farxiv.org%2Fpdf%2F2409.15110)
3. Australian physicists cast new light on spin-bowling - EurekAlert!, [https://www.eurekalert.org/news-releases/587177](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.eurekalert.org%2Fnews-releases%2F587177)
4. Dr Garry Robinson - UNSW, [https://www.unsw.edu.au/staff/garry-robinson](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.unsw.edu.au%2Fstaff%2Fgarry-robinson)
5. On the Aerodynamic Forces on a Baseball, With Applications - Frontiers, [https://www.frontiersin.org/journals/applied-mathematics-and-statistics/articles/10.3389/fams.2018.00066/pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.frontiersin.org%2Fjournals%2Fapplied-mathematics-and-statistics%2Farticles%2F10.3389%2Ffams.2018.00066%2Fpdf)
6. Lift coefficient, CL, versus rotational speed, ω, for golf balls and... - ResearchGate, [https://www.researchgate.net/figure/Lift-coefficient-CL-versus-rotational-speed-o-for-golf-balls-and-baseballs-Filled_fig5_258303995](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Ffigure%2FLift-coefficient-CL-versus-rotational-speed-o-for-golf-balls-and-baseballs-Filled_fig5_258303995)
7. Garry Robinson's research works | University of South Wales, Pontypridd and other places, [https://www.researchgate.net/scientific-contributions/Garry-Robinson-2082297832](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fscientific-contributions%2FGarry-Robinson-2082297832)
8. Inertial Forces in Sports Analysis | PDF - Scribd, [https://www.scribd.com/document/914244296/Robinson-2017-Phys-Scr-92-043001](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F914244296%2FRobinson-2017-Phys-Scr-92-043001)
9. Model trajectories for a spinning tennis ball: I. The service stroke - ResearchGate, [https://www.researchgate.net/publication/328816286_Model_trajectories_for_a_spinning_tennis_ball_I_The_service_stroke](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F328816286_Model_trajectories_for_a_spinning_tennis_ball_I_The_service_stroke)
10. The lift coefficient, CL, for new tennis balls plotted as a function of... - ResearchGate, [https://www.researchgate.net/figure/The-lift-coefficient-CL-for-new-tennis-balls-plotted-as-a-function-of-the-angular_fig4_328816286](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Ffigure%2FThe-lift-coefficient-CL-for-new-tennis-balls-plotted-as-a-function-of-the-angular_fig4_328816286)
11. The coordinate system used for the spin (angular velocity) vector, [https://www.researchgate.net/figure/The-coordinate-system-used-for-the-spin-angular-velocity-vector_fig20_328816286](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Ffigure%2FThe-coordinate-system-used-for-the-spin-angular-velocity-vector_fig20_328816286)
12. Efecto Magnus, [http://www.sc.ehu.es/sbweb/fisica3/fluidos/magnus/magnus.html](https://www.google.com/url?sa=E&q=http%3A%2F%2Fwww.sc.ehu.es%2Fsbweb%2Ffisica3%2Ffluidos%2Fmagnus%2Fmagnus.html)
13. Dynamic analysis of rounded projectiles: Software solution development - Dialnet, [https://dialnet.unirioja.es/descarga/articulo/9707115.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdialnet.unirioja.es%2Fdescarga%2Farticulo%2F9707115.pdf)
14. Numerical simulations of a cricket ball trajectory - Indian Academy of Sciences, [https://www.ias.ac.in/article/fulltext/sadh/050/0075](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.ias.ac.in%2Farticle%2Ffulltext%2Fsadh%2F050%2F0075)
15. UNIVERSIDAD AUTÓNOMA DE NUEVO LEÓN, [http://eprints.uanl.mx/19676/1/1080314196.pdf](https://www.google.com/url?sa=E&q=http%3A%2F%2Feprints.uanl.mx%2F19676%2F1%2F1080314196.pdf)
16. Baseball Aerodynamics - The Physics of Baseball - University of Illinois, [https://baseball.physics.illinois.edu/aero.html](https://www.google.com/url?sa=E&q=https%3A%2F%2Fbaseball.physics.illinois.edu%2Faero.html)
17. Playing cricket: Physicists cast new light on spin-bowling | ScienceDaily, [https://www.sciencedaily.com/releases/2013/07/130704094920.htm](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.sciencedaily.com%2Freleases%2F2013%2F07%2F130704094920.htm)

Citadas no relatório

17

Não citadas