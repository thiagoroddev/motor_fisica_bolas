Mecânica de Compressão e Indentação de Cascas Esféricas Pressurizadas: Formulações Teóricas, Regimes de Deformação e Evidências Experimentais

A resposta mecânica de cascas esféricas delgadas sob carregamentos concentrados ou distribuídos constitui um problema fundamental na mecânica dos sólidos e na biofísica de tecidos e células [cite: 1, 2, 3]. A presença de curvatura intrínseca acopla de maneira inextricável as deformações de flexão e de estiramento da calota esférica, conferindo-lhe uma rigidez geométrica substancialmente superior à de placas planas de mesma espessura e material [cite: 2]. Quando a casca é submetida a uma pressão interna de insuflamento $p$, a tensão de membrana pré-existente altera drasticamente o modo de acomodação das cargas aplicadas por sondas esféricas ou placas planas, modificando a distribuição local de tensões, a geometria do contato e a estabilidade estrutural [cite: 3, 4, 5].

Esta análise sintetiza os desenvolvimentos teóricos e experimentais acerca do comportamento de cascas esféricas pressurizadas sob compressão por sondas esféricas e placas planas rígidas. O documento detalha as formulações analíticas de rigidez, a distribuição espacial da pressão de contato, os regimes de deformação e as instabilidades de borda, mantendo a caracterização de geometrias esféricas estritamente separada de estruturas elipsoidais e cilíndricas [cite: 2, 4, 6].

Fundamentos Teóricos e Parâmetros Geométrico-Elásticos

O comportamento elástico de uma casca esférica fina sob pressão interna e compressão mecânica é governado pelas propriedades do material — módulo de Young $E$ e coeficiente de Poisson $\nu$ — e por seus parâmetros geométricos, nomeadamente o raio médio $R$ e a espessura da parede $h$ [cite: 3, 6, 7]. A resposta do sistema varia conforme a magnitude da espessura relativa $h/R$, a escala do deslocamento de indentação $w_0$ no polo de contato e o nível de insuflamento interno $p$ [cite: 3].

A rigidez de flexão da parede da casca, denotada por $D$, representa a resistência a momentos fletores e é expressa por:

$$D = \frac{E h^3}{12(1-\nu^2)}$$

Por outro lado, a rigidez extensional ou ao estiramento no plano da membrana, denotada por $K$, rege a resposta a tensões tangenciais e é dada por:

$$K = \frac{E h}{1-\nu^2}$$

A competição espacial entre o momento fletor e o esforço de estiramento define um comprimento característico de flexão na casca esférica, denotado por $\ell_b$ [cite: 3]:

$$\ell_b = \left(\frac{D R^2}{K}\right)^{1/4} = \sqrt{\frac{h R}{\sqrt{12(1-\nu^2)}}}$$

Este comprimento de onda elástico dita a extensão espacial ao longo da qual as perturbações de flexão aplicadas no polo atenuam-se à medida que se deslocam em direção ao equador da esfera [cite: 3, 6].

A introdução de uma pressão interna uniforme $p$ gera tensões estáticas de membrana no estado não deformado, dadas por $\sigma_0 = \frac{p R}{2 h}$ [cite: 8]. Para mensurar a precedência do efeito de insuflamento sobre a flexão intrínseca da casca, define-se o parâmetro adimensional de pressão $\tau$ [cite: 2, 3]:

$$\tau = \frac{p R^2}{E h^2} \sqrt{12(1-\nu^2)}$$

Quando $\tau \ll 1$, a mecânica do contato é dominada pela rigidez elástica de flexão e curvatura da parede [cite: 2, 3]. Quando $\tau \gg 1$, a tensão de tração prévia no plano da casca atua como o principal mecanismo de restauração contra a deformação transversal, sobrepujando a resistência fletora [cite: 3, 5].

Regimes de Indentação e Relações Força-Deslocamento

A compressão de cascas esféricas pressurizadas por uma sonda pontual, sonda esférica de raio $R_p$ ou placa plana apresenta regimes distintos de resposta força-deslocamento ($F$ versus $w_0$), condicionados pelo nível de pressão interna e pela profundidade da indentação [cite: 3, 9].

Em regimes de baixa pressão ($\tau \ll 1$) e indentações pequenas em relação à espessura ($w_0 \ll h$), a casca exibe uma resposta elástica linear governada pela flexão local [cite: 2, 3]. A rigidez de indentação linear $k_1 = F / w_0$ para cascas não pressurizadas ajusta-se à solução clássica de Reissner, dada por $k_1^{\text{unpress}} = \frac{8 D}{\ell_b^2} = \frac{2 E h^2}{R \sqrt{3(1-\nu^2)}}$ [cite: 2, 3, 10]. Conforme a pressão interna é incrementada mantendo-se no regime de pequenas indentações, a pré-tensão de membrana reforça a estrutura, elevando a rigidez linear $k_1(\tau)$ de forma monótona [cite: 2, 3]. No limite de forte pressurização ($\tau \gg 1$), a rigidez linear inicial transita assintoticamente para uma dependência proporcional à raiz quadrada da pressão e do módulo de elasticidade, escalando como $k_1 \sim 2 \pi \sqrt{p E h}$ [cite: 3, 4].

Quando a profundidade de indentação ultrapassa a espessura da casca ($w_0 \gg h$), o comportamento mecânico diverge radicalmente dependendo da presença ou ausência de insuflamento [cite: 3]. Em cascas não pressurizadas ($p = 0$), a calota submetida à força polar sofre uma inversão local de curvatura, formando um cume circular concêntrico no qual a energia de flexão se concentra, resultando no regime não linear de Pogorelov onde a força escala não linearmente como $F \propto w_0^2$ ou $F \sim E h^{5/2} R^{-1} w_0^{3/2}$ [cite: 3].

Em cascas pressurizadas ($p > 0$, $\tau \gg 1$), a pressão interna impede a concentração extrema de curvatura no cume circular, forçando o perfil deformado a adotar a geometria de um espelho concêntrico da calota original, fenômeno conhecido como _mirror buckling_ [cite: 3]. O perfil de deslocamento na zona invertida é parametrizado por $w(r) = -w_0 + \frac{r^2}{R}$ para raios menores que o raio de inversão $r_i = \sqrt{w_0 R}$ [cite: 3]. O trabalho realizado pela força externa $F$ é balanceado primariamente pelo trabalho de variação de volume contra a pressão interna $p$ [cite: 3]. Esse mecanismo restabelece uma relação perfeitamente linear de força-deslocamento caracterizada pelo segundo regime de rigidez, denotado por $k_2$ [cite: 3]:

$$F = k_2 w_0 = \pi p R w_0$$

Neste regime de grande indentação, a rigidez efetiva $k_2 = \pi p R$ torna-se completamente independente dos parâmetros elásticos da parede ($E, h, \nu$), dependendo exclusivamente do raio macroscópico $R$ e da pressão interna $p$ [cite: 3].

Efeito da Geometria da Sonda: Indentador Esférico versus Placa Plana

A extensão das soluções teóricas de forças pontuais para geometrias de contato realistas envolve a consideração da área de contato finita desenvolvida sob o indenter [cite: 1, 9, 10]. Quando uma casca esférica pressurizada é induzida à deformação por uma sonda esférica de raio $R_p$, o raio da área de contato $a_c$ evolui com a profundidade de penetração [cite: 10, 11]. Para indentações rasas em que o raio de contato permanece inferior ao comprimento de flexão ($\alpha_c \ll \ell_b$), a força restauradora aproxima-se da solução de força pontual, apresentando insensibilidade ao raio da sonda $R_p$ [cite: 10, 11]. A área de contato cresce geometricamente como $a_c \approx \sqrt{R_p w_0}$ [cite: 10, 11].

No regime de grande indentação ($w_0 \gg h$) sob sonda esférica, a curvatura do indenter limita a variação de volume da casca invertida em comparação com uma sonda pontual [cite: 1, 9]. A rigidez no segundo regime linear é corrigida pela geometria da sonda, assumindo a forma $k_2^{\text{esf}} \approx \pi p R \left(1 + \frac{R}{R_p}\right)^{-1}$ [cite: 1, 9]. No limite em que o raio da sonda tende ao infinito ($R_p \to \infty$), o comportamento converge para o caso de compressão por placa plana rígida [cite: 1, 9].

|Parâmetro / Regime|Sonda Pontual|Sonda Esférica (Raio $R_p$)|Placa Plana Rígida|
|---|---|---|---|
|**Raio de Contato (**$a_c$**)**|Pontual ($a_c \to 0$)|$a_c \approx \sqrt{R_p w_0}$|$a_c \approx \ell_b$ (inicial); $a = R \sin\alpha$|
|**Rigidez Linear Pequena (**$w_0 \ll h$**)**|$k_1 = \frac{8 D}{\ell_b^2}$|$k_1^{\text{esf}} \approx k_1$ (se $a_c \ll \ell_b$)|$k_1^{\text{placa}} \approx k_1 + \Delta k_{\text{borda}}$|
|**Perfil da Região Deformada**|Depressão local polar|Conformação parabólica à sonda|Achatamento plano horizontal ($w(r)=w_0$)|
|**Rigidez Grande Indentação (**$w_0 \gg h$**)**|$k_2 = \pi p R$|$k_2^{\text{esf}} = \pi p R \left(1 + \frac{R}{R_p}\right)^{-1}$|$k_2^{\text{placa}} = \pi p R$|
|**Distribuição de Pressão de Contato**|Singularidade no polo|Máximo central ($r=0$)|Mínimo no centro ($r=0$), pico na borda ($r=a$)|

Na compressão por placa plana rígida, a superfície da casca é forçada a achatar-se completamente contra a placa na zona de contato, impondo um deslocamento uniforme $w(r) = w_0$ dentro da região de raio $a = R \sin\alpha$, onde $\alpha$ é o ângulo polar do limite de contato [cite: 6].

Geometria do Contato e Distribuição da Pressão sob Placa Plana: Modelo Updike-Kalnins

O problema do contato axissimétrico entre uma casca esférica elástica e uma placa plana rígida sem atrito foi formulado e resolvido analiticamente por Updike e Kalnins (1970, 1972) [cite: 6, 12]. A análise divide o domínio da casca em duas regiões contínuas acopladas na coordenada angular $\phi_0 = \alpha$, correspondente ao raio de contato achatado $a = R \sin\alpha$ [cite: 6].

Na região achatada de contato ($\phi \le \alpha$), a parede da casca perde sua curvatura inicial, adotando a geometria plana da placa [cite: 6]. As equações de equilíbrio para esta zona conformam-se às de uma placa circular pressurizada apoiada sobre fundação rígida [cite: 6]. Na região livre ($\phi > \alpha$), a casca estende-se em direção ao equador sem contato direto com a placa [cite: 6]. As soluções das equações de Reissner para esta zona são expressas em termos das funções de Kelvin ($\text{ker } x, \text{kei } x$) e suas derivadas, com a variável adimensional $x = k_1 \phi$, onde $k_1^4 = \frac{E h R^2}{D}$ [cite: 6].

Diferentemente do perfil Hertziano clássico observado no contato de esferas maciças (onde a pressão é máxima no centro $r=0$), a distribuição da pressão de contato $q(r)$ entre uma casca esférica elástica delgada e uma placa plana apresenta um perfil inversamente distribuído, com valor mínimo no centro ($r=0$) e valor máximo na periferia ($r=a$) da área de contato [cite: 6].

A equação para a distribuição da pressão de contato normal $q(\phi)$ na zona achatada ($\phi \le \alpha$) é dada analiticamente por [cite: 6]:

$$q(\phi) - p = -\frac{C h^4 A_1 J_0(k_1 \phi)}{R}$$

onde $J_0$ é a função de Bessel de primeira espécie e ordem zero, $A_1$ é uma constante de integração determinada pelas condições de continuidade de borda, e $C$ representa o coeficiente de rigidez ao cisalhamento transversal [cite: 6].

A força total $P$ transmitida pela casca à placa plana é obtida integrando-se o campo de pressões ou através do equilíbrio do esforço cortante transversal $Q_0$ na borda da zona de contato $r=a$ [cite: 6]:

$$P = 2 \pi a Q_0 = 2 \pi \int_{0}^{a} q(r) \, r \, dr$$

As flexões localizadas na transição entre a zona achatada e a zona livre geram picos marcantes nos momentos fletores radiais $M_\phi$ e circunferenciais $M_\theta$ na vizinhança imediata do anel periférico $r = a$ [cite: 6]. Consequentemente, essa borda circular constitui o sítio crítico para o início de falhas por plastificação ou fratura [cite: 6, 13]. A concentração de esforços na borda permite que a pressão interna no centro da zona achatada seja transmitida quase inalterada à superfície da placa, princípio que fundamenta a medição de pressão intraocular por tonometria de aplanação [cite: 6].

Instabilidades de Deformação: Plissamento, Flambagem e Escoamento Plástico

À medida que o carregamento compressivo progride, a casca esférica pressurizada passa por transições de instabilidade elástica ou plastificação que alteram a distribuição de tensões e o perfil de contato [cite: 5, 13, 14].

Enquanto cascas não pressurizadas colapsam por flambagem poligonal concentrada no ponto de carga, cascas esféricas submetidas a alta pressão interna e comprimidas por placa plana ou sonda desenvolvem tensões circunferenciais de compressão na vizinhança da zona achatada [cite: 5, 14]. Quando o deslocamento de indentação ultrapassa um limiar crítico $w_{0,c}$, essas tensões circunferenciais superam a tração de membrana prévia, deflagrando uma instabilidade de plissamento (_wrinkling instability_) [cite: 5, 14]. O perfil de deformação desenvolve ondulações radiais periódicas ao redor da zona central de contato [cite: 5, 14]. O número de rugas $N_w$ e o comprimento de onda dessas instabilidades são ditados pela competição entre a rigidez de flexão da casca $D$ e a tensão de membrana proporcional a $p$, escalando diretamente com o parâmetro adimensional de pressão $\tau$ [cite: 5, 14].

Em materiais elastoplásticos (como cascas metálicas ou poliméricas sintéticas), o aumento da força compressiva por uma placa plana pode induzir o escoamento plástico antes do surgimento de instabilidades elásticas globais [cite: 13]. O início do escoamento plástico (_yield inception_) ocorre na superfície interna ou externa da casca precisamente no anel de borda do contato ($r = a$), impulsionado pelos picos de momento fletor $M_\phi$ e esforço cortante $Q_0$ [cite: 6, 13]. O limiar de carga para o início da deformação plástica permanente é parametrizado pela razão $(h/R)(E/\sigma_y)$, onde $\sigma_y$ é a tensão de escoamento do material [cite: 13]. A formação de uma chapa plástica na borda reduz a rigidez incremental da casca e altera de forma irreversível o perfil de contato pós-descarregamento [cite: 13].

Distinção Estrutural: Cascas Esféricas versus Cascas Elipsoidais e Cilíndricas

A compreensão precisa da mecânica de cascas esféricas exige a separação rigorosa de suas formulações em relação às de geometrias não esféricas, como elipsoides e cilindros, devido a diferenças fundamentais na curvatura superficial e no estado de tensão [cite: 2, 4].

Nas cascas esféricas, a curvatura principal é isotrópica e constante em todos os pontos da superfície ($\kappa_1 = \kappa_2 = 1/R$), resultando em uma curvatura Gaussiana uniforme $\kappa_G = 1/R^2$ e curvatura média $H = 1/R$ [cite: 2, 4, 8]. Essa simetria garante que a resposta a uma força polar seja axi-simétrica e independente da orientação azimutal [cite: 3, 6].

Em contraste, elipsoides (prolatos ou oblatos) e cilindros possuem curvaturas principais aniso-trópicas ($\kappa_1 \neq \kappa_2$) [cite: 2, 4]. Em cascas elipsoidais não pressurizadas, a rigidez de indentação local $k_1^{\text{elip}}$ não depende do raio médio, mas sim da curvatura Gaussiana local no ponto de aplicação da carga $\kappa_G = \kappa_1 \kappa_2$ [cite: 2, 4]:

$$k_1^{\text{elip}} = 8 \sqrt{B \, E \, h \, \sqrt{\kappa_G}}$$

Sob pressurização, elipsoides exibem uma inversão de rigidez dependente da geometria: a baixas pressões, elipsoides oblatos são mais rígidos que os prolatos devido à maior curvatura Gaussiana no polo; contudo, a altas pressões, a tensão no plano torna-se compressiva na região equatorial de elipsoides oblatos, tornando-os mais macios e suscetíveis à flambagem induzida por pressão, ao passo que elipsoides prolatos enrijecem [cite: 2, 4].

No caso de cascas cilíndricas de raio $R$, a curvatura ao longo do gerador axial é nula ($\kappa_1 = 0$), o que implica uma curvatura Gaussiana nula ($\kappa_G = 0$) [cite: 2, 4]. Em estado não pressurizado, a ausência de rigidez de curvatura na direção axial faz com que a rigidez a forças pontuais seja drasticamente menor do que na esfera [cite: 2, 4]. Quando pressurizados, os cilindros desenvolvem um estado de tensão anisotrópico em que a tensão de aro (circunferencial) $\sigma_\theta = p R / h$ é o dobro da tensão axial $\sigma_x = p R / (2 h)$ [cite: 8]. Essa anisotropia força a zona de indentação a adotar um perfil elíptico e introduz correções logarítmicas na relação força-deslocamento ($F \propto w_0 / \log(R/w_0)$), contrastando com a resposta estritamente linear $F = \pi p R w_0$ observada em cascas esféricas [cite: 2, 4].

Síntese de Validações Experimentais e Biofísicas

A aplicabilidade das equações de compressão e indentação de cascas esféricas pressurizadas foi confirmada por experimentos em diversas escalas dimensionais, integrando sistemas artificiais e biológicos [cite: 3, 5].

Na escala micrométrica e nanométrica, a técnica de microscopia de força atômica (AFM) equipada com ponteiras esféricas ou pontuais tem sido amplamente utilizada para medir a pressão de turgor $p$ e o módulo elástico $E$ da parede de microrganismos e vesículas [cite: 3, 15]. Experimentos de indentação em células de levedura (_Saccharomyces cerevisiae_) e bactérias esféricas confirmam a existência do primeiro regime linear $k_1$ sob pequenas deformações, permitindo extrair o módulo de Young da parede celular ($E \sim 100-300\text{ MPa}$) [cite: 3, 15]. Em microcápsulas poliméricas submetidas a compressão entre placas planas horizontais, ensaios controlados por variação osmótica validaram a transição para o segundo regime linear de rigidez $k_2 = \pi p R$, demonstrando que para grandes indentações a força de reação depende exclusivamente do insuflamento interno [cite: 3].

Na macroescala, experimentos utilizando esferas de elastômeros finos (como PDMS e borrachas de silicone) e bolas infláveis submetidas a compressão por placas rígidas permitiram mapear com precisão o surgimento da instabilidade de plissamento periférico (_wrinkling_) e a transição para o escoamento plástico local, confirmando as previsões do modelo Updike-Kalnins para a distribuição de pressão de contato [cite: 5, 6, 16].

|Escala / Sistema|Material da Casca|Sonda / Indentador|Faixa de Pressão ($p$)|Parâmetros Medidos e Fenômenos Observados|
|---|---|---|---|---|
|**Células de Levedura (****S. cerevisiae****)**|Parede polissacarídica ($h \sim 100\text{ nm}$)|Ponteira de AFM ($R_p \sim 20-100\text{ nm}$)|$p \sim 0,2 - 0,9\text{ MPa}$ (Turgor)|Validação do regime linear $k_1$; extração simultânea de $E$ e $p$ em pequena indentação [cite: 3, 15].|
|**Microcápsulas Poliméricas**|Polieletrolíticos / Poliamida ($h/R \sim 0,01$)|Placa plana paralela|$p \sim 0 - 100\text{ kPa}$ (Osmótico)|Transição do regime de Reissner para $k_2 = \pi p R$; observação de inversão de calota (_mirror buckling_) [cite: 3].|
|**Olho Humano / Córnea (Tonometria)**|Tecido colagenoso ($R \sim 7,8\text{ mm}, h \sim 0,5\text{ mm}$)|Tonometer de aplanação plana|$p \sim 1 - 4\text{ kPa}$ (Intraocular)|Confirmação do perfil de Updike-Kalnins; transmissão de pressão interna na zona central achatada [cite: 6].|
|**Macroesferas de PDMS / Elastômero**|Polidimetilsiloxano ($R \sim 50\text{ mm}, h \sim 1-2\text{ mm}$)|Sonda esférica / Placa|$p \sim 5 - 50\text{ kPa}$|Mapeamento de plissamento periférico (_wrinkling_); contagem do número de rugas $N_w$ em função de $\tau$ [cite: 5, 14, 16].|

Matriz Comparativa das Formulações de Rigidez em Cascas Esféricas

A tabela a seguir sumariza as equações analíticas consolidadas para a rigidez de compressão e indentação de cascas esféricas em função da geometria do indenter, profundidade de penetração e nível de pressurização interna.

|Configuração de Sonda|Regime de Indentação|Parâmetro de Pressão|Equação Analítica da Rigidez ($F/w_0$)|
|---|---|---|---|
|**Sonda Pontual / Pequena**|Pequena ($w_0 \ll h$)|Unpressurized ($\tau = 0$)|$k_1 = \frac{2 E h^2}{R \sqrt{3(1-\nu^2)}}$|
|**Sonda Pontual / Pequena**|Pequena ($w_0 \ll h$)|Baixa pressão ($\tau \ll 1$)|$k_1(\tau) \approx \frac{2 E h^2}{R \sqrt{3(1-\nu^2)}} \left(1 + c_1 \tau\right)$|
|**Sonda Pontual / Placa Plana**|Pequena ($w_0 \ll h$)|Alta pressão ($\tau \gg 1$)|$k_1 \sim 2 \pi \sqrt{p E h}$|
|**Sonda Pontual / Placa Plana**|Grande ($w_0 \gg h$)|Alta pressão ($\tau \gg 1$)|$k_2 = \pi p R$|
|**Sonda Esférica (**$R_p$**)**|Grande ($w_0 \gg h$)|Alta pressão ($\tau \gg 1$)|$k_2^{\text{esf}} = \pi p R \left(1 + \frac{R}{R_p}\right)^{-1}$|
|**Placa Plana (Updike-Kalnins)**|Achatamento $a = R \sin\alpha$|Geral ($p \ge 0$)|$P = 2 \pi a Q_0 \quad \text{onde } q(a) = q_{\text{máx}}$|

Conclusões

A mecânica de compressão e indentação de cascas esféricas pressurizadas por sondas esféricas ou placas planas revela uma clara transição de regimes operacionais, integrando efeitos de flexão elástica, tração de membrana e geometria de contato [cite: 1, 3, 6].

Para deslocamentos reduzidos ($w_0 \ll h$), a resposta mecânica é dominada pelas propriedades constitutivas do material ($E, \nu$) e pela espessura da parede $h$, escalando com a rigidez de Reissner $E h^2 / R$ modificada pelo fator de pressurização $\tau$ [cite: 2, 3, 10]. Em contrastante, para indentações elevadas ($w_0 \gg h$) em cascas fortemente insufladas ($\tau \gg 1$), a deformação ocorre via inversão de calota (_mirror buckling_), na qual o trabalho mecânico externo é convertido quase integralmente em variação de volume contra a pressão interna [cite: 3]. Nesse domínio, a rigidez da estrutura transita para um valor constante e puramente geométrico ($k_2 = \pi p R$), desacoplando-se do módulo de Young e da espessura do material [cite: 3].

Análises detalhadas do contato com placa plana rígida, fundamentadas no modelo de Updike-Kalnins, comprovam que a distribuição da pressão de contato $q(r)$ não é hertziana, apresentando um mínimo no centro do contato e picos de pressão e momento fletor na borda circular de achatamento $r = a$ [cite: 6]. Essa concentração periférica de esforços atua como o gatilho para instabilidades de plissamento radiais (_wrinkling_) ou para o início de deformações plásticas irreversíveis [cite: 6, 13, 14].

Por fim, a separação rigorosa entre cascas esféricas e geometrias elipsoidais ou cilíndricas permanece essencial: a isotropia da curvatura Gaussiana na esfera garante uma resposta simétrica independente da orientação azimutal, ao passo que cilindros e elipsoides exibem modos de deformação e leis de escala fortemente anisotrópicas, regidas pelas curvaturas principais locais e por estados assimétricos de tensão de membrana [cite: 2, 4].

---

1. Compression of a pressurized spherical shell by a spherical or flat probe | Request PDF - ResearchGate, [https://www.researchgate.net/publication/358588933_Compression_of_a_pressurized_spherical_shell_by_a_spherical_or_flat_probe](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F358588933_Compression_of_a_pressurized_spherical_shell_by_a_spherical_or_flat_probe)
2. Indentation responses of pressurized ellipsoidal and cylindrical elastic shells: Insights from shallow-shell theory | Phys. Rev. E - APS Journals, [https://link.aps.org/doi/10.1103/PhysRevE.104.025004](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fdoi%2F10.1103%2FPhysRevE.104.025004)
3. The indentation of pressurized elastic shells: from polymeric capsules to yeast cells | Journal of The Royal Society Interface, [https://royalsocietypublishing.org/rsif/article/9/68/448/65875/The-indentation-of-pressurized-elastic-shells-from](https://www.google.com/url?sa=E&q=https%3A%2F%2Froyalsocietypublishing.org%2Frsif%2Farticle%2F9%2F68%2F448%2F65875%2FThe-indentation-of-pressurized-elastic-shells-from)
4. Indentation of ellipsoidal and cylindrical elastic shells - Oxford University Research Archive, [https://ora.ox.ac.uk/objects/uuid:6a63bd56-43c0-47a7-8eec-c364c0d426b0/files/m2e5861f3aafc3794ca41c12bfeb50475](https://www.google.com/url?sa=E&q=https%3A%2F%2Fora.ox.ac.uk%2Fobjects%2Fuuid%3A6a63bd56-43c0-47a7-8eec-c364c0d426b0%2Ffiles%2Fm2e5861f3aafc3794ca41c12bfeb50475)
5. Impact of a pressurized membrane: Coefficient of restitution | Phys. Rev. E - APS Journals, [https://link.aps.org/doi/10.1103/PhysRevE.107.055001](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fdoi%2F10.1103%2FPhysRevE.107.055001)
6. Contact Pressure Between an Elastic Spherical Shell and a Rigid Plate - ASME Digital Collection, [https://asmedigitalcollection.asme.org/appliedmechanics/article-pdf/39/4/1110/5452680/1110_1.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fasmedigitalcollection.asme.org%2Fappliedmechanics%2Farticle-pdf%2F39%2F4%2F1110%2F5452680%2F1110_1.pdf)
7. The indentation of pressurized elastic shells: From polymeric capsules to yeast cells - University of Oxford, [https://ora.ox.ac.uk/objects/uuid:92dfe63b-53e8-44f3-a9c5-54b7ee0b4fa8/files/m4a1c44d66cce30eb85125c0842129a04](https://www.google.com/url?sa=E&q=https%3A%2F%2Fora.ox.ac.uk%2Fobjects%2Fuuid%3A92dfe63b-53e8-44f3-a9c5-54b7ee0b4fa8%2Ffiles%2Fm4a1c44d66cce30eb85125c0842129a04)
8. Spherical pressure vessels - Engineering Mechanics - University of Nebraska–Lincoln, [https://emweb.unl.edu/negahban/em325/18-pressure-vessels/pressure%20vessels.htm](https://www.google.com/url?sa=E&q=https%3A%2F%2Femweb.unl.edu%2Fnegahban%2Fem325%2F18-pressure-vessels%2Fpressure%2520vessels.htm)
9. [2111.09710] Compression of a pressurized spherical shell by a spherical or flat probe - arXiv, [https://arxiv.org/abs/2111.09710](https://www.google.com/url?sa=E&q=https%3A%2F%2Farxiv.org%2Fabs%2F2111.09710)
10. Mechanical Implications of Cellular Viscoelasticity, Cortex Polarity, Superelasticity, and Cell-Cell Junctions in Curved Tissues | bioRxiv, [https://www.biorxiv.org/content/10.1101/2024.08.01.606202v1.full-text](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.biorxiv.org%2Fcontent%2F10.1101%2F2024.08.01.606202v1.full-text)
11. Theca cell mechanics and tissue pressure regulate mammalian ovarian folliculogenesis, [https://www.biorxiv.org/content/10.1101/2024.05.06.592641v1.full-text](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.biorxiv.org%2Fcontent%2F10.1101%2F2024.05.06.592641v1.full-text)
12. Localization of deformation in thin shells under indentation - ResearchGate, [https://www.researchgate.net/publication/255773450_Localization_of_deformation_in_thin_shells_under_indentation](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F255773450_Localization_of_deformation_in_thin_shells_under_indentation)
13. The effect of contact conditions and material properties on plastic yield inception in a spherical shell compressed by a rigid flat - ResearchGate, [https://www.researchgate.net/publication/251731867_The_effect_of_contact_conditions_and_material_properties_on_plastic_yield_inception_in_a_spherical_shell_compressed_by_a_rigid_flat](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F251731867_The_effect_of_contact_conditions_and_material_properties_on_plastic_yield_inception_in_a_spherical_shell_compressed_by_a_rigid_flat)
14. Wrinkling–dewrinkling transitions in stretched soft spherical shells | Request PDF, [https://www.researchgate.net/publication/380251684_Wrinkling-dewrinkling_transitions_in_stretched_soft_spherical_shells](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F380251684_Wrinkling-dewrinkling_transitions_in_stretched_soft_spherical_shells)
15. Nanoscale Mapping of the Elasticity of Microbial Cells by Atomic Force Microscopy | Request PDF - ResearchGate, [https://www.researchgate.net/publication/228700486_Nanoscale_Mapping_of_the_Elasticity_of_Microbial_Cells_by_Atomic_Force_Microscopy](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F228700486_Nanoscale_Mapping_of_the_Elasticity_of_Microbial_Cells_by_Atomic_Force_Microscopy)
16. SrAl2O4:Eu,Dy mechanoluminescent flexible film for impact sensors - ResearchGate, [https://www.researchgate.net/publication/343197050_SrAl2O4EuDy_mechanoluminescent_flexible_film_for_impact_sensors](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F343197050_SrAl2O4EuDy_mechanoluminescent_flexible_film_for_impact_sensors)

Citadas no relatório

16

Não citadas

35