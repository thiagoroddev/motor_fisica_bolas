Caracterização Física e Aerodinâmica de Lançadores Mecânicos, Impactos Esportivos e Geometrias de Superfície

Parâmetros Físicos e Equações de Lançadores de Duas Rodas

Os sistemas mecânicos de lançamento baseados em rodas contra-rotativas utilizam a conversão de energia cinética rotacional em momento linear e angular através da aplicação controlada de forças de compressão normal e atrito tangencial sobre o projétil [cite: 1, 2]. A cinemática do lançamento é regida primariamente pelas velocidades periféricas das superfícies em contato, pelo espaçamento dinâmico entre eixos (_gap distance_) e pelas propriedades viscoelásticas do material do projétil e do revestimento do atuador [cite: 1, 2].

Em uma formulação analítica para um lançador genérico composto por $n$ rolos atuadores de raio externo $R$, a velocidade linear translacional teórica de saída do projétil $V$ pode ser descrita em função da média ponderada das rotações dos motores $N_i$ (em rotações por minuto) [cite: 3]:

$$V = \frac{2\pi R}{60 n} \sum_{i=1}^{n} N_i$$

Para a configuração clássica de duas rodas contra-rotativas ($n=2$), onde a roda superior opera com velocidade angular $\omega_{up}$ e a roda inferior com $\omega_{down}$, a velocidade translacional inicial do projétil $v_0$ e a sua taxa de rotação angular ($\omega_B$) ao abandonar o canal de soltura são diretamente modeladas pela soma e pela diferença das velocidades tangenciais superficiais ($V_{T,up} = \omega_{up} R_{wheel}$ e $V_{T,down} = \omega_{down} R_{wheel}$) [cite: 1, 4]:

$$v_0 \approx \frac{V_{T,up} + V_{T,down}}{2}$$

$$\omega_B \propto \frac{V_{T,up} - V_{T,down}}{2 r_{ball}}$$

na qual $r_{ball}$ representa o raio instantâneo deformado da esfera no ponto de compressão máxima [cite: 1]. A condição de simetria $V_{T,up} = V_{T,down}$ resulta no lançamento sem rotação própria (_no-spin_ ou _knuckleball_) [cite: 1]. Por outro lado, assimetrias nas velocidades superficiais induzem rotações de _topspin_ (quando $V_{T,up} > V_{T,down}$) ou _backspin_ (quando $V_{T,down} > V_{T,up}$) [cite: 1, 4].

Na prática de engenharia, observa-se uma divergência sistemática entre a velocidade ideal teórica (e.g., $6500\text{ rpm}$) e a velocidade real medida (e.g., $6000\text{ rpm}$) [cite: 1]. Essa perda de eficiência ocorre porque o projétil sofre deformação radial $\Delta l$ ao passar pelo gargalo entre as rodas, absorvendo parte da energia mecânica do motor sob a forma de deformação viscoelástica e dissipação por atrito [cite: 1]. A dinâmica do contato ao longo do ângulo de agarre (_grab angle_, $\lambda$) exige a integração contínua da força normal $N$ e da força tangencial de atrito $T = \mu N$, conforme expresso pela equação diferencial de movimento no espaço de aceleração [cite: 1, 2]:

$$m \frac{dv}{dt} = F_{fric1} + F_{fric2} = \mu_1 F_{n1} + \mu_2 F_{n2}$$

A otimização da distância entre os eixos das rodas ($d_{wl}$) estabelece limites rigorosos de estabilidade [cite: 2]. Espaçamentos excessivos reduzem a força normal $F_n$, provocando o deslizamento relativo (_slippage_) do projétil e uma drástica perda na reprodutibilidade do lançamento [cite: 2]. Em contrapartida, espaçamentos excessivamente reduzidos impõem deformações severas que dissipam energia excessiva por deformação e podem causar o bloqueio mecânico do projétil [cite: 2]. Análises de dinâmica multicorpo (MBD) otimizadas por Algoritmos Genéticos Adaptativos (AGA) demonstram que ajustar a distância entre eixos mantendo o diâmetro das rodas fixo proporciona uma estabilidade de velocidade de saída substancialmente superior em comparação à alteração dos diâmetros para um espaçamento fixo [cite: 2].

A trajetória tridimensional do projétil após abandonar o atuador é completamente parametrizada em um sistema cartesiano a partir dos ângulos de elevação vertical ($\theta$) e azimutal ($\beta$ ou $\phi$) [cite: 1, 3]:

$$v_x = v_0 \cos(\theta) \sin(\beta)$$

$$v_y = v_0 \cos(\theta) \cos(\beta)$$

$$v_z = v_0 \sin(\theta)$$

|Parâmetro do Lançador|Formulação / Definição|Efeito Físico no Projétil|Impacto no Desempenho do Sistema|
|---|---|---|---|
|**Velocidade Tangencial da Roda (**$V_T$**)**|$V_T = \omega_{wheel} R_{wheel}$ [cite: 1, 4]|Define o limite superior cinemático para $v_0$ e $\omega_B$ [cite: 1, 4].|Determina o alcance total e a magnitude do efeito Magnus [cite: 1, 5].|
|**Espaçamento entre Rodas (**$d_{wl}$**)**|Distância entre os centros ou superfícies das rodas [cite: 1, 2]|Controla a deformação radial $\Delta l$ e a força normal $F_n$ [cite: 1, 2].|Regula a eficiência de transferência de energia e previne o deslizamento [cite: 1, 2].|
|**Coeficiente de Atrito (**$\mu$**)**|Razão entre a força de atrito $F_{fric}$ e a força normal $F_n$ [cite: 2]|Garante a aceleração tangencial do projétil sem patinação [cite: 2].|Amplia a janela de operabilidade do espaçamento entre rodas [cite: 2].|
|**Deformação do Projétil (**$\Delta l$**)**|Compressão elástica na zona de compressão das rodas [cite: 1]|Dissipa energia mecânica e reduz o raio efetivo $r_l$ [cite: 1].|Provoca discrepância entre o desempenho ideal e o real [cite: 1].|
|**Alinhamento / Rigidez do Eixo**|Tolerância dimensional e desvio de centralização [cite: 2]|Induz componentes de velocidade lateral indesejadas [cite: 2].|Gera desvios na precisão e variabilidade no ponto de impacto [cite: 2, 3].|

---

Dinâmica do Impacto Bola–Pé, Bola–Raquete e Bola–Taco

As colisões entre bolas esportivas e implementos rígidos ou flexíveis ocorrem em intervalos temporais extremamente reduzidos, variando entre $1\text{ ms}$ e $15\text{ ms}$ [cite: 6, 7]. A eficiência da conversão do momento linear e angular durante o choque depende da resposta viscoelástica dos materiais, dos modos vibracionais do implemento e da localização precisa do ponto de impacto relativamente ao centro de massa e aos eixos de rotação [cite: 6, 7].

Colisão Bola–Raquete

No tênis, a duração típica do impacto entre a bola e o encordoamento da raquete é de aproximadamente $1{,}5\text{ ms}$ [cite: 7]. Como as ondas de deformação flexional no aro levam vários milissegundos para se propagar até a extremidade do cabo e retornar, a resposta do impacto é em grande parte determinada pela mecânica local antes que o atleta possa reagir conscientemente [cite: 7]. A caracterização da raquete identifica três pontos notáveis no plano da cabeça [cite: 7, 8, 9]:

O Nó de Vibração representa a localização onde o impacto não excita o modo fundamental de flexão da estrutura da raquete [cite: 7]. Golpes desferidos nesse ponto minimizam a transmissão de oscilações de baixa frequência para a mão e o antebraço do jogador, reduzindo o desconforto e a fadiga muscular [cite: 7, 10].

O Centro de Percussão (COP) é definido como o ponto onde uma força de impacto impulsiva perpendicular não gera força de reação líquida de translação no punho do atleta [cite: 7]. O momento translacional linear transmitido ao cabo é exatamente cancelado pela rotação impulsiva gerada em torno do eixo do pulso [cite: 7].

O Ponto de Máxima Restituição (Potência) situa-se próximo ao centro geométrico do encordoamento e maximiza o Coeficiente de Restituição (_COR_) [cite: 7, 11]. A tensão das cordas altera significativamente o comportamento elástico: tensões mais baixas promovem maior deformação do encordoamento ("efeito trampolim"), o que armazena energia elástica com perdas por histerese consideravelmente menores do que a deformação da carcaça de borracha da bola, resultando em maior velocidade de rebatedura [cite: 11].

Colisão Bola–Taco de Basebol

A dinâmica da colisão entre uma bola de basebol e um taco rígido de madeira ou liga metálica envolve forças de pico que superam dezenas de quilonewtons em uma janela temporal de cerca de $1\text{ ms}$ [cite: 6, 12]. Diferente da raquete de tênis, onde a maior parte da deformação elástica ocorre nas cordas, no basebol a bola sofre deformação volumétrica extrema, dissipando até $70\%$ da sua energia cinética inicial sob a forma de calor e atrito interno viscoelástico [cite: 6, 12, 13]. O coeficiente de restituição flexional do taco, juntamente com a rigidez e os nós de vibração do corpo do taco, dita a eficiência da transferência de energia para a velocidade de saída da bola pós-impacto [cite: 6, 13].

Interação Bola–Pé e Fenômenos de Quique Superficial (_Grip-Slip_)

Nos impactos bola–pé no futebol e nos quiques oblíquos em superfícies rígidas, a mecânica da colisão altera simultaneamente a velocidade tangencial $v_x$ e a velocidade de rotação $\omega$ [cite: 14]. Quando uma bola incide sobre uma superfície sem rotação inicial, ela passa por uma fase inicial de deslizamento (_sliding phase_) [cite: 14, 15]. Se a força de atrito for suficiente, o ponto de contato atinge a velocidade nula em relação à superfície, transitando para a fase de agarre (_grip phase_) e rolamento puro ($v_x = R\omega$) [cite: 14, 15]. A liberação da energia elástica armazenada pela deformação tangencial da carcaça pode fazer com que a bola seja ejetada com uma taxa de rotação superior ao limite teórico de rolamento, revertendo temporariamente a direção da força de atrito superficial [cite: 14, 15].

|Implemento / Interface|Duração do Impacto|Componente Dominante de Armazenamento de Energia|Mecanismo de Transferência de Momento|
|---|---|---|---|
|**Raquete de Tênis**|$\sim 1{,}5\text{ ms}$ [cite: 7]|Deformação do encordoamento ("efeito trampolim") [cite: 11]|Cancelamento de reações impulsivas no Centro de Percussão e Nó Vibracional [cite: 7].|
|**Taco de Basebol**|$\sim 1{,}0\text{ ms}$ [cite: 6]|Deformação viscoelástica maciça da bola de basebol [cite: 6, 13]|Histerese da bola limita o COR; momentos flexionais do taco alteram a velocidade [cite: 6, 13].|
|**Chute Bola–Pé**|$8\text{ a }15\text{ ms}$|Deformação combinada da carcaça e do calçado|Transferência de momento regulada pela rigidez articular do tornozelo [cite: 16].|
|**Quique em Superfície**|$3\text{ a }6\text{ ms}$ [cite: 14]|Deformação tangencial da carcaça e compressão normal|Transição _slide-grip-slip_, armazenamento tangencial e inversão do atrito [cite: 14, 15].|

---

Aerodinâmica, Geometria de Painéis, Costuras e Covinhas (_Dimples_)

A mecânica dos fluidos aplicada a esferas esportivas lida com o comportamento da camada limite, a transição do regime laminar para o turbulento e a ocorrência do fenômeno da "crise de arraste" (_drag crisis_) [cite: 17, 18, 19]. O número de Reynolds crítico ($Re_{crit}$), definido por $Re = \frac{U D}{\nu}$ (onde $U$ é a velocidade do escoamento, $D$ o diâmetro do projétil e $\nu$ a viscosidade cinemática do ar), marca a queda acentuada do coeficiente de arraste ($C_d$) [cite: 16, 19, 20].

Aerodinâmica de Bolas de Golfe: Mecanismo dos _Dimples_

Uma esfera perfeitamente lisa sob escoamento subcrítico ($Re < 3{,}5 \times 10^5$) apresenta um coeficiente de arraste elevado ($C_d \approx 0{,}45 - 0{,}47$) [cite: 21, 22]. A camada limite laminar descola precocemente na região frontal da esfera (em um ângulo polar $\theta \approx 80^\circ$ a partir do ponto de estagnação), gerando uma esteira de baixa pressão ampla e um elevado arraste de pressão [cite: 21, 23].

A introdução de cavidades superficiais (_dimples_) altera fundamentalmente a estrutura do escoamento [cite: 18, 19]. Ao passar pela borda de ataque de um _dimple_, o escoamento sofre uma separação local microscópica que dispara a instabilidade na camada de cisalhamento [cite: 19]. Essa instabilidade injeta momento de alta taxa da corrente livre em direção à parede, convertendo a camada limite laminar em uma camada limite turbulenta [cite: 19]. O aumento do momento na região próxima à parede permite que a camada limite supere o gradiente adverso de pressão no hemisfério traseiro, retardando a separação global da camada limite até ângulos polares de $\theta \approx 110^\circ - 120^\circ$ [cite: 19, 23].

Como resultado desse retardo na separação global, a esteira turbulenta traseira sofre uma redução substancial de área, o que diminui o arraste de pressão em até $50\%$ e reduz o $C_d$ para a faixa de $0{,}20 - 0{,}25$, antecipando o $Re_{crit}$ para valores da ordem de $Re \approx 0{,}5 \times 10^5 - 1{,}27 \times 10^5$ [cite: 18, 19, 21]. Investigações baseadas em Simulação Numérica Direta (DNS) indicam que o atrito de pele (_skin friction_) responde por apenas $7\%$ a $8\%$ do arraste total de uma esfera com _dimples_, confirmando que o arraste de pressão permanece como o mecanismo determinante [cite: 23].

Geometria de Painéis e Sulcos em Bolas de Futebol

A evolução das bolas de futebol envolveu a transição da estrutura clássica de 32 painéis pentagonais e hexagonais para geometrias modernas compostas por 14 painéis (Teamgeist), 8 painéis (Jabulani), 6 painéis (Tsubasa) e 4 painéis (Nike Flight) [cite: 22, 24, 25]. A redução no número de painéis diminui o comprimento total das costuras superficiais, o que deslocaria o $Re_{crit}$ para velocidades mais elevadas se a superfície do material permanecesse perfeitamente lisa, tornando a bola instável em velocidades médias de chute [cite: 22, 24, 25].

Para restaurar a estabilidade aerodinâmica sem aumentar o número de painéis, os projetos contemporâneos incorporam micro-texturas e sulcos moldados profundos na superfície dos painéis [cite: 22, 24, 26, 27]. A resposta aerodinâmica é governada por três variáveis geométricas primárias: o comprimento total estendido das costuras/sulcos, a largura dos sulcos e a profundidade dos sulcos [cite: 17, 22]. A bola Nike Flight 2020 (4 painéis), por exemplo, compensa o menor comprimento de costura empregando sulcos significativamente mais largos ($5{,}7\text{ mm}$) em comparação aos das bolas de 32 painéis convencionais ($3{,}34\text{ mm}$) [cite: 22, 27]. O aumento no volume total dos sulcos reduz o número de Reynolds no qual a crise de arraste se inicia e termina, prolongando o regime supercrítico durante a trajetória de voo [cite: 17].

Em trajetórias de baixa ou nula rotação, a assimetria na separação da camada limite induzida pela orientação espacial dos painéis gera forças de sustentação ($C_l$) e forças laterais ($C_s$) oscilatórias [cite: 5, 17, 27]. Essa assimetria transiente é a causa física do desvio errático conhecido como efeito _knuckleball_ [cite: 5, 17, 27]. A presença de sulcos profundos fixa a linha de separação do escoamento ao longo da carcaça, atenuando as flutuções de $C_s$ e conferindo maior estabilidade e previsibilidade ao voo [cite: 5, 24, 26].

Além das características geométricas de fabricação, o estado de conservação da bola altera os parâmetros aerodinâmicos [cite: 16, 20]. Ensaios em túnel de vento com bolas submetidas a desgaste mecânico padronizado ($1000$ chutes executados por robôs) demonstram que o aumento da micro-rugosidade superficial antecipa a transição laminar-turbulenta no regime crítico, porém eleva o $C_d$ no regime supercrítico em cerca de $7\%$ a $20\%$ [cite: 16, 20]. Esse fenômeno é análogo ao efeito do feltro ereto (_fuzz_) sobre as bolas de tênis, que incrementa o arraste de pressão devido ao aumento do atrito de superfície [cite: 20].

|Topologia do Projétil|Número de Painéis / Cobertura|Geometria de Rugosidade / Costura|Número de Reynolds Crítico ($Re_{crit}$)|Coeficiente de Arraste Supercrítico ($C_d$)|
|---|---|---|---|---|
|**Bola de Golfe Padrão**|Esfera contínua|$\sim 300-400$ _dimples_ circulares ou hexagonais [cite: 18]|$\sim 0{,}5 \times 10^5\text{ a }1{,}27 \times 10^5$ [cite: 18, 21]|$0{,}20 - 0{,}25$ [cite: 21]|
|**Futebol: Tradicional (Pelada/Tango)**|32 painéis|Costuras profundas ($0{,}92\text{ mm}$ prof., $3{,}34\text{ mm}$ larg.) [cite: 27]|$\sim 2{,}2 \times 10^5 - 2{,}5 \times 10^5$ [cite: 22, 25]|$0{,}15 - 0{,}18$ [cite: 22, 25]|
|**Futebol: Jabulani**|8 painéis|Superfície com pequenas protuberâncias ranhuradas [cite: 25]|$\sim 3{,}3 \times 10^5$ (elevado) [cite: 25]|$0{,}11 - 0{,}13$ [cite: 25]|
|**Futebol: Nike Flight 2020**|4 painéis|Sulcos largos moldados ($0{,}7\text{ mm}$ prof., $5{,}7\text{ mm}$ larg.) [cite: 22]|$\sim 2{,}4 \times 10^5 - 2{,}7 \times 10^5$ [cite: 22, 24]|$0{,}18 - 0{,}22$ [cite: 22, 24]|
|**Bola de Tênis**|2 painéis unificados|Costura em borracha com cobertura de feltro (_fuzz_) [cite: 20]|Transição contínua induzida por feltro|$0{,}50 - 0{,}65$ (alto arraste de fibra) [cite: 20]|

---

Registros Editoriais e Verificação Bibliográfica Consolidada

A tabela a seguir sistematiza os registros editoriais completos das fontes científicas fundamentais utilizadas neste estudo, fornecendo os metadados necessários para verificação de autoria, periódico, volume, paginação e identificador DOI.

|Autor(es)|Título do Trabalho Citado|Veículo Editorial / Periódico|Ano|Volume (Número)|Páginas / ID|Registro DOI / URL|
|---|---|---|---|---|---|---|
|**Asai, T. & Seo, K.**|_Aerodynamic drag of modern soccer balls_|SpringerPlus [cite: 28]|2013|Vol. 2 (Art. 171) [cite: 28]|pp. 1–5 [cite: 25, 28]|[10.1186/2193-1801-2-171](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1186%2F2193-1801-2-171) [cite: 28]|
|**Bearman, P. W. & Harvey, J. K.**|_Golf Ball Aerodynamics_|The Aeronautical Quarterly [cite: 18]|1976|Vol. 27 (Nº 2) [cite: 18, 29]|pp. 112–122 [cite: 18, 29]|[10.1017/S0001925900007617](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1017%2FS0001925900007617) [cite: 18, 29]|
|**Brody, H.**|_Physics of the tennis racket_|American Journal of Physics [cite: 9, 10]|1979|Vol. 47 (Nº 6) [cite: 9, 10]|pp. 482–487 [cite: 9, 10]|[10.1119/1.11787](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1119%2F1.11787) [cite: 9, 10]|
|**Brody, H.**|_Physics of the tennis racket II: The 'sweet spot'_|American Journal of Physics [cite: 8, 9]|1981|Vol. 49 (Nº 9) [cite: 8, 9]|pp. 816–819 [cite: 8, 9]|[10.1119/1.12399](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1119%2F1.12399) [cite: 8, 9]|
|**Brody, H.**|_The sweet spot of a baseball bat_|American Journal of Physics [cite: 9, 30]|1986|Vol. 54 (Nº 7) [cite: 9, 30]|pp. 640–643 [cite: 9, 30]|[10.1119/1.14854](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1119%2F1.14854) [cite: 9, 30]|
|**Choi, J., Jeon, W.-P. & Choi, H.**|_Mechanism of drag reduction by dimples on a sphere_|Physics of Fluids [cite: 19, 31]|2006|Vol. 18 (Nº 4) [cite: 19, 31]|Art. 041702 [cite: 19, 31]|[10.1063/1.2191848](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1063%2F1.2191848) [cite: 19, 32]|
|**Cross, R.**|_The sweet spots of a tennis racquet_|Sports Engineering [cite: 7, 33]|1999|Vol. 1 (Nº 2) [cite: 7, 33]|pp. 63–78 [cite: 7, 33]|[10.1046/j.1460-2687.1999.00011.x](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1046%2Fj.1460-2687.1999.00011.x) [cite: 7, 33]|
|**Cross, R.**|_Measurements of the horizontal coefficient of restitution for a superball and a tennis ball_|American Journal of Physics [cite: 34, 35]|2002|Vol. 70 (Nº 5) [cite: 34, 35]|pp. 482–489 [cite: 35]|[10.1119/1.1450571](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1119%2F1.1450571) [cite: 34, 35]|
|**Cross, R.**|_Bounce of a spinning ball near normal incidence_|American Journal of Physics [cite: 14]|2005|Vol. 73 (Nº 10) [cite: 14]|pp. 900–905 [cite: 14]|[10.1119/1.2008299](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1119%2F1.2008299) [cite: 14]|
|**Hong, S. & Asai, T.**|_Effect of Surface Groove Structure on the Aerodynamics of Soccer Balls_|Applied Sciences [cite: 26]|2020|Vol. 10 (Nº 17) [cite: 26]|Art. 5877 [cite: 26]|[10.3390/app10175877](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.3390%2Fapp10175877) [cite: 26]|
|**Hong, S. & Asai, T.**|_Aerodynamic Differences between New and Used Soccer Balls_|Applied Sciences [cite: 16, 20]|2021|Vol. 11 (Nº 16) [cite: 16, 20]|Art. 7204 [cite: 16, 20]|[10.3390/app11167204](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.3390%2Fapp11167204) [cite: 16, 20]|
|**Mehta, R. D.**|_Aerodynamics of Sports Balls_|Annual Review of Fluid Mechanics [cite: 36, 37]|1985|Vol. 17 [cite: 36, 37]|pp. 151–189 [cite: 36, 37]|[10.1146/annurev.fl.17.010185.001055](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1146%2Fannurev.fl.17.010185.001055) [cite: 36, 37]|
|**Nathan, A. M.**|_Dynamics of the baseball–bat collision_|American Journal of Physics [cite: 6, 12]|2000|Vol. 68 (Nº 11) [cite: 6, 12]|pp. 979–990 [cite: 12]|[10.1119/1.1286119](https://www.google.com/url?sa=E&q=https%3A%2F%2Fdoi.org%2F10.1119%2F1.1286119) [cite: 6]|

---

Conclusões Integrais

A análise integrada entre a engenharia de lançadores mecânicos, a mecânica das colisões e a aerodinâmica das superfícies demonstra que a cinemática de voo dos projéteis esportivos é altamente sensível à deformação elástica na fase de aceleração e à micro-topografia da carcaça na fase de voo livre [cite: 1, 2, 19]. Em lançadores de duas rodas, a reprodutibilidade da velocidade e do _spin_ de saída é otimizada pela regulação precisa do espaçamento entre eixos sob diâmetro constante, prevenindo o deslizamento e minimizando as perdas viscoelásticas [cite: 2]. Nos impactos contra raquetes, tacos ou durante quiques superficiais, a transferência de momento linear e angular é delimitada pelos nós de vibração e pelo Centro de Percussão, assim como pelas fases transitórias de atrito (_grip-slip_) [cite: 6, 7, 14]. Finalmente, o comportamento fluido-dinâmico depende do retardo passivo da separação da camada limite; seja via rugosidade por _dimples_ ou através do volume de sulcos moldados em painéis modernos, o controle da camada limite reduz o arraste de pressão no regime supercrítico e estabiliza as trajetórias contra forças laterais oscilatórias [cite: 17, 18, 19, 24].

---

1. Tennis ball trajectories: Elements for a mechanical launcher - Fenix, [https://fenix.tecnico.ulisboa.pt/downloadFile/563345090421887/105506-Henrique-Constantino-Thesis.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Ffenix.tecnico.ulisboa.pt%2FdownloadFile%2F563345090421887%2F105506-Henrique-Constantino-Thesis.pdf)
2. Study on robotic projectile launching based on multi-factor analysis and parameter optimization - Frontiers, [https://www.frontiersin.org/journals/mechanical-engineering/articles/10.3389/fmech.2025.1707301/full](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.frontiersin.org%2Fjournals%2Fmechanical-engineering%2Farticles%2F10.3389%2Ffmech.2025.1707301%2Ffull)
3. Optimization and Improvement of Throwing Performance in Baseball Pitching Machine Using Finite Element Analysis | IntechOpen, [https://www.intechopen.com/chapters/39743](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.intechopen.com%2Fchapters%2F39743)
4. Development of New Baseball Pitching Machine with Four-Roller Throwing Mechanism, [https://www.mdpi.com/2504-3900/49/1/8](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mdpi.com%2F2504-3900%2F49%2F1%2F8)
5. Flow Visualization of Spinning and Nonspinning Soccer Balls Using Computational Fluid Dynamics - MDPI, [https://www.mdpi.com/2076-3417/10/13/4543](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mdpi.com%2F2076-3417%2F10%2F13%2F4543)
6. (PDF) Dynamics of the Baseball-Bat Collision - ResearchGate, [https://www.researchgate.net/publication/228894251_Dynamics_of_the_Baseball-Bat_Collision](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F228894251_Dynamics_of_the_Baseball-Bat_Collision)
7. The Sweet Spots of A Tennis Racket | PDF | Normal Mode | Waves - Scribd, [https://www.scribd.com/document/647930630/The-sweet-spots-of-a-tennis-racket](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F647930630%2FThe-sweet-spots-of-a-tennis-racket)
8. Brody, H. (1981) Physics of the tennis racket II: The ''sweet spot, [https://www.mindat.org/reference.php?id=5724326](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mindat.org%2Freference.php%3Fid%3D5724326)
9. Howard M. Brody - Wikipedia, [https://en.wikipedia.org/wiki/Howard_M._Brody](https://www.google.com/url?sa=E&q=https%3A%2F%2Fen.wikipedia.org%2Fwiki%2FHoward_M._Brody)
10. Effects of different tennis racket string tension on forehand stroke effect and racket dynamic impact - PMC, [https://pmc.ncbi.nlm.nih.gov/articles/PMC11734973/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpmc.ncbi.nlm.nih.gov%2Farticles%2FPMC11734973%2F)
11. Effects of different tennis racket string tension on forehand stroke effect and racket dynamic impact - Research journals - PLOS, [https://journals.plos.org/plosone/article/file?type=printable&id=10.1371/journal.pone.0317442](https://www.google.com/url?sa=E&q=https%3A%2F%2Fjournals.plos.org%2Fplosone%2Farticle%2Ffile%3Ftype%3Dprintable%26id%3D10.1371%2Fjournal.pone.0317442)
12. Umap 2010 Mcm&Icm | PDF | Collision | Oscillation - Scribd, [https://www.scribd.com/document/658671579/Umap-2010-Mcm-Icm](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F658671579%2FUmap-2010-Mcm-Icm)
13. Characterizing the performance of baseball bats - ResearchGate, [https://www.researchgate.net/publication/228955365_Characterizing_the_performance_of_baseball_bats](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F228955365_Characterizing_the_performance_of_baseball_bats)
14. Bounce of a spinning ball near normal incidence - ResearchGate, [https://www.researchgate.net/publication/228634093_Bounce_of_a_spinning_ball_near_normal_incidence](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F228634093_Bounce_of_a_spinning_ball_near_normal_incidence)
15. Grip-slip behavior of a bouncing ball - ResearchGate, [https://www.researchgate.net/publication/228585499_Grip-slip_behavior_of_a_bouncing_ball](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F228585499_Grip-slip_behavior_of_a_bouncing_ball)
16. Aerodynamic Differences between New and Used Soccer Balls - ResearchGate, [https://www.researchgate.net/publication/353695529_Aerodynamic_Differences_between_New_and_Used_Soccer_Balls](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F353695529_Aerodynamic_Differences_between_New_and_Used_Soccer_Balls)
17. Effect of Soccer Ball Panels on Aerodynamic Characteristics and Flow in Drag Crisis - MDPI, [https://www.mdpi.com/2076-3417/11/1/296](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mdpi.com%2F2076-3417%2F11%2F1%2F296)
18. Golf Ball Aerodynamics | Semantic Scholar, [https://www.semanticscholar.org/paper/Golf-Ball-Aerodynamics-Bearman-Harvey/78ec3d62d21e75102c12e4fdeb1bda36eafb05cd](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.semanticscholar.org%2Fpaper%2FGolf-Ball-Aerodynamics-Bearman-Harvey%2F78ec3d62d21e75102c12e4fdeb1bda36eafb05cd)
19. Mechanism of drag reduction by dimples on a sphere | Engineering Research, [https://research.engineering.ucdavis.edu/biosport/wp-content/uploads/sites/24/2014/06/Choi-et-al-2006-Mechanism-of-drag-reduction-by-dimples-on-a-sphere.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fresearch.engineering.ucdavis.edu%2Fbiosport%2Fwp-content%2Fuploads%2Fsites%2F24%2F2014%2F06%2FChoi-et-al-2006-Mechanism-of-drag-reduction-by-dimples-on-a-sphere.pdf)
20. Aerodynamic Differences between New and Used Soccer Balls - MDPI, [https://www.mdpi.com/2076-3417/11/16/7204](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mdpi.com%2F2076-3417%2F11%2F16%2F7204)
21. Aerodynamic Characteristics and Flow Pattern of a Golf Ball with Rotation - ResearchGate, [https://www.researchgate.net/publication/245481316_Aerodynamic_Characteristics_and_Flow_Pattern_of_a_Golf_Ball_with_Rotation](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F245481316_Aerodynamic_Characteristics_and_Flow_Pattern_of_a_Golf_Ball_with_Rotation)
22. Aerodynamics of the newly approved football for the English Premier League 2020–21 season - PMC, [https://pmc.ncbi.nlm.nih.gov/articles/PMC8100144/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpmc.ncbi.nlm.nih.gov%2Farticles%2FPMC8100144%2F)
23. On the origin of the drag force on dimpled spheres | Journal of Fluid Mechanics, [https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/on-the-origin-of-the-drag-force-on-dimpled-spheres/D2A50100C59C2E5C0505D418D0604DB4](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.cambridge.org%2Fcore%2Fjournals%2Fjournal-of-fluid-mechanics%2Farticle%2Fon-the-origin-of-the-drag-force-on-dimpled-spheres%2FD2A50100C59C2E5C0505D418D0604DB4)
24. (PDF) Aerodynamics of the newly approved football for the English Premier League 2020–21 season - ResearchGate, [https://www.researchgate.net/publication/351356725_Aerodynamics_of_the_newly_approved_football_for_the_English_Premier_League_2020-21_season](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F351356725_Aerodynamics_of_the_newly_approved_football_for_the_English_Premier_League_2020-21_season)
25. Aerodynamic drag of modern soccer balls - ResearchGate, [https://www.researchgate.net/publication/236909737_Aerodynamic_drag_of_modern_soccer_balls](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F236909737_Aerodynamic_drag_of_modern_soccer_balls)
26. (PDF) Effect of Surface Groove Structure on the Aerodynamics of Soccer Balls, [https://www.researchgate.net/publication/343851774_Effect_of_Surface_Groove_Structure_on_the_Aerodynamics_of_Soccer_Balls](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F343851774_Effect_of_Surface_Groove_Structure_on_the_Aerodynamics_of_Soccer_Balls)
27. Aerodynamic effects of dimples on soccer ball surfaces - PMC, [https://pmc.ncbi.nlm.nih.gov/articles/PMC5714554/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpmc.ncbi.nlm.nih.gov%2Farticles%2FPMC5714554%2F)
28. Aerodynamic drag of modern soccer balls - PubMed, [https://pubmed.ncbi.nlm.nih.gov/23705104/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpubmed.ncbi.nlm.nih.gov%2F23705104%2F)
29. Golf Ball Aerodynamics | Aeronautical Quarterly | Cambridge Core, [https://www.cambridge.org/core/journals/aeronautical-quarterly/article/golf-ball-aerodynamics/67FE0903DB1CC12001F1ED1B1261C4B9](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.cambridge.org%2Fcore%2Fjournals%2Faeronautical-quarterly%2Farticle%2Fgolf-ball-aerodynamics%2F67FE0903DB1CC12001F1ED1B1261C4B9)
30. The sweet spot of a baseball bat - Sci-Hub, [https://sci-hub.box/10.1119/1.14854](https://www.google.com/url?sa=E&q=https%3A%2F%2Fsci-hub.box%2F10.1119%2F1.14854)
31. Journal of Zhejiang University, [https://jzus.zju.edu.cn/article.php?doi=10.1631/jzus.A1500324](https://www.google.com/url?sa=E&q=https%3A%2F%2Fjzus.zju.edu.cn%2Farticle.php%3Fdoi%3D10.1631%2Fjzus.A1500324)
32. Effect of the surface dimples on the exit dynamics of a sphere at a, [https://ouci.dntb.gov.ua/en/works/7Xy3gdX4/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fouci.dntb.gov.ua%2Fen%2Fworks%2F7Xy3gdX4%2F)
33. The sweet spots of a tennis racquet - ResearchGate, [https://www.researchgate.net/publication/227676970_The_sweet_spots_of_a_tennis_racquet](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F227676970_The_sweet_spots_of_a_tennis_racquet)
34. Measurements of the horizontal coefficient of restitution for a superball and a tennis ball, [https://www.researchgate.net/publication/228889757_Measurements_of_the_horizontal_coefficient_of_restitution_for_a_superball_and_a_tennis_ball](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F228889757_Measurements_of_the_horizontal_coefficient_of_restitution_for_a_superball_and_a_tennis_ball)
35. Measurements of the horizontal coefficient of restitution for a superball and a tennis ball, [https://cir.nii.ac.jp/crid/1360580236911798016](https://www.google.com/url?sa=E&q=https%3A%2F%2Fcir.nii.ac.jp%2Fcrid%2F1360580236911798016)
36. Evaluation of Flight Trajectory and Unsteady Fluid Forces on Kicked, [https://www.oalib.com/paper/2991636](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.oalib.com%2Fpaper%2F2991636)
37. Wissenschaftliche Abschlussarbeiten / Topspin beim ... - ULB : Dok, [https://ulb-dok.uibk.ac.at/ulbtirolhs/content/pagetext/14668577](https://www.google.com/url?sa=E&q=https%3A%2F%2Fulb-dok.uibk.ac.at%2Fulbtirolhs%2Fcontent%2Fpagetext%2F14668577)

Citadas no relatório

37

Não citadas