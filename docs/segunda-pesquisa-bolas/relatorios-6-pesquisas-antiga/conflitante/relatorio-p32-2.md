Mecânica de Deformação e Indentação de Cascas Esféricas Pressurizadas: Modelos Teóricos, Geometria de Contato e Regimes de Pressão

A resposta mecânica de cascas esféricas delgadas pressurizadas submetidas a forças concentradas ou distribuídas representa um problema fundamental na mecânica dos sólidos e na biomecânica de sistemas celulares e teciduais [cite: 1, 2]. O comportamento de tais estruturas é governado por uma complexa interação entre a rigidez à flexão da parede, a rigidez à extensão da membrana e a tensão pré-existente gerada pela pressão interna de inflamento [cite: 2, 3, 4]. A caracterização precisa dos parâmetros de contato, das distribuições de pressão e dos regimes de rigidez exige a distinção rigorosa entre os modos de compressão por placas planas e a indentação por sondas esféricas de raio finito ou pontuais [cite: 1, 3, 5].

Introdução e Estado Tensional de Cascas Esféricas Pressurizadas

Em uma casca esférica delgada e homogênea de raio undeformado $R$ e espessura de parede $h$, sob ação de uma pressão interna uniforme $p$, o estado tensional de membrana pré-indentação é isotrópico ao longo do plano da parede [cite: 3, 4, 6]. As tensões principais de membrana ($\sigma_{\theta\theta}$ e $\sigma_{\phi\phi}$) são equivalentes e relacionadas à geometria da casca e à pressão interna de acordo com a Lei de Laplace [cite: 4, 6, 7]:

$$\sigma_{\theta\theta} = \sigma_{\phi\phi} = \sigma_\infty = \frac{p R}{2 h}$$

A rigidez à flexão da parede da casca $B$ e a rigidez à extensão de membrana $K$ são definidas, em termos do Módulo de Young $E$ e do Coeficiente de Poisson $\nu$ do material, como [cite: 2, 5]:

$$B = \frac{E h^3}{12(1-\nu^2)}$$

$$K = \frac{E h}{1-\nu^2}$$

A introdução do equilíbrio de forças normais e de momento em cascas delgadas permite definir um comprimento característico de flexão $\ell_b$, no qual os efeitos de flexão se acoplam aos efeitos de estiramento [cite: 2, 3]:

$$\ell_b = \left( \frac{B R^2}{E h} \right)^{1/4} = \left( \frac{h^2 R^2}{12(1-\nu^2)} \right)^{1/4}$$

A resposta elástica da casca submetida a deformações locais depende criticamente de um parâmetro de pressão adimensional, $\tau$, que mensura a magnitude da tensão prévia de inflamento em relação às forças de flexão [cite: 2, 3, 8]:

$$\tau = \frac{p R^2}{4 \sqrt{12(1-\nu^2)} B} = \frac{p R^2}{2 E h^2 \sqrt{\frac{1}{3}(1-\nu^2)}}$$

Quando $\tau \ll 1$, a resposta da casca é dominada pela resistência à flexão do material [cite: 2, 3]. Por outro lado, quando $\tau \gg 1$, a casca encontra-se no regime fortemente pressurizado, onde as tensões de membrana geradas pela pressão interna ditam a rigidez aparente da estrutura [cite: 2, 3].

Compressão por Placa Plana (Aplanamento) em Cascas Esféricas

A compressão de uma casca esférica elástica pressurizada por duas placas planas paralelas rígidas ou por uma única placa rígida (aplanamento) induz uma deformação axissimétrica composta por duas regiões distintas: uma região central plana de contato e uma região livre não contatada [cite: 5, 9].

O modelo analítico não linear desenvolvido por Updike e Kalnins descreve o estado de deformação finita e rotação de uma casca esférica pressurizada em contato com uma placa rígida [cite: 5]. O raio da área circular de contato aplanada é expresso parametricamente em função do ângulo de contorno $\alpha$ pela relação geométrica $a = R \sin\alpha$ [cite: 5]. A casca é subdividida na interface do círculo de coordenada $r = a$ [cite: 5]. Para satisfazer a condição de deformação plana e contato contínuo na região central ($0 \le \phi \le \phi_0$), o deslocamento vertical $w$ e o ângulo de rotação da meridiana $\beta$ impõem restrições de curvatura restrita [cite: 5]. O esforço cortante transversal $Q$ e o resultado do estresse vertical $V$ na região de contato são dados em termos de funções de Bessel de primeira espécie $J_0$ e $J_1$ [cite: 5]:

$$V = C_4 J_1(k_1 \phi_0)$$

$$Q = C y$$

onde $C_4$ é uma constante de integração determinada pelo acoplamento das soluções de borda entre a região contatada e a região livre, e $k_1$ é o parâmetro adimensional derivado das equações de Reissner [cite: 5]. A distribuição da pressão de contato $q(r)$ exercida entre a placa plana rígida e a casca esférica na zona aplanada é descrita por [cite: 5]:

$$q(r) = p + P_c(r) = p - \frac{C_4 A_1}{R} J_0\left(k_1 \frac{r}{R}\right)$$

Esta distribuição de pressão é formalmente idêntica à solução obtida por Essenburg para placas circulares planas pressurizadas suportadas por superfícies rígidas [cite: 5]. Próximo ao limite do bordo de aplanamento ($r \to a$), ocorrem picos de momentos fletor e forças cortantes transversais $Q$ necessários para dobrar a meridiana da casca [cite: 5]. À medida que a área aplanada aumenta (para ângulos de contato $\alpha \ge 10^\circ$), o efeito das forças de flexão diminui exponencialmente em direção ao centro do contato ($r = 0$) [cite: 5]. No centro da zona aplanada, $P_c(r) \to 0$, o que implica que a pressão exercida contra a placa iguala-se exatamente à pressão interna do fluido, $q(0) \approx p$ [cite: 5]. Esta propriedade mecânica constitui o fundamento teórico do funcionamento dos tonômetros de aplanamento do tipo Mackay-Marg, em que sensores localizados no centro da placa medem diretamente a pressão interna sem interferência da rigidez de flexão da parede [cite: 5].

A força total de compressão $F$ transmitida através da região de contato pela placa plana é proporcional à força cortante de borda $Q_0$, dada por $F = 2 \pi a Q_0$ [cite: 5]. Sob compressão contínua por placa plana, a resposta força-deslocamento evolui através de diferentes etapas mecânicas [cite: 9, 10]. Inicialmente, em um regime pré-flambagem linear ou suave para pequenos deslocamentos relativos, a área de contato cresce continuamente e a força aumenta proporcionalmente à rigidez de membrana [cite: 9]. Para deslocamentos maiores em cascas delgadas não pressurizadas ou de baixa pressão, a curvatura sob o ponto de carga inverte-se, levando a uma instabilidade de _snap-through_ axissimétrico [cite: 9, 10]. Em cascas fortemente pressurizadas, contudo, a pressão interna suprime o colapso imediato, exigindo forças substancialmente mais elevadas para reverter a curvatura [cite: 1, 9]. Se a compressão por placa prosseguir além dos limites críticos de deslocamento, a simetria axissimétrica é quebrada, resultando em um modo de pós-flambagem caracterizado por ondas perimetrais e dobras poligonais [cite: 9, 11].

Indentação de Cascas Esféricas Pressurizadas por Sonda Esférica e Força Pontual

A indentação exercida por um indenter esférico de raio de curvatura $R_p$ ou por uma ponta pontual impõe um estado local de deformação [cite: 1, 2, 3]. A modelagem teórica desenvolvida por Vella et al. e estendida por Couturier et al. estabelece as equações que regem a resposta força-deslocamento ($F$ vs. $w_0$, onde $w_0$ representa a profundidade de indentação no polo) [cite: 1, 2, 3].

Para indentações no regime de pequena profundidade ($w_0 \ll h$), a resposta da casca é governada pelas equações linearizadas de placas delgadas modificadas pela curvatura esférica e pela tensão prévia de inflamento [cite: 2, 3]. A solução analítica expressa o deslocamento $w(r)$ em função da função de Bessel modificada de segunda espécie de ordem zero, $K_0(x)$ [cite: 2, 3]:

$$w(r) = - \frac{2 w_0}{\log(\lambda_- / \lambda_+)} \left[ K_0(\lambda_+^{1/2} r / \ell_b) - K_0(\lambda_-^{1/2} r / \ell_b) \right]$$

onde $\lambda_\pm = \tau \pm \sqrt{\tau^2 - 1}$ [cite: 2, 3]. A integração das forças normais fornece a relação de rigidez elástica de pequena deformação, $F = k_1 w_0$, na qual a rigidez $k_1$ é expressa por [cite: 2, 3]:

$$k_1 = \frac{4 \pi B}{\ell_b^2} \sqrt{\tau^2 - 1}$$

A análise desta equação revela dois limites assintóticos estruturais. No limite não-pressurizado ($\tau \to 1$ ou $p \to 0$), recobre-se a solução clássica de Reissner para uma casca esférica pura sob força pontual [cite: 2, 3, 12]:

$$k_1 \approx \frac{8 B}{\ell_b^2} = \frac{4 E h^2}{\sqrt{3(1-\nu^2)} R}$$

Neste regime, a rigidez escala quadraticamente com a espessura $h^2$ e inversamente com o raio da esfera $R$, demonstrando independência em relação à pressão [cite: 2, 3]. Por outro lado, no limite fortemente pressurizado ($\tau \gg 1$), a rigidez $k_1$ passa a ser dominada estritamente pela tensão de membrana produzida pelo inflamento interno [cite: 2, 3]:

$$k_1 \approx \frac{4 \pi B \tau}{\ell_b^2} = \pi p R$$

A rigidez aparente torna-se linearmente dependente da pressão interna $p$ e do raio $R$, sendo independente da espessura $h$ ou do Módulo de Young $E$ do material da parede [cite: 2, 3].

Quando a profundidade de indentação ultrapassa significativamente a espessura da parede ($w_0 \gg h$), no regime de grande indentação, os efeitos de flexão concentram-se em uma estreita crista de transição, e a energia de deformação do sistema passa a ser dominada pelo estiramento de membrana e pelo trabalho mecânico de variação de volume contra a pressão interna [cite: 2, 3, 13]. A geometria do contato assume a forma de um _dimple_ geométrico isometricamente invertido de raio $r_d$, dado pela relação de Pogorelov $r_d \approx \sqrt{w_0 R}$ [cite: 2, 13]. Para $r \le r_d$, a parede da casca é invertida reflexivamente, ao passo que para $r > r_d$, a casca permanece praticamente não deformada [cite: 2]. No regime altamente pressurizado ($\tau \gg 1$), negligenciando os termos de flexão de quarta ordem nas equações de estresse de Airy, a relação força-deslocamento recupera a linearidade com uma constante de rigidez $k_2$ modificada [cite: 2, 3]:

$$F = k_2 w_0 \quad \text{onde} \quad k_2 = 2 \pi p R$$

A rigidez em grande indentação $k_2$ é exatamente duas vezes maior do que a rigidez teórica obtida no regime de pequenas deflexões para forças pontuais ($k_1 = \pi p R$) [cite: 2, 3]. Esta transição ocorre devido ao rearranjo da zona de tração azimutal e ao aumento do volume do _dimple_ invertido sob a ação da pressão exercida [cite: 2, 3].

Quando a indentação é realizada por uma sonda esférica com raio de curvatura finito $R_p$ em vez de uma ponta pontual, a área de contato deixa de ser pontual e expande-se com o deslocamento [cite: 1, 13, 14]. Couturier et al. demonstraram que a transição entre o regime de Pogorelov (dominado por estiramento/flexão de casca) e o regime de Hertz (dominado pela deformação de contato local) depende do raio da sonda $R_p$ em relação ao comprimento característico de estiramento $\ell_p = \sqrt{E h / p}$ [cite: 1, 14, 15]. Sondas pequenas ($R_p \ll \ell_b$) comportam-se como forças pontuais, aplicando-se as equações de Reissner e Vella [cite: 2, 3]. Já para sondas intermediárias e grandes ($R_p \ge \ell_b$), o contato expande o raio de contato $a_c$, desenvolvendo um regime Hertziano modificado no qual a deformação local de achatamento sob o indenter soma-se ao deslocamento global da casca [cite: 1, 13, 14].

Flambagem, Involução e Barreiras Energéticas sob Pressão Externa e Indentação

Quando uma casca esférica pressurizada é submetida a uma pressão externa uniforme concorrente $p_{ext}$ (ou quando sofre depleção de pressão interna), a força de indentação pontual $F$ pode atuar como um gatilho mecânico para superar a barreira de energia de flambagem [cite: 16, 17]. A estabilidade de cascas esféricas é caracterizada pelo número de Föppl-von Kármán adimensional, $\gamma$, definido como a razão entre a rigidez à extensão de membrana e a rigidez à flexão [cite: 17]:

$$\gamma = \frac{E h R^2}{B} = 12(1-\nu^2) \frac{R^2}{h^2}$$

A pressão crítica clássica de flambagem uniforme de Zoelly para uma casca esférica perfeita submetida à pressão externa é expressa por [cite: 16, 17]:

$$p_{cl} = \frac{2 E}{\sqrt{3(1-\nu^2)}} \left( \frac{h}{R} \right)^2$$

Para pressões externas inferiores à pressão crítica ($p < p_{cl}$), a casca esférica encontra-se em um estado metaestável [cite: 16, 17]. A aplicação de uma força de indentação pontual $F$ faz o sistema percorrer um caminho de energia potencial que atinge um topo de barreira $E_{barrier}$ [cite: 16, 17]. A formulação de cascas rasas de Knoche e Kierfeld para a energia da barreira em função do nível de pré-compressão adimensional $p^* = p / p_{cl}$ estabelece que [cite: 17]:

$$E_{barrier}(p^*) \approx C \cdot B \left( 1 - p^* \right)^{3/2}$$

onde $C$ é uma constante numérica dependente da geometria da deformação [cite: 17]. Ao atingir o deslocamento crítico da barreira $w_{barrier}$, a força necessária para prosseguir a indentação decresce ($dF/dw_0 < 0$), e a casca entra em um regime de _snap-through_ dinâmico espontâneo, colapsando para uma configuração de inversão polada mesmo se a força externa for removida [cite: 9, 17].

Modelos para Geometrias Não-Esféricas: Elipsoides e Cilindros

De modo a atender o requisito de isolamento estrito de geometrias, os modelos teóricos e comportamentos experimentais descritos para cascas elipsoidais e cilíndricas são consolidados de forma completamente separada nesta seção dedicada [cite: 1, 18].

Cascas Elipsoidais Pressurizadas sob Indentação

Ao contrário de uma casca esférica, que possui curvatura constante $1/R$ em todos os pontos, um elipsoide de revolução possui curvaturas principais locais distintas ($\kappa_1 = 1/R_1$ e $\kappa_2 = 1/R_2$) que variam com a latitude [cite: 18, 19]. Estudos teóricos e experimentais conduzidos por Lazarus et al. e Vella et al. demonstraram que a resposta de pequena indentação de uma casca elipsoidal pressurizada em um ponto arbitrário de sua superfície é localmente equivalente à de uma casca esférica cujo raio é dado pelo raio de curvatura gaussiano local $R_{loc}$ [cite: 1, 18, 19]:

$$R_{loc} = \frac{1}{\sqrt{K}} = \sqrt{R_1 R_2}$$

onde $K = \kappa_1 \kappa_2$ é a curvatura gaussiana local [cite: 18, 19]. Para um elipsoide fortemente pressurizado submetido a uma força de indentação pontual $F$, a rigidez de pequena indentação $k_{1,elips}$ generaliza a equação de Vella assumindo a forma [cite: 18, 19]:

$$k_{1,elips} \approx \pi p R_{loc} = \pi p \sqrt{R_1 R_2}$$

Para esferoides ortotrópicos e heterogêneos, a rigidez de indentação na região equatorial sob pressões elevadas é governada pelo raio de curvatura distensiva ($R_d$), proposto por Zhao et al. [cite: 18]. Neste regime, a curvatura meridional local $R_m$ e a curvatura latitudinal $R_l$ combinam-se com as constantes de acoplamento elástico da parede, resultando em uma convergência assintótica onde a resposta do esferoide se aproxima da de uma esfera equivalente de raio $R_d$ submetida à mesma pressão [cite: 18].

Cascas Cilíndricas Pressurizadas sob Indentação

As cascas cilíndricas delgadas possuem curvatura principal nula ao longo do eixo axial ($\kappa_x = 0$) e curvatura constante ao longo do plano perimetral ($\kappa_\theta = 1/R$) [cite: 18, 20, 21]. Esta topologia de curvatura simples acarreta diferenças fundamentais em relação às cascas esféricas [cite: 18, 20, 22]. Sob pressão interna $p$, o estado tensional prévio de uma casca cilíndrica é inerentemente anisotrópico, sendo dado por $\sigma_{\theta\theta} = \frac{p R}{h}$ (tensão perimetral ou _hoop stress_) e $\sigma_{xx} = \frac{p R}{2 h}$ (tensão axial) [cite: 18, 20, 23]. A tensão perimetral é o dobro da tensão longitudinal, gerando uma resposta mecânica direcionalmente assimétrica quando a casca é submetida à indentação local [cite: 20, 23].

A presença de descontinuidades, fendas ou cargas de indentação local em cascas cilíndricas pressurizadas gera amplificações de tensão descritas pela teoria de cascas delgadas de Folias [cite: 20, 23]. O fator de abulamento $M$ (_bulging factor_) para fendas axiais expressa a intensidade de tensão como $K_I = M \sigma_{\theta\theta} \sqrt{\pi a_c}$, onde $M = \sqrt{1 + 0,59 \lambda^2}$ e $\lambda = \left[ 12(1-\nu^2) \right]^{1/4} \frac{a_c}{\sqrt{R h}}$ representa o parâmetro de curvatura cilíndrica para uma fenda de comprimento $2 a_c$ [cite: 23]. Quando submetida a uma força de indentação radial $F$, a casca cilíndrica pressurizada não desenvolve a rigidez esférica isotrópica $\pi p R$ [cite: 18, 22]. Em razão da ausência de curvatura axial, a deformação estende-se ao longo do comprimento do cilindro, criando uma faixa de flexão genicular [cite: 18, 22].

Síntese dos Regimes Mecânicos e Relações Governamentais

A tabela a seguir sintetiza e compara as equações governantes, os parâmetros de contato, as constantes de rigidez e os regimes de indentação para cascas pressurizadas de diferentes geometrias [cite: 1, 2, 5, 18, 19].

|Geometria da Casca|Tipo de Indenter / Indentador|Regime de Indentação|Parâmetro Geométrico ou Adimensional Relevante|Relação Força-Deslocamento ou Rigidez ($k$)|Características da Pressão e Geometria de Contato|
|---|---|---|---|---|---|
|**Esférica**|Placa Plana (Aplanamento)|Pequena a Moderada Deformação|$a = R \sin\alpha$ (Raio de contato) [cite: 5]|$F = 2 \pi a Q_0$ [cite: 5]|Perfil $q(r) = p + P_c(r)$. Tensão de flexão concentra-se no bordo $r=a$; no centro ($r=0$), $q(0) \approx p$ [cite: 5].|
|**Esférica**|Pontual / Sonda Pequena ($R_p \ll \ell_b$)|Baixa Pressão / Baixa Indentação ($\tau \approx 1, w_0 \ll h$)|$\ell_b = \left( \frac{B R^2}{E h} \right)^{1/4}$ [cite: 2, 3]|$k_1 = \frac{8 B}{\ell_b^2} = \frac{4 E h^2}{\sqrt{3(1-\nu^2)} R}$ [cite: 2, 3]|Contato pontual. Resposta governada exclusivamente pela rigidez à flexão da parede ($B$), independente da pressão $p$ [cite: 2, 3].|
|**Esférica**|Pontual / Sonda Pequena ($R_p \ll \ell_b$)|Alta Pressão / Pequena Indentação ($\tau \gg 1, w_0 \ll h$)|$\tau = \frac{p R^2}{4 \sqrt{12(1-\nu^2)} B}$ [cite: 2, 3]|$k_1 = \pi p R$ [cite: 2, 3]|A rigidez cresce linearmente com a pressão interna $p$ e o raio $R$, sendo independente de $E$ e $h$ [cite: 2, 3].|
|**Esférica**|Pontual / Sonda Pequena|Alta Pressão / Grande Indentação ($\tau \gg 1, w_0 \gg h$)|$r_d \approx \sqrt{w_0 R}$ (Raio do _dimple_) [cite: 2, 13]|$k_2 = 2 \pi p R$ [cite: 2, 3]|Inversão reflexiva de Pogorelov. A rigidez do sistema dobra em relação ao regime de pequena deformação [cite: 2, 3, 13].|
|**Esférica**|Externa Compressiva + Pontual|Flambagem por _Snap-Through_|$p^* = p / p_{cl}, \gamma = \frac{E h R^2}{B}$ [cite: 17]|$E_{barrier} \approx C \cdot B (1 - p^*)^{3/2}$ [cite: 17]|A força exercida pela sonda atinge um pico crítico, levando à inversão espontânea e perda de simetria [cite: 9, 17].|
|**Elipsoidal**|Sonda Esférica / Pontual|Alta Pressão / Pequena Indentação|$R_{loc} = \sqrt{R_1 R_2} = \frac{1}{\sqrt{K}}$ [cite: 18, 19]|$k_{1,elips} \approx \pi p R_{loc}$ [cite: 18, 19]|Resposta equivalente à de uma esfera de raio $R_{loc}$ calculada a partir da curvatura gaussiana local [cite: 18, 19].|
|**Esferoidal**|Sonda no Equador|Alta Pressão / Ortotrópico|$R_d$ (Raio de Curvatura Distensiva) [cite: 18]|$k_{eq} \to f(p, R_d)$ [cite: 18]|Convergência assintótica em altas pressões ditada pelo raio de curvatura distensiva $R_d$ [cite: 18].|
|**Cilíndrica**|Indenter Radial / Pontual|Alta Pressão / Estiramento Anisotrópico|$\sigma_{\theta\theta} = 2 \sigma_{xx} = \frac{p R}{h}$ [cite: 20, 23]|Rigidez não-linear estendida axialmente [cite: 18, 22]|Resposta anisotrópica. O campo de deslocamentos propaga-se ao longo da calha axial sem simetria dupla [cite: 18, 20].|

Conclusões e Aplicações Práticas

A compreensão dos regimes de compressão e indentação em cascas esféricas pressurizadas permite extrair propriedades mecânicas intrínsecas e estados operacionais em diversas disciplinas da ciência e da engenharia [cite: 1, 2, 5, 14]. Em tonometria e diagnóstico biomédico, a compressão por placa plana garante que a pressão medida no centro da zona aplanada represente diretamente a pressão intraocular, uma vez que as tensões fletoras periféricas são isoladas na borda do contato [cite: 5]. Em biomecânica celular e microscopia de força atômica (AFM), a aplicação dos limites teóricos estabelecidos para cascas pressurizadas permite quantificar separadamente o módulo elástico $E$ da parede celular (em regimes de pequena deformação dominados por flexão) e a pressão de turgor interna $p$ (em regimes de grande indentação dominados por tensão de membrana) em sistemas biológicos como leveduras, microcápsulas e tecidos vegetais [cite: 1, 15, 24]. Por fim, na engenharia de estruturas e materiais celulares, o controle do parâmetro adimensional de pressão $\tau$ e do número de Föppl-von Kármán $\gamma$ possibilita prever a estabilidade contra o colapso e otimizar a resistência ao impacto local de invólucros pressurizados [cite: 2, 16, 17, 25].

---

1. Compression of a pressurized spherical shell by a spherical or flat probe | Request PDF - ResearchGate, [https://www.researchgate.net/publication/358588933_Compression_of_a_pressurized_spherical_shell_by_a_spherical_or_flat_probe](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F358588933_Compression_of_a_pressurized_spherical_shell_by_a_spherical_or_flat_probe)
2. The indentation of pressurized elastic shells: From polymeric capsules to yeast cells - University of Oxford, [https://ora.ox.ac.uk/objects/uuid:92dfe63b-53e8-44f3-a9c5-54b7ee0b4fa8/files/m4a1c44d66cce30eb85125c0842129a04](https://www.google.com/url?sa=E&q=https%3A%2F%2Fora.ox.ac.uk%2Fobjects%2Fuuid%3A92dfe63b-53e8-44f3-a9c5-54b7ee0b4fa8%2Ffiles%2Fm4a1c44d66cce30eb85125c0842129a04)
3. The indentation of pressurized elastic shells: from polymeric capsules to yeast cells - PMC, [https://pmc.ncbi.nlm.nih.gov/articles/PMC3262421/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpmc.ncbi.nlm.nih.gov%2Farticles%2FPMC3262421%2F)
4. Regimes of wrinkling in pressurized elastic shells - Royal Society Publishing, [https://royalsocietypublishing.org/rsta/article/375/2093/20160330/115312/Regimes-of-wrinkling-in-pressurized-elastic](https://www.google.com/url?sa=E&q=https%3A%2F%2Froyalsocietypublishing.org%2Frsta%2Farticle%2F375%2F2093%2F20160330%2F115312%2FRegimes-of-wrinkling-in-pressurized-elastic)
5. Contact Pressure Between an Elastic Spherical Shell and a Rigid Plate - ASME Digital Collection, [https://asmedigitalcollection.asme.org/appliedmechanics/article-pdf/39/4/1110/5452680/1110_1.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fasmedigitalcollection.asme.org%2Fappliedmechanics%2Farticle-pdf%2F39%2F4%2F1110%2F5452680%2F1110_1.pdf)
6. The Optic Nerve Head as a Biomechanical Structure: Initial Finite Element Modeling | IOVS, [https://iovs.arvojournals.org/article.aspx?articleid=2123538](https://www.google.com/url?sa=E&q=https%3A%2F%2Fiovs.arvojournals.org%2Farticle.aspx%3Farticleid%3D2123538)
7. (PDF) Theoretical solution of stress analysis for spherical shell with oblique opening reinforced by cylindrical coaming under external pressure - ResearchGate, [https://www.researchgate.net/publication/386238782_Theoretical_solution_of_stress_analysis_for_spherical_shell_with_oblique_opening_reinforced_by_cylindrical_coaming_under_external_pressure](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F386238782_Theoretical_solution_of_stress_analysis_for_spherical_shell_with_oblique_opening_reinforced_by_cylindrical_coaming_under_external_pressure)
8. Report Number 11/32 Wrinkling of pressurized elastic shells by Dominic Vella, Amin Ajdari, Ashkan Vaziri and Arezki Boudaoud, [https://ora.ox.ac.uk/objects/uuid:f43d9bef-0b53-485b-9608-d647260875bf/files/m8c584e78d954fea30319e98d572cfd37](https://www.google.com/url?sa=E&q=https%3A%2F%2Fora.ox.ac.uk%2Fobjects%2Fuuid%3Af43d9bef-0b53-485b-9608-d647260875bf%2Ffiles%2Fm8c584e78d954fea30319e98d572cfd37)
9. Static and dynamic snap-through behaviour of an elastic spherical shell - ResearchGate, [https://www.researchgate.net/publication/256443829_Static_and_dynamic_snap-through_behaviour_of_an_elastic_spherical_shell](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F256443829_Static_and_dynamic_snap-through_behaviour_of_an_elastic_spherical_shell)
10. Snap and Jump: How Elastic Shells Pop Out - arXiv, [https://arxiv.org/html/2410.08525v1](https://www.google.com/url?sa=E&q=https%3A%2F%2Farxiv.org%2Fhtml%2F2410.08525v1)
11. Primary and secondary buckling of an externally pressurized spherical shell, [https://shellbuckling.com/presentations/softShellsMembranes/pages/page_51.html](https://www.google.com/url?sa=E&q=https%3A%2F%2Fshellbuckling.com%2Fpresentations%2FsoftShellsMembranes%2Fpages%2Fpage_51.html)
12. Indentation of Ellipsoidal and Cylindrical Elastic Shells | Phys. Rev. Lett. - APS Journals, [https://link.aps.org/doi/10.1103/PhysRevLett.109.144302](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fdoi%2F10.1103%2FPhysRevLett.109.144302)
13. Mechanics of Poking a Cyst | Phys. Rev. Lett. - APS Journals, [https://link.aps.org/doi/10.1103/PhysRevLett.134.228402](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fdoi%2F10.1103%2FPhysRevLett.134.228402)
14. [2111.09710] Compression of a pressurized spherical shell by a spherical or flat probe - arXiv, [https://arxiv.org/abs/2111.09710](https://www.google.com/url?sa=E&q=https%3A%2F%2Farxiv.org%2Fabs%2F2111.09710)
15. Surface mechanics and compressive stress impact mammalian follicle development - PMC, [https://pmc.ncbi.nlm.nih.gov/articles/PMC12579258/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpmc.ncbi.nlm.nih.gov%2Farticles%2FPMC12579258%2F)
16. Buckling of thermally fluctuating spherical shells: Parameter renormalization and thermally activated barrier crossing - ResearchGate, [https://www.researchgate.net/publication/324958271_Buckling_of_thermally_fluctuating_spherical_shells_Parameter_renormalization_and_thermally_activated_barrier_crossing](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F324958271_Buckling_of_thermally_fluctuating_spherical_shells_Parameter_renormalization_and_thermally_activated_barrier_crossing)
17. Shallow shell theory of the buckling energy barrier: From the Pogorelov state to softening and imperfection sensitivity close to the buckling pressure | Phys. Rev. E - APS Journals, [https://link.aps.org/doi/10.1103/PhysRevE.99.022803](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fdoi%2F10.1103%2FPhysRevE.99.022803)
18. Geometric mapping from rectilinear material orthotropy to isotropy: Insights into plates and shells | Phys. Rev. E - APS Journals, [https://link.aps.org/doi/10.1103/PhysRevE.108.065003](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fdoi%2F10.1103%2FPhysRevE.108.065003)
19. Geometry-Induced Rigidity in Nonspherical Pressurized Elastic Shells | Phys. Rev. Lett., [https://link.aps.org/doi/10.1103/PhysRevLett.109.144301](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fdoi%2F10.1103%2FPhysRevLett.109.144301)
20. Fracture Mechanics of Thin Plates and Shells Under Combined Membrane, Bending and Twisting Loads1 - CDN, [https://cpb-us-w2.wpmucdn.com/sites.coecis.cornell.edu/dist/e/5/files/2015/12/Zehnder_Applied_Mechanics_Review_Corrected-1r7cosy.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fcpb-us-w2.wpmucdn.com%2Fsites.coecis.cornell.edu%2Fdist%2Fe%2F5%2Ffiles%2F2015%2F12%2FZehnder_Applied_Mechanics_Review_Corrected-1r7cosy.pdf)
21. Axisymmetric Contact Problems for Composite Pressure Vessels - MDPI, [https://www.mdpi.com/2504-477X/6/5/143](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mdpi.com%2F2504-477X%2F6%2F5%2F143)
22. Analytical Models for Measuring the Mechanical Properties of Yeast - MDPI, [https://www.mdpi.com/2073-4409/12/15/1946](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mdpi.com%2F2073-4409%2F12%2F15%2F1946)
23. Advances in Fracture Research, [https://api.pageplace.de/preview/DT0400.9781483294063_A25801857/preview-9781483294063_A25801857.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fapi.pageplace.de%2Fpreview%2FDT0400.9781483294063_A25801857%2Fpreview-9781483294063_A25801857.pdf)
24. Nanomechanical characterization of pressurized elastic fluid nanovesicles using indentation analysis | Request PDF - ResearchGate, [https://www.researchgate.net/publication/337435991_Nanomechanical_characterization_of_pressurized_elastic_fluid_nanovesicles_using_indentation_analysis](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F337435991_Nanomechanical_characterization_of_pressurized_elastic_fluid_nanovesicles_using_indentation_analysis)
25. Plant-inspired programmable stiffness in pressurized cellular solids - ScienceDirect - DOI, [https://doi.org/10.1016/j.ijmecsci.2026.112071](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1016%2Fj.ijmecsci.2026.112071)

Citadas no relatório

25

Não citadas