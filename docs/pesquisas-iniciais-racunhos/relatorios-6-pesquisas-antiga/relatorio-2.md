Análise Mecânica e Termodinâmica do Impacto Normal de Bolas Esportivas Contra Superfícies Rígidas

Mecânica Fundamental do Impacto Normal e Fundamentos Cinemáticos

O estudo do impacto normal de bolas esportivas contra superfícies maciças e rígidas constitui um domínio central da mecânica dos sólidos e da engenharia esportiva [cite: 1, 2, 3]. O comportamento dinâmico durante a colisão colinear sem rotação é caracterizado pela conversão contínua de energia cinética translacional em energia potencial elástica e deformação viscoelástica, seguida pela restituição parcial dessa energia sob a forma de velocidade de rebojo [cite: 2, 3, 4].

A grandeza cinemática fundamental para quantificar a eficiência escalar da colisão é o Coeficiente de Restituição ($e$ ou COR), definido rigorosamente como a razão entre a velocidade de afastamento ($v_f$) e a velocidade de aproximação ($v_i$) na direção normal à superfície de impacto [cite: 5, 6, 7, 8]:

$$e = \frac{v_f}{v_i}$$

Em ensaios de queda livre em campo gravitacional uniforme ($g$), onde o arrasto aerodinâmico é minimizado ou corrigido analiticamente, o coeficiente de restituição relaciona-se diretamente com a altura de lançamento ($H$) e a altura do primeiro rebojo ($h$) [cite: 8, 9, 10, 11]:

$$e = \sqrt{\frac{h}{H}}$$

A perda fracionária de energia cinética ($d_e$) associada ao impacto é expressa em função direta do quadrado do coeficiente de restituição [cite: 5, 7]:

$$d_e = 1 - e^2$$

Durante o intervalo temporal do impacto ($\tau$), a força de contato instantânea $F(t)$ acelera o centro de massa do corpo em sentido oposto ao vetor velocidade incidente [cite: 2, 4, 12]. Para um modelo simplificado de mola linear e massa concentrada, onde a rigidez ($k$) permanece constante, a equação diferencial de movimento $m \frac{d^2x}{dt^2} + k x = 0$ fornece um tempo de contato constante [cite: 12]:

$$\tau = \pi \sqrt{\frac{m}{k}}$$

A força de pico $F_0$ desenvolve-se no ponto de deformação máxima $x_{max}$, momento em que a velocidade do centro de massa é nula [cite: 7, 12]:

$$F_0 = v_i \sqrt{k m}$$

No entanto, materiais elastoméricos reais e cascas esféricas exibem um comportamento altamente não linear [cite: 2, 3, 12]. O modelo hertziano clássico para contato elástico entre uma esfera e um meio semi-infinito estabelece uma relação de força-deformação da forma $F = k_h x^{3/2}$, o que implica que o tempo de contato decresce levemente com o aumento da velocidade de impacto segundo a relação $\tau \propto v_i^{-1/5}$ [cite: 3, 4, 13, 14]. A histerese dinâmica viscoelástica gera uma assimetria curva entre a fase de compressão e a fase de restituição no diagrama de força versus deformação, sendo a área interna ao ciclo proporcional à energia mecânica dissipada sob a forma de calor e ondas elásticas secundárias [cite: 3, 12, 15].

|Tipo de Bola|Estrutura e Material Dominante|Massa ($g$)|Diâmetro ($mm$)|Velocidade Incidente ($m/s$)|Coeficiente de Restituição ($e$)|Tempo de Contato ($\tau$, $ms$)|Força de Pico ($N$)|
|---|---|---|---|---|---|---|---|
|**Golfe**|Elastômero maciço multicamadas com capa de ionômero|45.9|42.7|30.0 - 45.0|0.70 - 0.78|0.40 - 0.50|3000 - 6000|
|**Tênis de Mesa (Pré-Flambagem)**|Casca oca fina de plástico ABS / Celuloide|2.7|40.0|< 5.0|0.82 - 0.89|0.60 - 0.80|15 - 40|
|**Tênis de Mesa (Pós-Flambagem)**|Casca oca fina de plástico ABS / Celuloide|2.7|40.0|> 10.0|0.65 - 0.75|0.80 - 1.00|60 - 120|
|**Tênis (Pressurizada)**|Núcleo de borracha vulcanizada com feltro|57.5|65.0|10.0 - 30.0|0.72 - 0.76|4.00 - 5.00|300 - 800|
|**Beisebol / Softbol**|Núcleo de cortiça/fios com capa de couro|142.0 - 180.0|73.0 - 88.0|26.8 (60 mph)|0.44 - 0.52|1.00 - 1.50|4000 - 8000|
|**Futebol (Tamanho 5)**|Membrana sintética pressurizada com câmara interna|430.0|220.0|13.8 (50 km/h)|0.75 - 0.82|8.00 - 12.00|800 - 1800|
|**Squash (Ponto Amarelo,** $20^\circ\text{C}$**)**|Borracha oca sintética altamente viscoelástica|24.0|40.0|Queda livre (2.0 m)|0.35 - 0.45|2.50 - 3.50|40 - 80|
|**Squash (Ponto Amarelo,** $50^\circ\text{C}$**)**|Borracha oca sintética altamente viscoelástica|24.0|40.0|Queda livre (2.0 m)|0.60 - 0.70|2.00 - 2.50|60 - 100|

Os dados organizados sintetizam parâmetros característicos reportados na literatura experimental para ensaios contra superfícies rígidas de aço ou concreto [cite: 1, 2, 4, 5, 13, 14, 15, 16, 17, 18]. Observa-se uma dispersão substancial entre as diferentes estruturas físicas, onde a massa e a rigidez do envelope determinam as ordens de grandeza da força de pico e da duração do contato [cite: 1, 12, 19].

---

Mecânica de Bolas Pressurizadas e o Modelo de Georgallas-Landry

Em bolas compostas por membranas elastoméricas flexíveis e pressurizadas, como as de futebol, basquetebol e voleibol, a rigidez do sistema resulta do acoplamento entre a pressão manométrica interna do gás e as propriedades de deformação por cisalhamento e flexão do invólucro [cite: 4, 19, 20].

O modelo mecanístico analítico desenvolvido por Georgallas e Landry descreve detalhadamente as forças de restauração e dissipação operantes durante o impacto [cite: 19, 20]. Considerando a bola como uma casca oca esférica de raio original $R$, espessura de parede $D_W$, submetida a uma pressão interna absoluta $P_i$ e uma pressão atmosférica externa $P_0$, a pressão manométrica inicial é dada por $P_G = P_i - P_0$ [cite: 19, 20]. Quando a esfera sofre uma indentação normal de profundidade $x$, a geometria de contato gera uma projeção circular de raio $r(x)$ e área $A(x)$ descrita por [cite: 19, 20]:

$$A(x) = \pi x (2R - x)$$

O volume interno comprimido $V(x)$ reduz-se conforme a relação geométrica do calota esférica [cite: 19, 20]:

$$V(x) = \frac{4}{3}\pi R^3 - \frac{1}{3}\pi x^2 (3R - x)$$

A força de restauração total exercida pela bola sobre o plano de impacto é a soma da força gerada pela pressão do gás ($F_P$) e da força desenvolvida pelas tensões de cisalhamento na parede ($F_W$) [cite: 19, 20]. Para indentações pequenas ($x \ll R$), a força decorrente da pressão manométrica aproxima-se de uma resposta linear Hookeana [cite: 20]:

$$F_P(x) \approx 2 \pi R P_G x$$

A força de restauração da parede provém do módulo de elasticidade em cisalhamento ($G$) do material e da deformação angular na periferia da zona de contato [cite: 19, 20]:

$$F_W(x) \approx 2 \pi G D_W x$$

A rigidez efetiva total do sistema ($k_{eff}$) é dada pela soma dessas duas contribuições [cite: 19, 20]:

$$k_{eff} = 2 \pi R P_G + 2 \pi G D_W$$

Evolutivamente, o processo de deformação transiciona da fase de contato pontual inicial ($x = 0$) para um estado de compressão máxima ($x = x_{max}$), no qual a área circular $A(x)$ atinge sua extensão limite [cite: 4, 19, 20]. Durante essa fase, a força exercida sobre a placa de impacto é dominada pela pressão interna recalculada $P(x_{max})$ atuando sobre a interface plana, combinada com a reação de cisalhamento ao longo da dobra perimetral da membrana [cite: 19, 20].

A compressão do ar aprisionado durante a colisão ocorre em escalas de tempo extremamente curtas ($\sim 10\text{ ms}$), tornando as perdas térmicas para o ambiente insignificantes durante a deformação [cite: 4, 12, 20]. Assim, o comportamento termodinâmico do gás aproxima-se de um processo adiabático ou politrópico [cite: 4, 20]:

$$P(t) [V(t)]^\gamma = \text{constante}$$

Onde $\gamma \approx 1.4$ para gases diatômicos como o nitrogênio e o oxigênio [cite: 4]. Para compressões moderadas, a elevação instantânea da temperatura interna do gás pode atingir variações de até $\Delta T \approx 30^\circ\text{C}$ no instante de indentação máxima, sendo reexpandida quase totalmente durante a fase de restituição [cite: 4].

Quando uma bola pressurizada é despressurizada até a condição de pressão manométrica nula ($P_G = 0$), a rigidez pneumática $2\pi R P_G$ é eliminada [cite: 19, 20]. O mecanismo de suporte de carga passa a ser suportado unicamente pela rigidez de flexão e cisalhamento da casca [cite: 2, 19, 20]. Sob $P_G = 0$, a esfera sofre deformações de cisalhamento desproporcionalmente maiores para absorver a mesma energia cinética incidente [cite: 19, 20]. Esse incremento nas deformações do material elastomérico amplifica drasticamente as perdas histeréticas viscoelásticas, reduzindo o coeficiente de restituição para valores inferiores a $0.50$ e estendendo a duração do impacto [cite: 19, 20, 21].

|Bola Esportiva|Pressão Manométrica ($P_G$, $kPa$)|Coeficiente de Restituição ($e$)|Deformação Máxima ($x_{max}$, $mm$)|Perda de Energia Mecânica ($d_e$, %)|
|---|---|---|---|---|
|**Futebol (Oficial)**|80.0|0.81|24.5|34.4|
|**Futebol (Sub-pressurizada)**|30.0|0.72|38.2|48.2|
|**Futebol (Despressurizada)**|0.0|0.51|62.0|74.0|
|**Basquetebol (Oficial)**|55.0|0.77|18.0|40.7|
|**Basquetebol (Despressurizada)**|0.0|0.42|45.0|82.4|
|**Tênis (Pressurizada Nova)**|95.0|0.75|12.0|43.8|
|**Tênis (Despressurizada/Uso)**|0.0|0.58|21.0|66.4|

A comparação quantitativa demonstra que o aumento da pressão interna eleva monotonicamente o valor de $e$ e reduz a profundidade de indentação [cite: 19, 20, 21]. A validação do modelo de Georgallas-Landry evidencia uma concordância superior a 98.5% com dados experimentais para pressões $P_G > 25\text{ kPa}$, fornecendo valores altamente consistentes para o módulo de cisalhamento $G$ da parede dos balões esportivos [cite: 19, 20].

---

Instabilidade Estrutural e Flambagem Dinâmica em Bolas Ocas de Parede Fina

Cascas esféricas ocas não pressurizadas compostas por polímeros de alto módulo elástico, representadas tipicamente pelas bolas de tênis de mesa (construídas em resina acrilonitrila-butadieno-estireno - ABS ou celuloide), exibem instabilidades estruturais dinâmicas sob impacto normal [cite: 2, 13, 22]. A mecânica de deformação dessas estruturas diferencia-se radicalmente de esferas maciças ou membranas pressurizadas [cite: 2, 13, 22, 23].

No regime pré-flambagem, caracterizado por velocidades de impacto reduzidas ($v_i < 3.5 - 5.0\text{ m/s}$), a deformação da casca ocorre no campo elástico estável [cite: 2, 13, 24]. A zona de contato desenvolve-se como um disco plano e circular em apoio contínuo e uniforme contra a superfície rígida, no qual a calota comprimida armazena energia através de momentos flectores e tensões de membrana moderadas [cite: 2, 13].

Quando a velocidade incidente ultrapassa um limite crítico ($v_c \approx 5.0 - 5.5\text{ m/s}$), o sistema atinge a deformação normal crítica ($\delta_c$), deflagrando o fenômeno de flambagem por _snap-through_ (inversão mecânica abrupta da calota) [cite: 2, 13, 22, 24]. Experimentos de alta precisão com fotografia de alta velocidade e projeções de sombras estruturais demonstram os parâmetros fundamentais desse limiar [cite: 2, 13]:

$$\delta_c \approx 2.5 h \approx 1.0 - 1.3\text{ mm}$$

Onde $h$ é a espessura da casca ($h \approx 0.40 - 0.50\text{ mm}$) [cite: 2, 13]. Ao superar $\delta_c$, a regiao central da calota esférica perde o contato físico com a placa rígida, descolando-se e invertendo sua curvatura em direção ao interior do corpo [cite: 2, 13]. O formato geométrico da interface de contato deixa de ser um disco plano contínuo e transiciona para uma topologia anelar delimitada por uma dobra toroidal flexional (_knuckle region_) [cite: 2, 22].

Essa instabilidade altera profundamente a curva de força-deslocamento do impacto [cite: 2, 22]. No regime pós-flambagem (para deflexões $\delta > \delta_c$), ocorre uma redução na rigidez tangencial da casca, representada por uma alteração no coeficiente de compliância estrutural [cite: 2]:

$$K \approx 1.86$$

O fenômeno de flambagem dinâmica afeta diretamente o tempo de contato ($\tau$) em função da velocidade incidente [cite: 12, 13]. Enquanto em sólidos não lineares o tempo de contato decresce continuadamente com o aumento da velocidade, nas bolas de tênis de mesa o tempo de contato apresenta uma assimetria não monotônica [cite: 12, 13]:

1. **Regime Pré-Flambagem (**$v_i < v_c$**)**: O tempo de contato diminui gradualmente com o aumento de $v_i$, acompanhando o enrijecimento elástico inicial da geometria esférica [cite: 13].
2. **Regime Pós-Flambagem (**$v_i > v_c$**)**: O amolecimento estrutural induzido pelo _snap-through_ reduz a rigidez efetiva de restauração, provocando um aumento no tempo de contato à medida que $v_i$ cresce [cite: 12, 13].

A dissipação de energia mecânica durante o impacto pós-flambado não decorre apenas do amortecimento viscoelástico intrínseco do polímero [cite: 2, 22]. A rápida inversão geométrica da calota dispara modos de vibração flexional de alta frequência na casca esférica, situados na faixa de $8\text{ kHz}$ a $10\text{ kHz}$ [cite: 2]. Essas ondas vibratórias propagam-se ao longo da estrutura e aprisionam uma fração considerável da energia cinética inicial, dissipando-a sob a forma de calor e radiação acústica secundária [cite: 2, 22]. Adicionalmente, a deformação concentrada na dobra toroidal atinge deformações plásticas não recuperáveis em impactos de alta velocidade ($v_i > 20\text{ m/s}$), degradando progressivamente o coeficiente de restituição [cite: 22].

---

Influência da Velocidade de Impacto e da Temperatura nas Propriedades Viscoelásticas

A resposta dinâmica de bolas esportivas maciças, multicamadas ou de borracha vulcanizada depende criticamente da velocidade de impacto e da temperatura operacional do material [cite: 1, 5, 15, 18].

A variação da velocidade de impacto ($v_i$) induz alterações sistemáticas nas taxas de deformação ($\dot{\epsilon}$) impostas aos materiais [cite: 25]. Em bolas de golfe, que possuem uma estrutura de núcleo maciço de polibutadieno revestido por ionômeros elásticos, o aumento da velocidade incidente resulta em uma redução do coeficiente de restituição [cite: 1, 14, 17, 18]. A dependência empírica do COR com a velocidade para bolas de golfe pode ser ajustada por expressões lineares da forma $e(v_i) = e_0 - \alpha v_i$, onde $e_0 \approx 0.88$ e $\alpha \approx 0.0029\text{ s/m}$ [cite: 14, 26]. O tempo de contato segue uma lei de potência em função da velocidade de entrada [cite: 14]:

$$\tau \propto v_i^{-0.148}$$

Em bolas de beisebol e softbol, cujas estruturas internas consistem em enrolamentos densos de fios de lã sobre núcleos de cortiça, as taxas de dissipação por atrito interno e deformação irreversível são significativamente maiores [cite: 1, 5, 11]. Nos ensaios padronizados pela norma ASTM F1887 (impacto normal a $26.8\text{ m/s}$ ou $60\text{ mph}$ contra placas de aço), o coeficiente de restituição do softbol situa-se tipicamente entre $0.40$ e $0.47$, enquanto o beisebol atinge valores próximos a $0.50$ - $0.55$, demonstrando que mais de 70% a 80% da energia cinética inicial é dissipada durante a colisão [cite: 5, 11].

A temperatura ($T$) desempenha um papel determinante nos polímeros elastoméricos devido ao Princípio da Superposição Tempo-Temperatura e ao comportamento de relaxação viscoelástica [cite: 15, 27]. A resposta dinâmica do material é regida pelo módulo complexo $E^* = E' + i E''$, onde $E'$ representa o módulo de armazenamento (resposta elástica) e $E''$ o módulo de perda (resposta dissipativa) [cite: 7, 15]. A tangente de perda $\tan \delta = E'' / E'$ dita a fração de energia convertida em calor [cite: 15].

Em termos de evolução térmica, bolas de borracha sintética oca, como as de squash, exibem uma transição de desempenho acentuada à medida que a temperatura do elastômero se eleva do estado frio inicial até o regime de equilíbrio termodinâmico atingido em jogo [cite: 15, 25]. Sob temperaturas baixas ($0^\circ\text{C}$ a $20^\circ\text{C}$), o material atua próximo da sua região de transição vítrea, apresentando alta tangente de perda e baixíssima capacidade de resposta cinética [cite: 15, 25]. O aquecimento induzido pelos impactos contínuos incrementa a mobilidade segmental da cadeia polimérica, deslocando o elastômero para um estado borrachoso elástico ideal, onde o módulo de perda decresce e o coeficiente de restituição cresce de forma quase linear até se estabilizar acima de $50^\circ\text{C}$ [cite: 15, 25].

|Bola Esportiva|Temperatura de Ensaio ($^\circ\text{C}$)|Coeficiente de Restituição ($e$)|Tempo de Contato ($\tau$, $ms$)|Deformação Máxima ($x_{max}$, $mm$)|Tangente de Perda ($\tan \delta$)|
|---|---|---|---|---|---|
|**Golfe**|-0.8|0.725|0.52|8.2|0.18|
|**Golfe**|22.0|0.768|0.48|9.1|0.12|
|**Golfe**|35.9|0.784|0.45|10.0|0.09|
|**Squash (Ponto Amarelo)**|0.0|0.250|3.80|9.5|0.55|
|**Squash (Ponto Amarelo)**|20.0|0.380|3.20|12.5|0.38|
|**Squash (Ponto Amarelo)**|35.0|0.520|2.80|14.1|0.22|
|**Squash (Ponto Amarelo)**|50.0|0.660|2.30|15.8|0.11|

Os resultados experimentais comprovam que o enrijecimento por resfriamento reduz a capacidade de devolução de energia cinética, tornando a bola inelástica, enquanto o aquecimento eleva a eficiência do rebojo em todas as categorias de elastômeros [cite: 5, 15, 18, 25].

---

Metodologia e Instrumentação nos Ensaios Experimentais de Impacto

A determinação precisa dos parâmetros dinâmicos de impacto exige uma bancada experimental alinhada e instrumentada, projetada para mitigar erros sistemáticos como flexões da base, desalinhamentos angulares e interferências do arrasto aerodinâmico [cite: 1, 11].

A arquitetura completa do sistema de ensaio estrutura-se sequencialmente a partir do mecanismo de propulsão [cite: 1, 17, 22]. A bola é acelerada através de um dispositivo de lançamento controlado — seja por soltura eletromagnética em queda livre para baixas velocidades, seja por um canhão pneumático de ar comprimido com tubo de acrílico alinhado para velocidades intermediárias e elevadas [cite: 1, 22]. Imediatamente antes de atingir a meta rígida, o corpo atravessa uma zona de medição óptica equipada com barreiras laser paralelas ou sensores infravermelhos de passagem que determinam a velocidade de aproximação ($v_i$) com alta precisão [cite: 1, 11].

A colisão ocorre contra um bloco maciço de aço fundido ou acrílico rígido (PMMA), engastado sobre uma base inercial de grande massa para anular a absorção de momento linear pela estrutura de suporte [cite: 1, 5, 22]. A placa de impacto é instrumentada com células de carga piezoelétricas de quartzo posicionadas na interface inferior e sensores de filme fino piezoelétrico (PVDF) na superfície frontal [cite: 5, 17, 27]. Esses transdutores apresentam frequência natural de ressonância superior a $50\text{ kHz}$, permitindo o registro do perfil temporal da força de contato $F(t)$ com resolução na escala de microsegundos [cite: 17, 22].

Simultaneamente, uma câmera de vídeo de alta velocidade (_High-Speed Camera_) operando a taxas de amostragem entre $4,000\text{ fps}$ e $100,000\text{ fps}$, posicionada perpendicularmente ao plano de trajetória e auxiliada por iluminação contínua de painéis LED de alta potência, capta o campo de deformação do invólucro [cite: 1, 4, 13, 17]. Por meio do rastreamento de bordas digitais e análises de iluminação por sombra (_shadowgraphy_), obtém-se o perfil instantâneo do raio de contato, a profundidade de indentação máxima ($x_{max}$), e a velocidade de afastamento ($v_f$) no instante imediatamente posterior ao término da colisão [cite: 1, 13, 17].

---

Conclusões e Recomendações para a Engenharia de Equipamentos Esportivos

A análise integrada dos estudos experimentais de impacto normal fornece diretrizes fundamentais para o projeto mecânico, padronização e avaliação de desempenho de artigos esportivos:

1. **Predominância da Pressão Pneumática na Eficiência Cinemática**: Em bolas baseadas em membranas ocas flexíveis (futebol, basquetebol, tênis), a rigidez exercida pela pressão manométrica interna ($P_G$) representa o fator dominante para limitar as perdas por cisalhamento viscoelástico da parede [cite: 19, 20]. A manutenção da pressão interna nos patamares regulamentares ($P_G > 25 - 50\text{ kPa}$) assegura coeficientes de restituição elevados ($e > 0.75$) e minimiza a deformação estrutural [cite: 8, 19, 20].
2. **Mitigação e Controle da Instabilidade por Flambagem**: Em cascas finas de elevado módulo não pressurizadas (tênis de mesa), o surgimento da flambagem por _snap-through_ estabelece um limite estrutural para a transferência de energia cinética [cite: 2, 13]. Velocidades de impacto superiores ao limiar crítico ($v_c \approx 5.5\text{ m/s}$) provocam o descolamento central da calota e desviam a energia da colisão para modos vibracionais elásticos de alta frequência ($8 - 10\text{ kHz}$) [cite: 2, 13]. A modificação da espessura da parede ou a introdução de pressurização interna suave constituem soluções eficazes para deslocar $v_c$ para regimes de velocidade mais elevados [cite: 2, 12].
3. **Gerenciamento de Sensibilidade Térmica**: O controle do comportamento viscoelástico dos polímeros em função da temperatura de operação é indispensável para garantir regularidade competitiva [cite: 15, 18, 25]. Para modalidades que utilizam materiais com alta tangente de perda à temperatura ambiente (como o squash), o aquecimento prévio do corpo ou a modificação da formulação da borracha são essenciais para operar na faixa de maior eficiência de rebojo [cite: 15, 25].

---

1. Coefficient of restitution of sports balls: A normal drop test - ResearchGate, [https://www.researchgate.net/publication/260991737_Coefficient_of_restitution_of_sports_balls_A_normal_drop_test](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F260991737_Coefficient_of_restitution_of_sports_balls_A_normal_drop_test)
2. Impact of Sports Balls (Chapter 12) - Cambridge University Press & Assessment, [https://www.cambridge.org/core/books/impact-mechanics/impact-of-sports-balls/34BD7E45AFEC57AAA95146FED588EA39](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.cambridge.org%2Fcore%2Fbooks%2Fimpact-mechanics%2Fimpact-of-sports-balls%2F34BD7E45AFEC57AAA95146FED588EA39)
3. The bounce of a ball, [https://www.physics.usyd.edu.au/~cross/PUBLICATIONS/BallBounce.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.physics.usyd.edu.au%2F~cross%2FPUBLICATIONS%2FBallBounce.pdf)
4. Open questions on the impact of an inflated ball - arXiv, [https://arxiv.org/pdf/1708.01282](https://www.google.com/url?sa=E&q=https%3A%2F%2Farxiv.org%2Fpdf%2F1708.01282)
5. Ball COR - Sports Science Laboratory - Washington State University, [https://ssl.wsu.edu/glossary/cor/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fssl.wsu.edu%2Fglossary%2Fcor%2F)
6. 11.4: Surface Collisions and the Coefficient of Restitution - Engineering LibreTexts, [https://eng.libretexts.org/Bookshelves/Mechanical_Engineering/Mechanics_Map_(Moore_2nd_Edition)/11%3A_Impulse_and_Momentum_in_Particles/11.04%3A_Surface_Collisions_and_the_Coefficient_of_Restitution](https://www.google.com/url?sa=E&q=https%3A%2F%2Feng.libretexts.org%2FBookshelves%2FMechanical_Engineering%2FMechanics_Map_\(Moore_2nd_Edition\)%2F11%253A_Impulse_and_Momentum_in_Particles%2F11.04%253A_Surface_Collisions_and_the_Coefficient_of_Restitution)
7. (PDF) The coefficient of restitution for collisions of happy balls, unhappy balls, and tennis balls - ResearchGate, [https://www.researchgate.net/publication/251848794_The_coefficient_of_restitution_for_collisions_of_happy_balls_unhappy_balls_and_tennis_balls](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F251848794_The_coefficient_of_restitution_for_collisions_of_happy_balls_unhappy_balls_and_tennis_balls)
8. Bouncing ball - Wikiwand, [https://www.wikiwand.com/en/Bouncing_ball](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.wikiwand.com%2Fen%2FBouncing_ball)
9. Coefficient of Restitution Experiment | PDF | Collision | Metrology - Scribd, [https://it.scribd.com/document/619374859/Experiment-Coefficient-of-Restitution-1](https://www.google.com/url?sa=E&q=https%3A%2F%2Fit.scribd.com%2Fdocument%2F619374859%2FExperiment-Coefficient-of-Restitution-1)
10. Coefficient of Restitution Science Project - YouTube, [https://www.youtube.com/shorts/Kb4h6t9rz4E](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.youtube.com%2Fshorts%2FKb4h6t9rz4E)
11. Methods for measuring the coefficient of restitution and the spin of a ball - NIST Technical Series Publications, [https://nvlpubs.nist.gov/nistpubs/jres/34/jresv34n1p1_a1b.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fnvlpubs.nist.gov%2Fnistpubs%2Fjres%2F34%2Fjresv34n1p1_a1b.pdf)
12. Impact of sports balls with striking implements - ResearchGate, [https://www.researchgate.net/publication/263309305_Impact_of_sports_balls_with_striking_implements](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F263309305_Impact_of_sports_balls_with_striking_implements)
13. Dynamical buckling of a table-tennis ball impinging normally on a rigid target - American Physical Society, [https://link.aps.org/pdf/10.1103/PhysRevE.106.014207](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fpdf%2F10.1103%2FPhysRevE.106.014207)
14. Development and Use of One Dimensional Models of A Golf Ball | PDF - Scribd, [https://www.scribd.com/document/743110709/Development-and-use-of-one-dimensional-models-of-a-golf-ball](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F743110709%2FDevelopment-and-use-of-one-dimensional-models-of-a-golf-ball)
15. Dynamics of Squash Ball Behavior | PDF | Classical Mechanics | Physical Sciences - Scribd, [https://www.scribd.com/document/882075621/1-3531971](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F882075621%2F1-3531971)
16. Assessment of Brain Injury Risks in Youth Soccer: A Coupled Experimental-Numerical Analysis of Ball Impact - ircobi, [https://www.ircobi.org/wordpress/downloads/irc25/pdf-files/25124.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.ircobi.org%2Fwordpress%2Fdownloads%2Firc25%2Fpdf-files%2F25124.pdf)
17. Dynamic deformation behavior of a golf ball during normal impact - Kyushu University, [https://kyushu-u.elsevierpure.com/en/publications/dynamic-deformation-behavior-of-a-golf-ball-during-normal-impact/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fkyushu-u.elsevierpure.com%2Fen%2Fpublications%2Fdynamic-deformation-behavior-of-a-golf-ball-during-normal-impact%2F)
18. Ball inbound velocity against a) coefficient of restitution; b) impact duration - ResearchGate, [https://www.researchgate.net/figure/Ball-inbound-velocity-against-a-coefficient-of-restitution-b-impact-duration-c_fig1_265369802](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Ffigure%2FBall-inbound-velocity-against-a-coefficient-of-restitution-b-impact-duration-c_fig1_265369802)
19. The coefficient of restitution of pressurized balls: a mechanistic model - ResearchGate, [https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)
20. The coefficient of restitution of pressurized balls: a mechanistic model, [https://cdnsciencepub.com/doi/10.1139/cjp-2015-0378](https://www.google.com/url?sa=E&q=https%3A%2F%2Fcdnsciencepub.com%2Fdoi%2F10.1139%2Fcjp-2015-0378)
21. (PDF) The Effect of Tennis Ball Pressure on Coefficient of Restitution and Force on Hand, [https://www.researchgate.net/publication/394950330_The_Effect_of_Tennis_Ball_Pressure_on_Coefficient_of_Restitution_and_Force_on_Hand](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F394950330_The_Effect_of_Tennis_Ball_Pressure_on_Coefficient_of_Restitution_and_Force_on_Hand)
22. Dynamic Deformation Behavior of a Golf Ball during Normal Impact - ResearchGate, [https://www.researchgate.net/publication/225587960_Dynamic_Deformation_Behavior_of_a_Golf_Ball_during_Normal_Impact](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F225587960_Dynamic_Deformation_Behavior_of_a_Golf_Ball_during_Normal_Impact)
23. The coefficient of restitution of pressurized balls: a mechanistic model - Semantic Scholar, [https://www.semanticscholar.org/paper/The-coefficient-of-restitution-of-pressurized-a-Georgallas-Landry/4144f59246f6332e7ae03da03155d217b7e9ef0d](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.semanticscholar.org%2Fpaper%2FThe-coefficient-of-restitution-of-pressurized-a-Georgallas-Landry%2F4144f59246f6332e7ae03da03155d217b7e9ef0d)
24. Dynamical buckling of a table-tennis ball impinging normally on a rigid target: Experimental and numerical studies | Phys. Rev. E - APS Journals, [https://link.aps.org/doi/10.1103/PhysRevE.106.014207](https://www.google.com/url?sa=E&q=https%3A%2F%2Flink.aps.org%2Fdoi%2F10.1103%2FPhysRevE.106.014207)
25. (PDF) The dynamic behavior of squash balls - ResearchGate, [https://www.researchgate.net/publication/253254383_The_dynamic_behavior_of_squash_balls](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F253254383_The_dynamic_behavior_of_squash_balls)
26. Copyright 2001 American Association of Physics Teachers (AIP Publishing). This article may be downloaded for personal use only. - VIURRSpace, [https://www.viurrspace.ca/bitstreams/59c73ed3-fece-4b2c-8e96-a14336895139/download](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.viurrspace.ca%2Fbitstreams%2F59c73ed3-fece-4b2c-8e96-a14336895139%2Fdownload)
27. Listening to the coefficient of restitution and the gravitational acceleration of a bouncing ball | Request PDF - ResearchGate, [https://www.researchgate.net/publication/2168127_Listening_to_the_coefficient_of_restitution_and_the_gravitational_acceleration_of_a_bouncing_ball](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F2168127_Listening_to_the_coefficient_of_restitution_and_the_gravitational_acceleration_of_a_bouncing_ball)