Caracterização Físico-Mecânica e Reológica de Esferas Esportivas: Análise Estrutural, Paramétrica e Viscoelástica em Sistemas Ocos, Multicamadas e Elastoméricos

Fundamentação Reológica e Continuum Mecânico das Esferas Esportivas

A caracterização do comportamento mecânico de esferas esportivas exige uma abordagem fundamentada na mecânica dos meios contínuos, com foco na resposta visco-hiperelástica sob altas taxas de deformação [cite: 1, 2, 3]. Diferente de sólidos elásticos lineares que obedecem rigorosamente à lei de Hooke, os materiais constituintes de bolas esportivas — variando de elastômeros vulcanizados a espumas poliméricas e termoplásticos — exibem forte dependência do tempo, da taxa de deformação ($\dot{\varepsilon}$) e da amplitude de tensão [cite: 1, 2, 4].

Em regimes de dinâmica rápida de impacto, a resposta elástica é frequentemente descrita pelo módulo de armazenamento complexo ($E'$ ou $G'$), enquanto os mecanismos dissipativos de energia interna são quantificados pelo módulo de perda ($E''$ ou $G''$) [cite: 5]. A razão entre esses dois parâmetros define a tangente de perda viscoelástica, expressa como:

$$\tan \delta = \frac{E''}{E'} = \eta$$

onde $\eta$ representa o fator de perda por amortecimento (_loss factor_) [cite: 5]. Em análises harmônicas ou transitórias, este parâmetro governa a dissipação de energia cinética durante a fase de compressão e a subseqüente restituição elástica [cite: 5, 6].

Para acomodar as grandes deformações finitas observadas durante o impacto (frequentemente superiores a $50\%$ de deformação unitária), a resposta constitutiva elástica não-linear dos núcleos elastoméricos é modelada por funções de densidade de energia de deformação ($W$) [cite: 2, 7, 8]. O modelo hiperelástico de Mooney-Rivlin para materiais quase-incompressíveis é expressado por:

$$W = C_{10}(I_1 - 3) + C_{01}(I_2 - 3) + \frac{1}{D_1}(J - 1)^2$$

onde $C_{10}$ e $C_{01}$ são constantes do material, $I_1$ e $I_2$ são os primeiros invariantes do tensor de deformação de Cauchy-Green esquerdo, $J$ é o determinante do gradiente de deformação e $D_1$ reflete a compressibilidade volumétrica [cite: 3, 9]. Em elastômeros altamente não-lineares, a formulação de Ogden estende essa representação através de termos modais e expoentes de deformação principal ($\lambda_i$):

$$W = \sum_{i=1}^{N} \frac{\mu_i}{\alpha_i} \left( \lambda_1^{\alpha_i} + \lambda_2^{\alpha_i} + \lambda_3^{\alpha_i} - 3 \right)$$

onde $\mu_i$ e $\alpha_i$ são constantes empíricas do material calibradas experimentalmente [cite: 7, 8].

A dependência temporal viscoelástica é superposta à resposta hiperelástica através de uma série de Prony para o módulo de cisalhamento relaxado no tempo, $G(t)$:

$$G(t) = G_\infty + \sum_{j=1}^{N} G_j e^{-\beta_j t}$$

onde $G_\infty$ reflete o módulo no estado estacionário a longo prazo, $G_j$ representa as amplitudes relativas de rigidez e $\beta_j$ denota os parâmetros de taxa de decaimento inverso (ou tempos de relaxação $\tau_j = 1/\beta_j$) [cite: 8, 10, 11].

A incompressibilidade de sólidos elastoméricos é governada pela razão de Poisson ($\nu$), que para elastômeros puros aproxima-se do limite teórico de $0,50$ ($\nu \approx 0,490 - 0,4999$) [cite: 7, 12, 13]. No entanto, em espumas e cascas estruturais finas, $\nu$ decresce substancialmente, alterando radicalmente as relações entre o módulo de elasticidade ($E$), módulo de cisalhamento ($G$) e módulo volumétrico ($K$):

$$E = 2G(1 + \nu) = 3K(1 - 2\nu)$$

Em corpos restritos e compostos multicamadas, variações sutis na razão de Poisson modificam substancialmente o módulo aparente ($E_a$), gerando um enrijecimento estrutural sob restrição lateral durante o impacto [cite: 12].

---

Bolas Ocas Pressurizadas e Despressurizadas: Tênis de Campo

Arquitetura Estrutural e Composição de Camadas

A bola de tênis padrão aprovada pela Federação Internacional de Tênis (ITF) consiste em uma estrutura bicamada oca formada por um núcleo de borracha vulcanizada pressurizado internamente — com ar ou gás nitrogênio mantido entre $1,8$ e $2,0\text{ atm}$ — revestido externamente por uma camada de tecido de feltro têxtil [cite: 1, 8, 14]. O diâmetro externo total varia de $63,8\text{ mm}$ a $65,0\text{ mm}$, enquanto a massa total da bola situa-se entre $57,0\text{ g}$ e $58,7\text{ g}$ [cite: 8, 14].

O núcleo de borracha oco possui diâmetro externo típico de $60,0\text{ mm}$ e massa de aproximadamente $42,75\text{ g}$, apresentando uma espessura de parede que varia de $3,0\text{ mm}$ a $4,0\text{ mm}$ [cite: 8]. O revestimento de feltro possui uma espessura nominal de $1,9\text{ mm}$ a $3,0\text{ mm}$ e uma massa individual de aproximadamente $15,94\text{ g}$ [cite: 1, 8]. A densidade superficial de massa da casca composta montada é mantida próxima de $\rho_{\text{area}} = 5,212\text{ kg/m}^2$ [cite: 14].

Propriedades Mecânicas do Núcleo Elastomérico e do Feltro Anisotrópico

O núcleo elastomérico é sintetizado predominantemente a partir de borracha natural (_Hevea brasiliensis_) mesclada com polibutadeno, preenchida com negro de fumo e agentes de vulcanização [cite: 12, 15]. A densidade volumétrica do composto vulcanizado situa-se na faixa de $1254\text{ kg/m}^3$ a $1500\text{ kg/m}^3$ [cite: 1, 4, 8]. Em testes quase-estáticos não-confinados, o módulo elástico estático ($E$) da borracha varia entre $0,336\text{ MPa}$ e $4,0\text{ MPa}$, dependendo do grau de vulcanização e da formulação [cite: 7, 12]. O módulo de cisalhamento inicial ($G$) reportado experimentalmente é de aproximadamente $2,39\text{ MPa}$ [cite: 4]. A razão de Poisson da borracha vulcanizada assume valores entre $0,490$ e $0,499$, confirmando o comportamento quase-incompressível do núcleo [cite: 4, 7, 8, 12].

Para simulação avançada de impactos de alta velocidade ($15\text{ m/s}$ a $50\text{ m/s}$), a resposta hiperelástica do núcleo de tênis é calibrada via modelo de Ogden de $3^{\text{a}}$ ordem [cite: 1, 8]. Os parâmetros empíricos calibrados e os coeficientes da série de Prony associados à relaxação de cisalhamento estão detalhados na tabela abaixo:

|Parâmetro Hiperelástico de Ogden|Valor|Parâmetro Viscoelástico da Série de Prony|Valor|
|---|---|---|---|
|$\mu_1$|$-0,01487\text{ MPa}$ [cite: 8]|$G_1$|$1,975 \times 10^{-4}\text{ MPa}$ [cite: 8]|
|$\mu_2$|$1,552\text{ MPa}$ [cite: 8]|$G_2$|$0,14491\text{ MPa}$ [cite: 8]|
|$\mu_3$|$2,149\text{ MPa}$ [cite: 8]|$G_3$|$2,02400\text{ MPa}$ [cite: 8]|
|$\alpha_1$|$-7,424$ [cite: 8]|$G_4$|$0,82093\text{ MPa}$ [cite: 8]|
|$\alpha_2$|$-1,664$ [cite: 8]|$\beta_1$|$25,675\text{ s}^{-1}$ [cite: 8]|
|$\alpha_3$|$3,280$ [cite: 8]|$\beta_2$|$259,57\text{ s}^{-1}$ [cite: 8]|
|Densidade ($\rho$)|$1254\text{ kg/m}^3$ [cite: 8]|$\beta_3$|$2624,2\text{ s}^{-1}$ [cite: 8]|
|Razão de Poisson ($\nu$)|$0,490$ [cite: 8]|$\beta_4$|$26531,0\text{ s}^{-1}$ [cite: 8]|

O revestimento têxtil é uma estrutura bifásica composta por uma base tecida (_woven backing_) de lã e náilon revestida por fibras ortogonais elevadas (_fuzz_) [cite: 1]. A densidade mássica do feltro montado é de aproximadamente $1040\text{ kg/m}^3$ [cite: 8]. O tecido exibe altíssima anisotropia mecânica: sob tração uniaxial, a rigidez e o módulo de Young variam em função da orientação das fibras têxteis relativas à costura em forma de haltere [cite: 1]. O módulo de Young atinge pico elástico máximo a $90^\circ$ (alinhado com as fibras estruturais de lã e náilon) e um mínimo local a $45^\circ$, atribuído ao escorregamento relativo dos fios de trama e urdume nos pontos de intersecção [cite: 1]. Para fins de modelagem computacional por elementos finitos, a camada resistente do tecido é simplificada para uma espessura equivalente de casca (_shell_) de $1,0\text{ mm}$ [cite: 1].

Resposta Dinâmica, Pressurização e Perda Viscoelástica

A mecânica de quique e deformação do tênis é fortemente dependente da taxa de deformação [cite: 1]. A taxas de impacto representativas de jogo ($20\text{ m/s}$ a $40\text{ m/s}$), as taxas de deformação na parede de borracha ultrapassam $1000\text{ s}^{-1}$, resultando em um enrijecimento dinâmico acentuado [cite: 1].

O Coeficiente de Restituição (COR) de bolas de tênis pressurizadas cai progressivamente de aproximadamente $0,80$ a baixas velocidades de impacto ($3\text{ m/s}$) para cerca de $0,60$ a altas velocidades ($20\text{ m/s}$ a $30\text{ m/s}$) [cite: 16]. Essa queda reflete a dissipação viscoelástica não-linear na parede elastomérica e as perdas teciduais no feltro [cite: 1, 16]. Em bolas pressurizadas, a força restauradora combina a flexão elástica da casca sólida e a compressão adiabática do gás aprisionado [cite: 6]. A perda da pressão interna em bolas usadas reduz o componente elástico gasoso, forçando a casca sólida a deformar-se mais severamente, elevando a perda por histerese elastomérica e reduzindo a taxa de retorno de momento [cite: 16].

---

Cascas Finas Ocas e Instabilidade de Flambagem: Tênis de Mesa

Geometria Estrutural e Transição Tecnológica de Materiais

A bola de tênis de mesa é o exemplo mais extremo de casca esférica fina oca no esporte de alto rendimento [cite: 6, 17]. O diâmetro regulamentar é de $40,0\text{ mm}$ (raio nominal $R = 19,8\text{ mm}$ a $20,0\text{ mm}$), com massa total fixada em $2,70\text{ g}$ [cite: 6, 17, 18]. A espessura da parede esférica ($h$) varia estritamente entre $0,40\text{ mm}$ e $0,42\text{ mm}$, estabelecendo uma razão de esbeltez de casca fina ($R/h$) entre $47,0$ e $49,5$ [cite: 6, 17].

Historicamente, as bolas eram fabricadas exclusivamente em nitrato de celulose plastificado (Celulóide) [cite: 6, 17, 19]. A partir de 2014, a Federação Internacional de Tênis de Mesa (ITTF) promoveu a transição compulsória para polímeros à base de Acrilonitrila Butadieno Estireno (ABS), impulsionada por restrições de inflamabilidade e logística do celulóide, além da busca por maior esfericidade e consistência de parede [cite: 18].

Parâmetros Físico-Mecânicos: Celulóide vs. ABS

A mecânica do celulóide é caracterizada por uma combinação de elevada rigidez elástica específica e baixa densidade relativa em relação a elastômeros [cite: 6, 17, 19]. A densidade do celulóide situa-se entre $1380\text{ kg/m}^3$ e $1400\text{ kg/m}^3$, enquanto os polímeros ABS de segunda geração possuem densidade sensivelmente inferior, variando de $1040\text{ kg/m}^3$ a $1080\text{ kg/m}^3$ [cite: 6, 17].

As diferenças nas propriedades constitutivas primárias entre os dois materiais estão tabuladas a seguir:

|Propriedade Mecânica|Nitrato de Celulose (Celulóide)|Acrilonitrila Butadieno Estireno (ABS)|
|---|---|---|
|Módulo de Young ($E$)|$1600\text{ MPa} - 2200\text{ MPa}$ [cite: 6, 17]|$1800\text{ MPa} - 2400\text{ MPa}$ [cite: 18]|
|Densidade Volumétrica ($\rho$)|$1380\text{ kg/m}^3 - 1400\text{ kg/m}^3$ [cite: 6, 17]|$1040\text{ kg/m}^3 - 1080\text{ kg/m}^3$ [cite: 18]|
|Razão de Poisson ($\nu$)|$0,30 - 0,35$ [cite: 17]|$0,35 - 0,38$|
|Espessura Nominal da Parede ($h$)|$0,40\text{ mm} \pm 0,04\text{ mm}$ [cite: 17]|$0,42\text{ mm} \pm 0,02\text{ mm}$ [cite: 17, 18]|
|Fator de Perda Viscoelástica ($\tan \delta$)|$0,015 - 0,030$ [cite: 17]|$0,025 - 0,045$ [cite: 18]|
|Modo Primário de Deformação|Flambagem Elástica Localizada [cite: 17, 20]|Flambagem Elástica com Relaxação Viscoelástica|

Mecânica de Flambagem Elástica Localizada e Fenômenos de Impacto

Ao contrário de esferas maciças ou núcleos pressurizados cuja compressão envolve deformação volumétrica contínua, a deformação da bola de tênis de mesa durante o impacto contra a raquete é dominada pela instabilidade estrutural de flambagem _snap-through_ axissimétrica [cite: 17, 20].

Sob carga compressiva crescente, a casca sofre deflexão elástica linear inicial até atingir um deslocamento adimensional crítico de flambagem ($\varepsilon_b = \delta_b / h$) [cite: 17]. Experimentos de deformação dinâmica e análise modal identificaram que a escala crítica para o início da flambagem na bola de celulóide ocorre a $\varepsilon_b \approx 2,30$ [cite: 17]. A força de flambagem crítica ($F_b$) relaciona-se diretamente com o módulo de Young, a espessura da parede e o raio da esfera:

$$F_b \propto E \frac{h^2}{R} \sqrt{1 - \nu^2}$$

A transição para o ABS alterou o comportamento dinâmico e acústico do jogo [cite: 18]. O ABS apresenta um fator de perda viscoelástico ($\tan \delta$) ligeiramente superior ao do celulóide, o que eleva a dissipação de energia por ciclo de deformação [cite: 18, 21]. Consequentemente, as bolas de ABS demonstram um coeficiente de restituição marginalmente menor a altas velocidades de impacto e uma menor taxa de rotação mantida (_spin decay_), exigindo ajustes na técnica de golpe por parte dos atletas de elite [cite: 18, 22].

---

Esferas Multicamadas Sólidas e Maciças: Golfe, Beisebol e Softbol

Bolas de Golfe Multicamadas

As bolas de golfe modernas são estruturas compostas maciças multicamadas desenhadas para otimizar desempenhos antagônicos: baixas taxas de rotação e alta velocidade inicial em impactos de alta energia (com o _driver_), combinadas com altas taxas de rotação e maciez em impactos de baixa energia (com tacos curtos) [cite: 9].

A geometria padrão estabelecida pelas regras internacionais define um diâmetro mínimo de $42,67\text{ mm}$ e massa máxima de $45,93\text{ g}$ [cite: 9]. A arquitetura clássica de três peças é constituída sequencialmente por um núcleo interno esférico de elastômero de polibutadeno ($34,67\text{ mm}$ de diâmetro), envolvido por uma camada intermediária de manta com $3,0\text{ mm}$ de espessura (composta por polímero termoplástico ou borracha nitrílica) e finalizada por uma capa externa de ionômero (Surlyn) ou poliuretano termoplástico fundido com $1,0\text{ mm}$ de espessura, a qual incorpora entre 300 e 400 covinhas (_dimples_) aerodinâmicas [cite: 9, 23, 24].

O núcleo e a manta intermediária são formulados com base em elastômeros de polibutadeno reticulados com diacrilato de zinco (ZDA) [cite: 23, 24]. Esses materiais são modelados como hiperelásticos quase-incompressíveis (Neo-Hookeano ou Mooney-Rivlin) com razão de Poisson $\nu \approx 0,490 - 0,499$ [cite: 9, 24]. A capa externa de ionômero é modelada como um sólido permissivelmente compressível ($\nu \approx 0,35 - 0,40$) com Módulo de Young na faixa de $100\text{ MPa}$ a $500\text{ MPa}$, proporcionando resistência estrutural contra o cisalhamento agudo gerado pelas ranhuras do taco [cite: 9, 24].

As propriedades dos materiais constituintes de uma bola de golfe padrão de três peças estão sintetizadas na tabela abaixo:

|Camada|Material Constitutivo|Espessura / Diâmetro|Densidade ($\rho$)|Módulo / Modelo Elástico|Razão de Poisson ($\nu$)|Tempos de Relaxação ($\tau_v$)|
|---|---|---|---|---|---|---|
|Núcleo Interno|Borracha de Polibutadeno|$\varnothing 34,67\text{ mm}$ [cite: 9]|$1150\text{ kg/m}^3$ [cite: 9]|Neo-Hookeano / Hiperelástico [cite: 9, 24]|$0,499$ [cite: 9]|$1000\text{ }\mu\text{s}$ [cite: 9]|
|Manta (_Mantle_)|Composto Elástico/Resina|$3,0\text{ mm}$ [cite: 9]|$1200\text{ kg/m}^3$ [cite: 9]|Neo-Hookeano / Hiperelástico [cite: 9, 24]|$0,490$ [cite: 9]|$100\text{ }\mu\text{s}$ [cite: 9]|
|Capa Externa|Resina Ionomérica / PU|$1,0\text{ mm}$ [cite: 9]|$1100\text{ kg/m}^3$ [cite: 9]|$E \approx 100 - 500\text{ MPa}$ [cite: 9, 24]|$0,350 - 0,400$ [cite: 9]|N/A (Compressível) [cite: 9]|

A viscoelasticidade do núcleo e da manta desempenha um papel determinante na atenuação de vibrações de alta freqüência [cite: 9]. As constantes de tempo de relaxação viscoelástica ($\tau_v$) do núcleo situam-se na ordem de $100\text{ }\mu\text{s}$ a $1000\text{ }\mu\text{s}$ [cite: 9]. Essa faixa de tempo coincide com a duração total do impacto taco-bola (aproximadamente $400\text{ }\mu\text{s}$ a $500\text{ }\mu\text{s}$), permitindo a maximização do retorno elástico enquanto mitiga picos destrutivos de tensão [cite: 9].

Bolas de Softbol com Núcleo de Espuma de Poliuretano

A bola de softbol regulamentar (com circunferência de $12\text{ polegadas}$ ou $305\text{ mm}$ e massa de $180\text{ g}$ a $200\text{ g}$) é composta por um núcleo denso e maciço de espuma de poliuretano (PU) moldada, envolta por uma capa fina de couro sintético ou natural costurado [cite: 10, 11].

A densidade volumétrica da espuma de PU no núcleo do softbol é de aproximadamente $\rho = 415\text{ kg/m}^3$ [cite: 10]. Por tratar-se de uma espuma celular densa, a razão de Poisson do núcleo é menor do que a de borrachas sólidas, operando na faixa entre $\nu = 0,30$ e $\nu = 0,45$ [cite: 10, 25]. A caracterização constitutiva viscoelástica para modelos de elementos finitos em LS-DYNA adota tipicamente uma lei de potência (_Power Law_) para o módulo de cisalhamento relaxado $G(t)$ [cite: 10, 11]:

$$G(t) = G_\infty + (G_0 - G_\infty) e^{-\beta t}$$

Os parâmetros empíricos calibrados a partir de testes de Análise Mecânico-Dinâmica (DMA) e ensaios de impacto de alta taxa para o núcleo de softbol são [cite: 10, 11]:

- **Módulo Volumétrico (**$K$**)**: $5,5\text{ GPa}$ ($0,80\text{ Msi}$) [cite: 10]
- **Módulo de Cisalhamento Instantâneo (**$G_0$**)**: $0,19\text{ GPa}$ ($190\text{ MPa}$ / $28\text{ ksi}$) [cite: 10]
- **Módulo de Cisalhamento de Longo Prazo (**$G_\infty$**)**: $10\text{ MPa}$ ($1,5\text{ ksi}$) [cite: 10]
- **Constante de Decaimento (**$\beta$**)**: $6,86 \times 10^4\text{ s}^{-1}$ [cite: 10]

Em ensaios de compressão quase-estática não-confinada, o núcleo de poliuretano exibe forte histerese mecânica, perdendo cerca de $50\%$ da energia dissipada por ciclo de deformação [cite: 2]. Durante impactos dinâmicos contra bastões de alumínio ou compósitos (a velocidades de $27\text{ m/s}$ a $58\text{ m/s}$), o enrijecimento por taxa de deformação faz com que o comportamento de rigidez do softbol seja dominado quase inteiramente pelo módulo instantâneo $G_0$, governando a força de pico exercida sobre o bastão e o coeficiente de restituição do sistema [cite: 10, 11].

Bolas de Beisebol Estruturadas por Enrolamento de Fios

A bola de beisebol profissional possui uma construção híbrida multicamada composta por uma esfera central de cortiça revestida por borracha vulcanizada (_pill_), envolta por sucessivas camadas de fios de lã e algodão aplicados sob alta tensão, e selada externamente por duas peças de couro bovino unidas por 108 pontos de costura [cite: 26].

Do ponto de vista da mecânica do contínuo, a presença das camadas de fios de lã enrolados introduz uma resposta de compressão altamente não-linear e não-simétrica [cite: 6, 26]. Sob compressão, o intertravamento e o esmagamento frotacional dos fios de lã geram um expoente de enrijecimento por deformação $n = 1,62$ na relação força-deflexão ($F \propto \delta^{1,62}$), desviando-se da elasticidade linear Hertziana ou do modelo viscoplástico bilinear simples [cite: 6].

O núcleo de cortiça exibe densidade em torno de $240 - 300\text{ kg/m}^3$, enquanto a densidade global média da bola montada aproxima-se de $1100\text{ kg/m}^3$. A constante de perda interna do beisebol sob forças de impacto extremas ($>15\text{ kN}$) é elevada, resultando em valores de COR variando entre $0,50$ e $0,55$ a velocidades de colisão relativas de $40\text{ m/s}$, atuando como um filtro de atenuação mecânica para proteger a integridade estrutural dos bastões de madeira [cite: 6, 26].

---

Elastômeros Sólidos de Alta Resiliência: Superballs

A _Superball_ (ou bola de hiper-resiliência) representa o limite superior de eficiência de restituição de energia mecânica em sólidos elastoméricos vulcanizados [cite: 6]. Desenvolvida a partir de polibutadeno alto-cis reticulado com elevadas proporções de diacrilato de zinco (ZDA) ou reticulação via peróxido, a _Superball_ opera como um corpo elastomérico denso e quase perfeitamente elástico [cite: 3, 23].

Propriedades Químicas e Tensores Mecânicos

A densidade volumétrica típica de uma _Superball_ é de $\rho = 1150\text{ kg/m}^3$ ($1,15 \times 10^{-6}\text{ kg/mm}^3$) [cite: 3]. O material exibe incompressibilidade quase perfeita, com razão de Poisson $\nu \approx 0,480 - 0,499$ [cite: 3, 12, 13].

Nas análises de dinâmica de colisão via método dos elementos finitos (LS-DYNA), a resposta constitutiva da _Superball_ é frequentemente calibrada utilizando uma unidade hiperelástica de Mooney-Rivlin associada em paralelo com uma unidade viscosa de Maxwell (modelo de Mooney-Rivlin-Maxwell) [cite: 3]:

|Parâmetro Constitutivo|Valor Paramétrico|
|---|---|
|Densidade Volumétrica ($\rho$)|$1150\text{ kg/m}^3$ ($1,15 \times 10^{-6}\text{ kg/mm}^3$) [cite: 3]|
|Constante de Mooney-Rivlin $C_{10}$|$0,598\text{ MPa}$ [cite: 3]|
|Constante de Mooney-Rivlin $C_{01}$|$0,1495\text{ MPa}$ [cite: 3]|
|Módulo de Cisalhamento Maxwell ($G_1$)|$50,17\text{ MPa}$ [cite: 3]|
|Parâmetro de Decaimento Viscoso ($\beta_1$)|$1,37\text{ ms}^{-1}$ ($1370\text{ s}^{-1}$) [cite: 3]|
|Coeficiente de Restituição (COR)|$>0,90$ (em impactos normais de baixa/média velocidade) [cite: 6]|
|Tangente de Perda ($\tan \delta$)|$0,005 - 0,020$ [cite: 5, 6]|

Dinâmica do Impacto e Mínima Tangente de Perda

A característica mecânica definidora da _Superball_ é o seu valor extremamente baixo de tangente de perda viscoelástica ($\tan \delta < 0,02$) na faixa de frequências dinâmicas associadas ao impacto ($10^2\text{ Hz}$ a $10^4\text{ Hz}$) [cite: 5, 6]. Durante a colisão normal contra uma superfície rígida, quase toda a energia cinética incidente é armazenada temporariamente sob a forma de energia de deformação hiperelástica na rede polimérica altamente entrecruzada [cite: 3, 6].

O amortecimento interno mínimo inibe a conversão de energia mecânica em calor [cite: 5]. Como resultado, a _Superball_ atinge coeficientes de restituição que superam $0,90$, mantendo uma resposta de força-deslocamento quase simétrica entre as fases de compressão e restituição, com mínima histerese elastomérica [cite: 6].

---

Aportes do Mapeamento de Patentes vs. Validação Experimental de Propriedades Dinâmicas

A investigação da literatura técnica revela uma distinção metodológica crucial entre as formulações descritas em patentes industriais e os parâmetros constitutivos derivados de experimentação mecânica rigorosa [cite: 1, 2, 10, 23].

As patentes industriais (como a US9994670B2 e correlações no setor de bolas de golfe e tênis) concentram-se na definição de receitas de compostos poliméricos [cite: 23]. Elas estabelecem faixas de proporções estequiométricas de monômeros, agentes de reticulação (ex: peroxídeos orgânicos, ZDA), plastificantes, cargas densificantes (ex: óxido de zinco, sulfato de bário) e graus de neutralização de ionômeros [cite: 15, 23]. Tais documentos especificam propriedades mecânicas padronizadas de controle de qualidade executadas sob baixas taxas de deformação, tais como resistência à tração e alongamento na ruptura via normas ASTM D638, dureza Shore D/Shore A e métricas operacionais empíricas como "compressão PGA" ou _Coefficients of Restitution_ globais [cite: 23].

Por outro lado, patentes raramente fornecem os tensores constitutivos dinâmicos e dependentes da taxa necessários para a física computacional de impacto [cite: 1, 2, 10]. A modelagem de elementos finitos exige constantes fundamentais de estado sólido — tais como funções de energia de deformação hiperelástica de Ogden ou Mooney-Rivlin, espectros de relaxação viscoelástica da série de Prony ($G_j, \beta_j$) e coeficientes de anisotropia estrutural [cite: 1, 8, 10]. Esses parâmetros são obtidos por meio de ensaios laboratoriais dinâmicos avançados:

1. **Ensaios de Tração/Compressão de Alta Taxa**: Utilizando barras de pressão de Hopkinson (Split Hopkinson Pressure Bar - SHPB) ou máquinas hidráulicas de alta velocidade [cite: 2, 27].
2. **Análise Mecânico-Dinâmica (DMA)**: Varreduras de freqüência e temperatura para mapeamento contínuo de $E'$, $E''$ e $\tan \delta$ [cite: 5, 10].
3. **Fotometria de Alta Velocidade e Velocimetria Digital de Imagem (DIC)**: Captura de deformações transientes de campo completo durante colisão real para calibração inversa de modelos computacionais [cite: 1, 7, 14].

Portanto, os dados de patentes servem para contextualizar historicamente a evolução da ciência dos materiais e definir a microestrutura química dos compostos, enquanto as medições mecânicas diretas em taxas de deformação equivalentes às de jogo constituem a única fonte válida para a parametrização de modelos constitutivos contínuos [cite: 1, 2, 10, 23, 27].

---

Síntese Comparativa das Propriedades Físico-Mecânicas e Conclusões

Para proporcionar uma visão integrada das arquiteturas construtivas e constitutivas analisadas nesta pesquisa, a tabela a seguir consolida as medições primárias de todas as categorias de esferas esportivas estudadas:

|Categoria da Bola|Camadas e Estrutura|Espessura da Parede / Camada ($h$)|Massa Total ($m$) e Densidade ($\rho$)|Módulo Elástico ($E$ ou $G$)|Razão de Poisson ($\nu$)|Damping / Perda Viscoelástica ($\tan \delta$ / Prony / COR)|
|---|---|---|---|---|---|---|
|**Tênis Pressurizado**|Oca bicamada: Borracha vulcanizada + Feltro têxtil [cite: 1, 8]|Borracha: $3,0-4,0\text{ mm}$ [cite: 8]; Feltro: $1,9-3,0\text{ mm}$ [cite: 1, 8]|$m = 57,0-58,7\text{ g}$ [cite: 8, 14]; $\rho_{\text{core}} = 1254\text{ kg/m}^3$ [cite: 8]|$G_{\text{core}} = 2,39\text{ MPa}$ [cite: 4]; Hiperelástico Ogden [cite: 8]|$\nu = 0,490$ (borracha) [cite: 8, 12]|Prony: $4$ termos ($G_1..G_4$, $\beta_1..\beta_4$) [cite: 8]; $\text{COR} \approx 0,80 \rightarrow 0,60$ [cite: 16]|
|**Tênis de Mesa (Celulóide)**|Oca monocamada: Nitrato de Celulose plastificado [cite: 6, 17]|$h = 0,40 \pm 0,04\text{ mm}$ ($R/h \approx 49,5$) [cite: 6, 17]|$m = 2,70\text{ g}$ [cite: 17, 18]; $\rho = 1380-1400\text{ kg/m}^3$ [cite: 6, 17]|$E = 1600-2200\text{ MPa}$ [cite: 6, 17]|$\nu = 0,30-0,35$ [cite: 17]|Flambagem elástica ($\varepsilon_b \approx 2,30$) [cite: 17]; $\tan \delta = 0,015-0,030$ [cite: 17]|
|**Tênis de Mesa (ABS)**|Oca monocamada: Acrilonitrila Butadieno Estireno [cite: 18]|$h = 0,42 \pm 0,02\text{ mm}$ [cite: 17, 18]|$m = 2,70\text{ g}$ [cite: 18]; $\rho = 1040-1080\text{ kg/m}^3$ [cite: 18]|$E = 1800-2400\text{ MPa}$ [cite: 18]|$\nu = 0,35-0,38$|Flambagem elástica amortecida; $\tan \delta = 0,025-0,045$ [cite: 18]|
|**Golfe (3 Peças)**|Multicamada sólida: Polibutadeno + Manta + Capa [cite: 9, 24]|Núcleo: $\varnothing 34,67\text{ mm}$ [cite: 9]; Manta: $3,0\text{ mm}$ [cite: 9]; Capa: $1,0\text{ mm}$ [cite: 9]|$m = 45,93\text{ g}$ [cite: 9]; $\rho_{\text{global}} \approx 1130\text{ kg/m}^3$ [cite: 9]|Neo-Hookeano (Núcleo/Manta) [cite: 9, 24]; $E_{\text{capa}} = 100-500\text{ MPa}$ [cite: 9, 24]|$\nu = 0,490-0,499$ (Núcleo) [cite: 9]; $\nu = 0,35$ (Capa) [cite: 9]|Relaxação viscoelástica de microsegundos ($\tau_v \approx 100-1000\text{ }\mu\text{s}$) [cite: 9]|
|**Softbol**|Sólida composta: Núcleo de Espuma PU + Capa Couro [cite: 10, 11]|Núcleo esférico denso ($\varnothing \approx 97\text{ mm}$) + Capa fina [cite: 11]|$m = 180-200\text{ g}$ [cite: 11]; $\rho_{\text{core}} = 415\text{ kg/m}^3$ [cite: 10]|Power Law Viscoelástico: $G_0 = 190\text{ MPa}$, $G_\infty = 10\text{ MPa}$ [cite: 10]|$\nu = 0,30-0,45$ [cite: 10, 25]|Histerese de compressão $\sim 50\%$ [cite: 2]; Decaimento $\beta = 6,86 \times 10^4\text{ s}^{-1}$ [cite: 10]|
|**Beisebol**|Híbrida multicamada: Cortiça/Borracha + Lã/Algodão + Couro [cite: 26]|Núcleo central + Milhares de metros de fios + Couro [cite: 26]|$m \approx 142-149\text{ g}$; $\rho_{\text{global}} \approx 1100\text{ kg/m}^3$|Resposta não-linear com enrijecimento por deformação ($n = 1,62$) [cite: 6]|$\nu \approx 0,20-0,35$ (Composto)|Perda por histerese atrito-viscoelástica elevadas; $\text{COR} \approx 0,50-0,55$ [cite: 6, 26]|
|**Superball**|Elastômero sólido maciço: Polibutadeno vulcanizado ZDA [cite: 3, 23]|Esfera elastomérica homogênea sólida [cite: 3]|Variavel; $\rho = 1150\text{ kg/m}^3$ ($1,15 \times 10^{-6}\text{ kg/mm}^3$) [cite: 3]|Mooney-Rivlin-Maxwell ($C_{10} = 0,598\text{ MPa}, C_{01} = 0,1495\text{ MPa}$) [cite: 3]|$\nu = 0,480-0,499$ [cite: 3, 12, 13]|Mínimo amortecimento interno; $\tan \delta < 0,02$ [cite: 5, 6]; $\text{COR} > 0,90$ [cite: 6]|

Analisando o quadro comparativo e as formulações constitutivas sob uma perspectiva de síntese mecânica, emergem quatro padrões de comportamento estrutural e reológico:

Em primeiro lugar, observa-se uma dicotomia funcional rigorosa entre a integridade por compressão de volume e a estabilidade por instabilidade geométrica [cite: 9, 17]. Enquanto esferas maciças (golfe, softbol, _superball_) absorvem e armazenam energia através da deformação hiperelástica tridimensional do seu volume de borracha ou espuma celular [cite: 3, 9, 10], as cascas finas (tênis de mesa) dissipam e armazenam momento através de instabilidades mecânicas de flambagem _snap-through_ [cite: 17, 20]. Esse fenômeno transfere a sensibilidade do impacto do módulo volumétrico do material ($K$) diretamente para a razão de esbeltez de parede ($R/h$) e o módulo de Young da casca ($E$) [cite: 17].

Em segundo lugar, a caracterização de materiais têxteis e mantas externas — como o feltro da bola de tênis — demonstra que esses componentes não atuam como meros revestimentos cosméticos ou de atrito aerodinâmico [cite: 1, 8]. O feltro constitui uma casca estrutural anisotrópica e viscoelástica que transfere e distribui tensões de cisalhamento tangenciais durante impactos oblíquos [cite: 1]. A variação de rigidez elástica do tecido em função do ângulo relativo das fibras de trama e urdume altera decisivamente o tempo de contato e as taxas de dissipação de rotação da bola [cite: 1, 8].

Em terceiro lugar, a mecânica das espumas de poliuretano em softbol e da lã em beisebol evidencia um enrijecimento acentuado dependente da taxa de deformação [cite: 6, 10, 26]. A discrepância entre o módulo de cisalhamento quase-estático de longo prazo ($G_\infty = 10\text{ MPa}$) e o módulo de impacto instantâneo ($G_0 = 190\text{ MPa}$) na espuma de softbol demonstra que ensaios quase-estáticos convencionais subestimam a rigidez dinâmica do impacto em ordens de grandeza [cite: 10, 11]. A modelagem de esferas maciças esportivas exige, imperativamente, a inclusão de formulações de taxa viscoelástica (Prony ou _Power Law_) ou termos viscoplásticos não-lineares [cite: 6, 8, 10].

Por fim, a comparação entre elastômeros de altíssimo desempenho (_superballs_) e polímeros multicamadas convencionais destaca que a maximização da resiliência mecânica ($\text{COR} > 0,90$) é alcançada não apenas pela eliminação de modos de perda elástica, mas pelo ajuste das frequências de relaxação da rede polimérica [cite: 3, 6, 9]. Ao promover um denso entrecruzamento molecular com sais de acrilato de zinco, suprime-se a mobilidade de cadeias curtas no intervalo de milissegundos correspondente ao impacto, deslocando a resposta de perda viscoelástica ($\tan \delta$) para fora da janela temporal da colisão e garantindo um armazenamento de energia quase puramente elástico [cite: 3, 5, 6, 23].

---

1. (PDF) Viscoelastic modelling of tennis ball properties - ResearchGate, [https://www.researchgate.net/publication/230925942_Viscoelastic_modelling_of_tennis_ball_properties](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F230925942_Viscoelastic_modelling_of_tennis_ball_properties)
2. Finite element modelling of the quasi-static and dynamic behaviour of a solid sports ball based on component material properties - ResearchGate, [https://www.researchgate.net/publication/239424488_Finite_element_modelling_of_the_quasi-static_and_dynamic_behaviour_of_a_solid_sports_ball_based_on_component_material_properties](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F239424488_Finite_element_modelling_of_the_quasi-static_and_dynamic_behaviour_of_a_solid_sports_ball_based_on_component_material_properties)
3. Characteristics of contact force for normal collision of rubber sphere with rigid plate - AIP Publishing, [https://pubs.aip.org/aip/adv/article/15/2/025104/3333529/Characteristics-of-contact-force-for-normal](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpubs.aip.org%2Faip%2Fadv%2Farticle%2F15%2F2%2F025104%2F3333529%2FCharacteristics-of-contact-force-for-normal)
4. A Sheffield Hallam University thesis, [https://shura.shu.ac.uk/3215/2/10701264.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fshura.shu.ac.uk%2F3215%2F2%2F10701264.pdf)
5. Proof of Concept for Determination of Static–Dynamic Material Loss Factor Damping via Simulation and Numerical Methods - MDPI, [https://www.mdpi.com/2813-4648/3/1/9](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mdpi.com%2F2813-4648%2F3%2F1%2F9)
6. Impact of Sports Balls (Chapter 12) - Cambridge University Press & Assessment, [https://www.cambridge.org/core/books/impact-mechanics/impact-of-sports-balls/34BD7E45AFEC57AAA95146FED588EA39](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.cambridge.org%2Fcore%2Fbooks%2Fimpact-mechanics%2Fimpact-of-sports-balls%2F34BD7E45AFEC57AAA95146FED588EA39)
7. A COMBINATION OF EXPERIMENTAL AND NUMERICAL ANALYSES TO MEASURE THE COMPRESSIVE MECHANICAL PROPERTIES OF TENNIS BALL | Request PDF - ResearchGate, [https://www.researchgate.net/publication/281119628_A_combination_of_experimental_and_numericals_analyses_to_measure_the_compressive_mechanical_properties_of_tennis_ball](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F281119628_A_combination_of_experimental_and_numericals_analyses_to_measure_the_compressive_mechanical_properties_of_tennis_ball)
8. Head Injuries Induced by Tennis Ball Impacts: A Computational Study | J. Appl. Mech., [https://asmedigitalcollection.asme.org/appliedmechanics/article/91/3/031005/1169394/Head-Injuries-Induced-by-Tennis-Ball-Impacts-A](https://www.google.com/url?sa=E&q=https%3A%2F%2Fasmedigitalcollection.asme.org%2Fappliedmechanics%2Farticle%2F91%2F3%2F031005%2F1169394%2FHead-Injuries-Induced-by-Tennis-Ball-Impacts-A)
9. Impact Analysis of a Golf Ball - COMSOL, [https://www.comsol.com/model/download/1082681/models.nsm.golf_ball_impact.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.comsol.com%2Fmodel%2Fdownload%2F1082681%2Fmodels.nsm.golf_ball_impact.pdf)
10. PLEASE SCROLL DOWN FOR ARTICLE - Sports Science Laboratory, [https://ssl.wsu.edu/documents/2015/10/progress-and-challenges-in-numerically-modelling-solid-sports-balls-with-application-to-softballs.pdf/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fssl.wsu.edu%2Fdocuments%2F2015%2F10%2Fprogress-and-challenges-in-numerically-modelling-solid-sports-balls-with-application-to-softballs.pdf%2F)
11. Describing the plastic deformation of aluminium softball bats - Sports Science Laboratory, [https://ssl.wsu.edu/documents/2015/10/describing-plastic-deformation-of-aluminum-softball-bats.pdf/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fssl.wsu.edu%2Fdocuments%2F2015%2F10%2Fdescribing-plastic-deformation-of-aluminum-softball-bats.pdf%2F)
12. Evaluation of the Young's Modulus of Rubber-Like Materials Bonded to Rigid Surfaces with Respect to Poisson's Ratio, [https://www.sv-jme.eu/?ns_articles_pdf=/ns_articles/files/ojs/1510/public/1510-9746-1-PB.pdf&id=3120](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.sv-jme.eu%2F%3Fns_articles_pdf%3D%2Fns_articles%2Ffiles%2Fojs%2F1510%2Fpublic%2F1510-9746-1-PB.pdf%26id%3D3120)
13. Effect of Poisson's Ratio on Young's Modulus Characterization Using Ultrasonic Technique by Modeling - SciSpace, [https://scispace.com/pdf/effect-of-poisson-s-ratio-on-young-s-modulus-11ccox4zpj.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fscispace.com%2Fpdf%2Feffect-of-poisson-s-ratio-on-young-s-modulus-11ccox4zpj.pdf)
14. Equations and Parameters of a Bouncing Tennis-Ball for Virtual Reality Environments - reposiTUm, [https://repositum.tuwien.at/bitstream/20.500.12708/187006/1/Riepl%20Daniel%20-%202023%20-%20Equations%20and%20Parameters%20of%20a%20Bouncing%20Tennis-Ball%20for...pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Frepositum.tuwien.at%2Fbitstream%2F20.500.12708%2F187006%2F1%2FRiepl%2520Daniel%2520-%25202023%2520-%2520Equations%2520and%2520Parameters%2520of%2520a%2520Bouncing%2520Tennis-Ball%2520for...pdf)
15. Full text of "Handbook Of Plastics And Elastomers" - Internet Archive, [https://archive.org/stream/in.ernet.dli.2015.133612/2015.133612.Handbook-Of-Plastics-And-Elastomers_djvu.txt](https://www.google.com/url?sa=E&q=https%3A%2F%2Farchive.org%2Fstream%2Fin.ernet.dli.2015.133612%2F2015.133612.Handbook-Of-Plastics-And-Elastomers_djvu.txt)
16. MODELLING THE IMPACT OF TENNIS BALLS ON COURT SURFACES, [https://etheses.whiterose.ac.uk/id/eprint/14607/1/576971.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fetheses.whiterose.ac.uk%2Fid%2Feprint%2F14607%2F1%2F576971.pdf)
17. Journal of Mechanics of Materials and Structures vol. 5 (2010), no. 5 - MSP, [https://msp.org/jomms/2010/5-5/jomms-v5-n5-s.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fmsp.org%2Fjomms%2F2010%2F5-5%2Fjomms-v5-n5-s.pdf)
18. The transition from celluloid to plastic balls - International Table Tennis Federation, [https://www.ittf.com/2020/01/28/transition-celluloid-plastic-balls/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.ittf.com%2F2020%2F01%2F28%2Ftransition-celluloid-plastic-balls%2F)
19. Plastic Materials [Seven ed.] 0750641320 - DOKUMEN.PUB, [https://dokumen.pub/plastic-materials-sevennbsped-0750641320.html](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdokumen.pub%2Fplastic-materials-sevennbsped-0750641320.html)
20. Similarity solutions in elastohydrodynamic bouncing | Journal of Fluid Mechanics, [https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/similarity-solutions-in-elastohydrodynamic-bouncing/0F3844681D7070582426AE54AD5DAF81](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.cambridge.org%2Fcore%2Fjournals%2Fjournal-of-fluid-mechanics%2Farticle%2Fsimilarity-solutions-in-elastohydrodynamic-bouncing%2F0F3844681D7070582426AE54AD5DAF81)
21. Introduction to Plastics Engineering 9781119536543, 1119536545 - DOKUMEN.PUB, [https://dokumen.pub/introduction-to-plastics-engineering-9781119536543-1119536545.html](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdokumen.pub%2Fintroduction-to-plastics-engineering-9781119536543-1119536545.html)
22. (PDF) The difference of dynamic elasticity characteristics and stroke effect between two types of new material seamed plastic table tennis ball - ResearchGate, [https://www.researchgate.net/publication/384471606_The_difference_of_dynamic_elasticity_characteristics_and_stroke_effect_between_two_types_of_new_material_seamed_plastic_table_tennis_ball](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F384471606_The_difference_of_dynamic_elasticity_characteristics_and_stroke_effect_between_two_types_of_new_material_seamed_plastic_table_tennis_ball)
23. US9994670B2 - Polyurethanes, articles and coatings prepared therefrom and methods of making the same - Google Patents, [https://patents.google.com/patent/US9994670B2/en](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpatents.google.com%2Fpatent%2FUS9994670B2%2Fen)
24. Shape optimization of golf clubface using finite element impact models - ResearchGate, [https://www.researchgate.net/publication/225666873_Shape_optimization_of_golf_clubface_using_finite_element_impact_models](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F225666873_Shape_optimization_of_golf_clubface_using_finite_element_impact_models)
25. FINITE ELEMENT MODELLING OF SNOWBOARD WRIST, [https://repository.mmu.ac.uk/articles/thesis/Finite_Element_Modelling_of_Snowboard_Wrist_Protectors/32477511/1/files/65049363.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Frepository.mmu.ac.uk%2Farticles%2Fthesis%2FFinite_Element_Modelling_of_Snowboard_Wrist_Protectors%2F32477511%2F1%2Ffiles%2F65049363.pdf)
26. The Impact of Technology On Sport II | PDF - Scribd, [https://www.scribd.com/document/494840456/The-Impact-of-Technology-on-Sport-II](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F494840456%2FThe-Impact-of-Technology-on-Sport-II)
27. Dynamic characterization of rigid foam used in finite element sports ball simulations, [https://www.researchgate.net/publication/258179001_Dynamic_characterization_of_rigid_foam_used_in_finite_element_sports_ball_simulations](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F258179001_Dynamic_characterization_of_rigid_foam_used_in_finite_element_sports_ball_simulations)

Citadas no relatório

27

Não citadas