Mecânica de Impactos Bola-Superfície e Dinâmica de Pisos Esportivos: Medições Primárias, Modelos Tribológicos e Normas de Ensaio

Compreender os fenômenos mecânicos e tribológicos que regem a interação entre uma esfera em movimento e uma superfície de impacto é fundamental para a engenharia de materiais esportivos, a biomecânica do esporte e a otimização de superfícies sintéticas e naturais [cite: 1, 2, 3]. A complexidade do impacto oblíquo reside na acoplagem entre forças normais deformacionais, forças tangenciais de atrito, complacência elástica estrutural e dissipação viscoelástica de energia [cite: 1, 2, 4].

Tribologia do Impacto Oblíquo e Mecânica de Atrito Bola-Superfície

O impacto de uma esfera contra uma superfície rígida ou complacente sob um ângulo de incidência oblíquo $(\theta_1)$ envolve a conversão e dissipação de energia cinética translacional e rotacional [cite: 1, 5]. A cinemática do impacto é descrita pelos componentes da velocidade translacional do centro de massa antes do impacto $(v_{x1}, v_{y1})$ e após o impacto $(v_{x2}, v_{y2})$, juntamente com as velocidades angulares inicial $(\omega_1)$ e final $(\omega_2)$ [cite: 1, 6].

Durante a fase de deslizamento (_slip_), a força tangencial de atrito $F(t)$ relaciona-se com a força normal $N(t)$ por meio do coeficiente de atrito cinético de escorregamento $\mu$, tal que $F = \mu N$ [cite: 1, 6]. O coeficiente de atrito aparente COF $(\mu)$ durante o impacto pode ser determinado pela razão entre o impulso tangencial total e o impulso normal total [cite: 1, 6]:

$$\mu = \frac{\int F \, dt}{\int N \, dt} = \frac{m(v_{x1} - v_{x2})}{m(v_{y1} + v_{y2})} = \frac{v_{x1} - v_{x2}}{v_{y1} + v_{y2}}$$

Quando a esfera desliza continuamente durante todo o tempo de contato, a velocidade horizontal de saída reduz-se monotonicamente conforme o ângulo de incidência aumenta, obedecendo à relação $v_{x2}/v_{x1} = 1 - \mu (1 + e_y) \tan \theta_1$, onde $e_y$ é o coeficiente de restituição normal [cite: 1].

Para descrever a recuperação de energia tangencial em impactos onde ocorre aderência (_grip_), define-se o Coeficiente de Restituição Tangencial ($e_x$) [cite: 1, 7]. Este parâmetro quantifica a razão entre a velocidade tangencial do ponto de contato da esfera ao sair da superfície e a velocidade tangencial do ponto de contato ao incidir [cite: 1, 7]:

$$e_x = -\frac{v_{x2} - R\omega_2}{v_{x1} - R\omega_1}$$

Em um modelo perfeitamente rígido sem deformação tangencial, $e_x = 0$ quando a esfera finaliza o impacto em um estado de rolamento puro sem escorregamento $(v_{x2} = R\omega_2)$ [cite: 1, 7]. Contudo, experimentos primários com esferas deformáveis de borracha, bolas de tênis e esferas de aço demonstraram que $e_x$ pode assumir valores positivos ou negativos dependendo do comportamento do material [cite: 1, 7].

Se a esfera possui complacência tangencial elástica (como o feltro de uma bola de tênis ou o invólucro de uma bola de borracha vaga), a região de contato deforma-se sob ação do cisalhamento tangencial [cite: 1, 7, 8]. A energia elástica armazenada tangencialmente é restituída no final da fase de compressão, fazendo com que o ponto inferior da esfera inverta sua direção de movimento relativo antes da separação [cite: 1, 7]. Esse fenômeno resulta em valores de $e_x > 0$ e produz uma condição de _overspinning_, na qual a velocidade periférica de rotação supera a velocidade translacional ($R\omega_2 > v_{x2}$) [cite: 1, 7].

Em ângulos de incidência íngremes (próximos à normal), o ponto de contato da esfera atinge rapidamente velocidade nula em relação à superfície, iniciando a fase de aderência (_grip_) [cite: 1]. Durante essa transição, a força de atrito $F(t)$ deixa de ser estritamente proporcional a $\mu N$ e passa a ser governada pelas oscilações elásticas do corpo de prova [cite: 1].

Medições diretas de força de atrito através de sensores piezocorrentes e fotografia estroboscópica revelam que, em bolas de borracha ocas e bolas de tênis em superfícies rugosas (como lixa de carborundo P800), a força de atrito $F(t)$ pode mudar de sinal uma ou duas vezes durante um único impacto [cite: 1, 8, 9, 10]. A equação geral para a perda total de energia cinética $\Delta E$ em um impacto oblíquo com restituição tangencial é dada por [cite: 1]:

$$\Delta E = \frac{\alpha (1 - e_x^2)}{1 + \alpha} \left( \frac{1}{2} m v_{x1}^2 \right) + \frac{1}{2} (1 - e_y^2) m v_{y1}^2$$

onde $\alpha = \frac{I_{cm}}{m R^2}$ representa o momento de inércia adimensional da esfera ($\alpha = 2/3$ para uma casca esférica fina e $\alpha = 2/5$ para uma esfera sólida uniforme) [cite: 1].

|Par Interface Bola-Superfície|Coeficiente de Atrito ($\mu$)|Restituição Normal ($e_y$)|Restituição Tangencial ($e_x$)|Fenômeno Predominante|Fonte Primária|
|---|---|---|---|---|---|
|Bola Oca de Borracha / Granito Polido|0,65 – 0,85|0,75 – 0,82|0,20 – 0,45|Aderência total com inversão dupla de força e _overspinning_|Rod Cross (2014) [cite: 1, 8]|
|Bola de Tênis Padrão / Lixa P800|0,60 – 0,75|0,72 – 0,78|0,10 – 0,30|Deformação intensa do feltro com acoplamento elástico|Rod Cross (2006) [cite: 7, 9, 10]|
|Bola Superball Sólida / Granito Polido|0,20 – 0,30|0,88 – 0,92|0,60 – 0,80|Restituição tangencial elevadíssima sem escorregamento prolongado|Rod Cross (2014) [cite: 1, 8]|
|Esfera de Aço / Superfície Elástica Polimérica|0,12 – 0,18|0,92 – 0,96|0,70 – 0,85|Comportamento predominantemente elástico rígido|Rod Cross (2019) [cite: 7]|
|Esfera Uniforme / Gramado Sintético Complacente|0,40 – 0,55|0,50 – 0,65|-0,10 – 0,15|Múltiplas fases de _slip-stick_ dependendo da rigidez do polímero|IMA J. Appl. Math [cite: 5]|

Cinemática do Rolamento e Resistência ao Rolamento

Quando uma esfera entra em regime de rolamento puro sem escorregamento relativo ($v_x = R\omega$), a força oposta ao movimento translacional deixa de ser o atrito de deslizamento e passa a ser a resistência ao rolamento ($F_{rolling}$) [cite: 3, 4, 11]. A resistência ao rolamento é causada primariamente por perdas por histerese viscoelástica no material da esfera, na superfície de suporte, ou em ambos [cite: 4, 11]. Conforme a esfera avança, o material na parte frontal da área de contato sofre compressão, enquanto o material na parte traseira sofre descompressão [cite: 4, 11]. Devido ao amortecimento interno do polímero ou da grama sintética, a curva de tensão durante a compressão encontra-se acima da curva durante a expansão [cite: 2, 4]. Isso desloca a distribuição de pressão normal em relação ao centro de massa do corpo de prova, gerando um momento oposto ao torque de rotação [cite: 4].

A força de resistência ao rolamento é expressa linearmente pela relação [cite: 3]:

$$F_{rolling} = \mu_{rolling} N$$

onde $\mu_{rolling}$ é o coeficiente adimensional da resistência ao rolamento [cite: 3, 11]. Os parâmetros dominantes em medições primárias de resistência ao rolamento incluem a profundidade de indentação normativa (diretamente proporcional à deformação vertical do piso ou do preenchimento granulométrico), a viscoelasticidade dos polímeros (matrizes elastoméricas com alta $\tan \delta$ aumentam significativamente a perda de energia por ciclo de rotação) e a carga normal perpendicular (o aumento do peso aumenta a área de contato elíptica/circular segundo a teoria de Hertz e expande o volume de material submetido a ciclos de deformação histerética) [cite: 3, 4, 11].

Sistemas de preenchimento (_infill_) sintético, como grânulos de borracha SBR ou EPDM em gramados artificiais, elevam a resistência ao rolamento em relação aos gramados naturais bem compactados [cite: 12, 13, 14]. O rolamento em gramados esportivos é avaliado experimentalmente por rampas de lançamento padronizadas (como o _FIFA Test Method 02_), nas quais mede-se a distância total percorrida pela esfera sob aceleração inicial puramente gravitacional [cite: 13].

Comportamento Mecânico Vertical e Normas de Ensaio de Pisos Esportivos

A caracterização biomecânica e física de pavimentos esportivos _indoor_ e _outdoor_ é rigidamente regulamentada por normas europeias (EN) e internacionais (FIFA, ITF, FIBA, WSF) [cite: 13, 15, 16, 17]. Essas normas focam em três respostas mecânicas verticais fundamentais: absorção de impacto (redução de força), deformação vertical e restituição de altura de quique de bola [cite: 14, 15, 16, 18].

O ensaio para determinação da Redução de Força (_Force Reduction_ - $FR$) é padronizado pela norma EN 14808 (e _FIFA Test Method 03_ / EN 14904) utilizando o aparelho denominado Atleta Artificial de Stuttgart (_Stuttgart Artificial Athlete_) [cite: 12, 14, 16]. O equipamento consiste em uma massa cadente de $20,0 \pm 0,1\text{ kg}$, uma mola helicoidal de aço com rigidez $k = 2000 \pm 100\text{ N/mm}$ posicionada entre a massa e o pé de ensaio, um pé de ensaio circular de base plana com diâmetro de $70\text{ mm}$ com articulação esférica e uma célula de carga piezoresistiva de alta frequência, liberado de uma altura de queda livre padronizada de $55,0 \pm 0,2\text{ mm}$ [cite: 14].

A Redução de Força $FR$ (porcentagem de absorção de choque em relação a um piso de concreto rígido padrão) é calculada diretamente pela equação:

$$FR = \left( 1 - \frac{F_{max, piso}}{F_{max, concreto}} \right) \times 100\%$$

onde $F_{max, concreto}$ é a força de pico teórica/calibrada obtida sobre o bloco de concreto de referência (aproximadamente $6,6\text{ kN}$) e $F_{max, piso}$ é a força máxima registrada durante o impacto no piso esportivo [cite: 14].

A deformação vertical máxima sob impacto dinâmico é medida simultaneamente ou via protocolo dedicado conforme a norma EN 14809 [cite: 14, 16, 18]. Utilizando transdutores de deslocamento linear indutivo/variável (LVDT) posicionados lateralmente à sapata de impacto do Atleta Artificial, a deformação do piso ($VD$) é registrada em milímetros [cite: 14]. A norma categoriza as superfícies esportivas em área-elásticas (Classes A1 a A4, que distribuem a deformação por uma grande área em torno do ponto de impacto, como pisos de madeira maciça sustentados por barrotes flexíveis), ponto-elásticas (Classes P1 a P3, cuja deformação é estritamente localizada no ponto de aplicação de carga, como revestimentos de poliuretano ou vinil) e combinadas/mistas (Classes C1 a C4 e M1 a M4, combinando subestrutura área-elástica com acabamento ponto-elástico) [cite: 15, 16].

O ensaio EN 12235 especifica o método de determinação da restituição vertical da bola [cite: 15, 16, 18]. Uma bola oficial de basquetebol (para pisos _indoor_ multiuso) ou de futebol (para ensaios de campo) é solta gravitacionalmente de uma altura padrão de $1,80 \pm 0,01\text{ m}$ (medida da parte inferior da bola até a superfície) [cite: 19]. A altura do quique ($h_{piso}$) é aferida por análise acústica do tempo de voo entre o primeiro e o segundo impacto ou por rastreamento óptico [cite: 20]. O valor de Rebound Relativo ($BR$) é dado por [cite: 18, 20]:

$$BR = \left( \frac{h_{piso}}{h_{concreto}} \right) \times 100\%$$

A norma exige que pisos multiuso _indoor_ apresentem $BR \ge 90\%$ em relação ao piso de concreto rígido [cite: 15, 18, 19, 20].

|Norma de Ensaio|Parâmetro Avaliado|Equipamento / Procedimento|Requisito da Norma EN 14904 (Indoors)|Requisito FIFA Quality / Quality Pro (Fut. Sintético)|
|---|---|---|---|---|
|**EN 14808 / FIFA 03**|Redução de Força (Absorção de Impacto)|Atleta Artificial de Stuttgart (massa de $20\text{ kg}$, $h=55\text{ mm}$)|$25\% \le FR \le 75\%$ (Classes P1 a P3; A1 a A4) [cite: 16, 18]|FIFA Quality: $55\% – 70\%$<br>FIFA Quality Pro: $60\% – 70\%$ [cite: 12, 21]|
|**EN 14809 / FIFA 04**|Deformação Vertical|Transdutores LVDT em torno do Atleta Artificial|Ponto-elástico: $\le 3,5\text{ mm}$<br>Área-elástico: $1,5\text{ mm} \le VD \le 5,0\text{ mm}$ [cite: 16, 18]|FIFA Quality: $4,0\text{ mm} \le VD \le 10,0\text{ mm}$<br>FIFA Quality Pro: $4,5\text{ mm} \le VD \le 9,0\text{ mm}$ [cite: 12]|
|**EN 12235 / FIFA 01**|Restituição Vertical da Bola|Queda livre a $1,80\text{ m}$ (Basquete/Futebol)|$BR \ge 90\%$ da altura obtida no concreto [cite: 15, 18, 19, 20]|FIFA Quality: $0,60\text{ m} \le h \le 1,00\text{ m}$<br>FIFA Quality Pro: $0,65\text{ m} \le h \le 1,00\text{ m}$ [cite: 21]|
|**EN 13036-4**|Atrito / Slip Resistance|Pêndulo de Atrito Britânico (_TRRL Pendulum_)|Valor de ensaio entre 80 e 110 unidades BPN em seco [cite: 16, 18]|N/A (Mede-se Resistência Rotacional com FIFA 06: $30 - 50\text{ Nm}$) [cite: 12, 13]|
|**EN 1569**|Cargas de Rolamento|Roda metálica móvel aplicada com força estática|Carga mínima $1500\text{ N}$; Deformação residual $< 0,5\text{ mm}$ [cite: 18, 20, 22]|N/A|

Classificação da Velocidade da Superfície e Modelagem ITF (Court Pace Rating)

A Federação Internacional de Tênis (ITF) desenvolveu um método normativo rigoroso (ITF CS 01/02) para quantificar a "velocidade" de uma quadra de tênis [cite: 23, 24]. Historicamente, utilizava-se apenas o _Surface Pace Rating_ ($SPR = 100(1 - \mu)$) [cite: 6]. Contudo, pesquisas do _ITF Technical Centre_ demonstraram que a percepção do atleta sobre a velocidade da quadra não depende exclusivamente da desaceleração horizontal, mas também do coeficiente de restituição vertical da bola, o qual altera a altura do quique e a trajetória subsequente [cite: 6, 24].

O procedimento experimental utiliza um canhão pneumático de projeção de esferas acoplado a cronômetros de barreira de luz infravermelha de alta precisão [cite: 6, 23, 25, 26]. As bolas de teste aprovadas são disparadas contra o piso sob uma velocidade de incidência de $30 \pm 2\text{ m/s}$ e um ângulo de incidência de $16 \pm 2^\circ$ em relação à horizontal [cite: 23, 26].

As equações fundamentais derivadas para o cálculo do _Court Pace Rating_ são [cite: 23, 26]:

1. **Coeficiente de Atrito Dinâmico (**$\mu$**)**: $$\mu = \frac{v_{ix} - v_{fx}}{v_{iy}(1 + e)}$$
2. **Coeficiente de Restituição Normal (**$e$**)**: $$e = \frac{v_{fy}}{v_{iy}}$$
3. **Ajuste de Restituição pela Temperatura Média da Bola (**$e_T$**)**: Como a pressão interna da bola de tênis varia drasticamente com a temperatura ambiente e do material, aplica-se uma correção térmica padronizada para $23^\circ\text{C}$ [cite: 23, 26]: $$e_T = e + c(23 - T)$$ onde $T$ é a temperatura medida da bola em $^\circ\text{C}$ e $c = 0,003 / ^\circ\text{C}$ é o coeficiente de dilatação térmica do ar interior/borracha [cite: 23, 26, 27].
4. **Fórmula Consolidada do Court Pace Rating (**$CPR$**)**: $$CPR = 100(1 - \mu) + a(b - e_T)$$ onde $a = 150$ representa a constante de percepção de ritmo do jogador e $b = 0,81$ é a média global do COR para todas as superfícies aprovadas [cite: 23, 25, 26, 27]. A fórmula expandida assume a forma:

$$CPR = 100(1 - \mu) + 150(0,81 - e_T)$$

É fundamental distinguir o **Court Pace Rating (CPR)** do **Court Pace Index (CPI)** [cite: 25, 27]. O CPR é obtido via protocolo de ensaio normalizado ITF CS 01/02 usando equipamentos estáticos (como o Sestee ou Sprite) em amostras de piso em laboratório ou quadras vazias, com bolas disparadas sem rotação inicial [cite: 6, 25, 27, 28]. Em contrapartida, o CPI é calculado em tempo real durante partidas oficiais através do rastreamento por câmeras Hawk-Eye, capturando o impacto de golpes reais contendo rotações severas (_topspin_ e _backspin_) sob condições microclimáticas variáveis de arena [cite: 25, 27].

|Categoria ITF|Classificação da Quadra|Faixa de Valores CPR|Exemplos Típicos de Superfícies Esportivas|Comportamento Tribológico Típico|
|---|---|---|---|---|
|**Categoria 1**|Lenta (_Slow_)|$0 – 29$|Saibro natural (_Clay_), saibro sintético e minerais não agregados [cite: 6, 24]|Elevado COF ($\mu \approx 0,65 - 0,75$) e elevado COR ($e \approx 0,85 - 0,90$) [cite: 6]|
|**Categoria 2**|Média-Lenta (_Medium-Slow_)|$30 – 34$|Resinas acrílicas texturizadas macias, algumas carpetes [cite: 24]|COF moderadamente alto ($\mu \approx 0,58 - 0,64$)|
|**Categoria 3**|Média (_Medium_)|$35 – 39$|Revestimentos acrílicos sobre asfalto/concreto (_Hard court_ padrão) [cite: 24]|COF e COR equilibrados ($\mu \approx 0,50 - 0,57; e \approx 0,80 - 0,82$) [cite: 6]|
|**Categoria 4**|Média-Rápida (_Medium-Fast_)|$40 – 44$|Grama artificial com _infill_, resinas acrílicas lisas [cite: 24]|COF moderado a baixo ($\mu \approx 0,42 - 0,49$)|
|**Categoria 5**|Rápida (_Fast_)|$\ge 45$|Grama natural (e.g., Wimbledon), carpetes sintéticos lisos [cite: 24]|Baixo COF ($\mu \approx 0,30 - 0,40$) e menor COR ($e \approx 0,72 - 0,77$) [cite: 6]|

Mecânica de Impacto Normal e Colisões Bola-Bola e Bola-Implemento

O estudo do impacto normal não-oblíquo fornece as bases constitutivas para a dissipação interna e resposta de força elástica de corpos esféricos [cite: 2]. Em um impacto ortogonal simples contra uma barreira rígida, a força de compressão $F$ apresenta uma resposta Hertziana não-linear [cite: 2]. A fase de compressão (carregamento) é modelada por [cite: 2]:

$$F_{compressão}(x) = k_1 x^n$$

onde $x$ é a deformação do centro de massa e $n$ é o expoente estrutural (tipicamente $n \approx 1,5$ para contato Hertziano puro ou $n \approx 1,1 - 1,4$ para bolas estruturadas) [cite: 2]. Durante a fase de expansão (descarregamento), a energia é restituída ao longo de uma trajetória de força inferior devido à dissipação viscoelástica [cite: 2]:

$$F_{expansão}(x) = k_3 x^p$$

A integração das trajetórias de força em relação à deformação fornece a área contida no ciclo de histerese mecânica [cite: 2]. A partir disso, demonstra-se analiticamente que o Coeficiente de Restituição Normal ($e_y$ ou $COR$) relaciona-se diretamente com os expoentes das curvas de força por [cite: 2]:

$$e_y^2 = \frac{n + 1}{p + 1}$$

Alternativamente, a modelagem contínua utiliza elementos viscoelásticos em paralelo (Modelo de Kelvin-Voigt), incorporando uma constante de amortecimento do painel amortecedor (_dashpot_) $k_D$ [cite: 2, 9]:

$$F(y, \dot{y}) = k_2 y + k_D \frac{dy}{dt}$$

onde $y$ é a compressão relativa e $k_D$ introduz a dependência da taxa de deformação na dissipação de energia [cite: 2].

Em esportes onde a esfera colide com um objeto móvel (como raquetes de tênis ou tacos de beisebol) ou entre duas esferas, a transferência de momento linear e angular exige o cálculo da massa efetiva $M_e$ do implemento no ponto exato de impacto [cite: 2]:

$$M_e = \frac{M}{1 + \frac{M b^2}{I_{cm}} + \frac{M R^2}{I_y}}$$

onde $M$ é a massa total do implemento, $b$ é a distância entre o ponto de impacto e o centro de massa do implemento, $I_{cm}$ é o momento de inércia em relação ao centro de massa e $I_y$ é o momento de inércia polar em relação ao eixo longitudinal de empunhadura [cite: 2].

A velocidade de saída da esfera $v_2$ após uma colisão frontal com um implemento em movimento (velocidade inicial $V_1$) ou estático ($V_1 = 0$) é expressa pelo Fator de Quique (_Bounce Factor_ $q$) [cite: 2]:

$$q = \frac{e - m/M_e}{1 + m/M_e}$$

$$v_2 = (1 + q) V_1 + q v_1$$

Nas colisões diretas entre duas bolas idênticas (como no bilhar), a massa efetiva simplifica-se para a massa real do corpo e a massa reduzida do sistema é dada por $\mu_m = m_1 m_2 / (m_1 + m_2)$ [cite: 2]. A preservação do momento tangencial depende da rugosidade superficial e do coeficiente de atrito estático interfacial, gerando transferência de rotação do corpo incidente para o corpo alvo proporcional ao atrito dinâmico [cite: 1, 2].

Conclusões e Integração Sistêmica

A física dos impactos bola-superfície revela um sistema altamente acoplado no qual as propriedades tribológicas locais (atrito dinâmico, rugosidade e elastômeros superficiais) interagem com o comportamento biomecânico e estrutural global da superfície (redução de força e deformação vertical) [cite: 1, 2, 14, 16].

A ocorrência de rotação acentuada (_overspinning_) e a inversão da força de atrito durante o impacto são consequências diretas da complacência elástica tangencial do material e da recuperação do Coeficiente de Restituição Tangencial ($e_x$) [cite: 1, 7]. Paralelamente, os equipamentos padronizados pelas normas internacionais — como o Atleta Artificial de Stuttgart (EN 14808) e os canhões de projeção normalizados (ITF CS 01/02 e FIFA Test Methods) — traduzem esses coeficientes primários de restituição e atrito em parâmetros operacionais diretamente aplicáveis à certificação de infraestruturas esportivas [cite: 12, 13, 14, 23].

A integração entre modelos de histerese Hertziana ($F = k x^n$), massa efetiva ($M_e$) e dinâmicas de transição _slip-stick_ permite projetar superfícies sintéticas e equipamentos otimizados, combinando desempenho esportivo previsível e proteção à integridade física dos atletas [cite: 2, 5, 15, 16].

---

1. Measuring Rubber Ball Motion Dynamics | PDF | Friction | Force - Scribd, [https://www.scribd.com/document/673944605/RubberBall](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F673944605%2FRubberBall)
2. Impact of sports balls with striking implements - ResearchGate, [https://www.researchgate.net/publication/263309305_Impact_of_sports_balls_with_striking_implements](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F263309305_Impact_of_sports_balls_with_striking_implements)
3. Rolling friction - Physics High School - NewPathWorksheets.com, [https://newpathworksheets.com/physics/high-school/forces-and-motion-2051?dictionary=rolling+friction&did=1130](https://www.google.com/url?sa=E&q=https%3A%2F%2Fnewpathworksheets.com%2Fphysics%2Fhigh-school%2Fforces-and-motion-2051%3Fdictionary%3Drolling%2Bfriction%26did%3D1130)
4. Rolling resistance - Wikipedia, [https://en.wikipedia.org/wiki/Rolling_resistance](https://www.google.com/url?sa=E&q=https%3A%2F%2Fen.wikipedia.org%2Fwiki%2FRolling_resistance)
5. Analysis of point-contact models of the bounce of a hard spinning ball on a compliant frictional surface | IMA Journal of Applied Mathematics | Oxford Academic, [https://academic.oup.com/imamat/article/88/3/498/7235664](https://www.google.com/url?sa=E&q=https%3A%2F%2Facademic.oup.com%2Fimamat%2Farticle%2F88%2F3%2F498%2F7235664)
6. Measurement of the speed and bounce of tennis courts - ResearchGate, [https://www.researchgate.net/publication/228919305_Measurement_of_the_speed_and_bounce_of_tennis_courts](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F228919305_Measurement_of_the_speed_and_bounce_of_tennis_courts)
7. (PDF) Effect of topspin on the apparent speed of a tennis court - ResearchGate, [https://www.researchgate.net/publication/330849036_Effect_of_topspin_on_the_apparent_speed_of_a_tennis_court](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F330849036_Effect_of_topspin_on_the_apparent_speed_of_a_tennis_court)
8. Modelling of tennis ball impacts on a rigid surface - ResearchGate, [https://www.researchgate.net/publication/245386806_Modelling_of_tennis_ball_impacts_on_a_rigid_surface](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Fpublication%2F245386806_Modelling_of_tennis_ball_impacts_on_a_rigid_surface)
9. Equations and Parameters of a Bouncing Tennis-Ball for Virtual Reality Environments - reposiTUm, [https://repositum.tuwien.at/bitstream/20.500.12708/187006/1/Riepl%20Daniel%20-%202023%20-%20Equations%20and%20Parameters%20of%20a%20Bouncing%20Tennis-Ball%20for...pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Frepositum.tuwien.at%2Fbitstream%2F20.500.12708%2F187006%2F1%2FRiepl%2520Daniel%2520-%25202023%2520-%2520Equations%2520and%2520Parameters%2520of%2520a%2520Bouncing%2520Tennis-Ball%2520for...pdf)
10. Fig. 4. A ball spinning counterclockwise when dropped vertically onto... - ResearchGate, [https://www.researchgate.net/figure/A-ball-spinning-counterclockwise-when-dropped-vertically-onto-the-strings-of-a-horizontal_fig4_228634093](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.researchgate.net%2Ffigure%2FA-ball-spinning-counterclockwise-when-dropped-vertically-onto-the-strings-of-a-horizontal_fig4_228634093)
11. Study on the Influence of Rock Shape on Rolling Distance - MDPI, [https://www.mdpi.com/2076-3417/13/20/11351](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.mdpi.com%2F2076-3417%2F13%2F20%2F11351)
12. US20240167232A1 - New material for infill manufacturing in artificial turf systems - Google Patents, [https://patents.google.com/patent/US20240167232A1/de](https://www.google.com/url?sa=E&q=https%3A%2F%2Fpatents.google.com%2Fpatent%2FUS20240167232A1%2Fde)
13. FIFA Natural Playing Surfaces Manual | PDF | Force | Accelerometer - Scribd, [https://www.scribd.com/document/970665213/FIFA-Quality-Programme-for-Natural-Playing-Surface-En](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F970665213%2FFIFA-Quality-Programme-for-Natural-Playing-Surface-En)
14. Influence of Compound Formulation on the Mechanical Response of Prefabricated Athletics Tracks - POLITesi, [https://www.politesi.polimi.it/bitstream/10589/261472/4/2026_07_Renda_Tesi.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.politesi.polimi.it%2Fbitstream%2F10589%2F261472%2F4%2F2026_07_Renda_Tesi.pdf)
15. Taraflex - gerflor.asia, [https://www.gerflor.asia/sites/web_asia_b2b/files/2023-12/GUIDE%20SPORT%20GB_BV.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.gerflor.asia%2Fsites%2Fweb_asia_b2b%2Ffiles%2F2023-12%2FGUIDE%2520SPORT%2520GB_BV.pdf)
16. Specification and Test Methods for Squash Flooring, [https://www.worldsquash.sport/wp-content/uploads/2026/06/260206_Specification-and-Test-Methods-for-Squash-Flooring-V2.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.worldsquash.sport%2Fwp-content%2Fuploads%2F2026%2F06%2F260206_Specification-and-Test-Methods-for-Squash-Flooring-V2.pdf)
17. Foundations for Peak Performance - Gerflor, [https://www.gerflor.au/sites/web_au_b2b/files/2024-09/Sports-Whitepaper-CT-35603-FINAL.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.gerflor.au%2Fsites%2Fweb_au_b2b%2Ffiles%2F2024-09%2FSports-Whitepaper-CT-35603-FINAL.pdf)
18. UNI EN 14904 Sports Surface Standards | PDF | Humidity | Mechanical Engineering - Scribd, [https://www.scribd.com/document/959593070/EN14904-English-CE-marking-sport-parquet](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F959593070%2FEN14904-English-CE-marking-sport-parquet)
19. EN 14904 Sports Hall Flooring UK: Compliance Guide 2026 - RubberCo, [https://rubberco.co.uk/pages/en-14904-sports-hall-flooring-uk-compliance-guide](https://www.google.com/url?sa=E&q=https%3A%2F%2Frubberco.co.uk%2Fpages%2Fen-14904-sports-hall-flooring-uk-compliance-guide)
20. EN 14904: Performance Criteria and Requirements - ASET Services, [https://asetservices.com/wp-content/uploads/2022/12/EN-001_perfcrit.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fasetservices.com%2Fwp-content%2Fuploads%2F2022%2F12%2FEN-001_perfcrit.pdf)
21. Sport Science - IPLeiria, [https://www.ipleiria.pt/esecs/wp-content/uploads/sites/15/2019/10/Sport_Science_Final_WEB.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.ipleiria.pt%2Fesecs%2Fwp-content%2Fuploads%2Fsites%2F15%2F2019%2F10%2FSport_Science_Final_WEB.pdf)
22. INDOOR SPORTS - Tarkett, [https://media.tarkett.com/docs/BR_INT_BD_B2B_Catalogue_2017_12_Indoor_Sports_001.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fmedia.tarkett.com%2Fdocs%2FBR_INT_BD_B2B_Catalogue_2017_12_Indoor_Sports_001.pdf)
23. Test Report, [https://s0b8fc3e8c0738431.jimcontent.com/download/version/1610456683/module/7282062659/name/Pr%C3%BCfbericht%20Tennis%20ITF%203.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fs0b8fc3e8c0738431.jimcontent.com%2Fdownload%2Fversion%2F1610456683%2Fmodule%2F7282062659%2Fname%2FPr%25C3%25BCfbericht%2520Tennis%2520ITF%25203.pdf)
24. Tennis Balls | PDF | Weighing Scale | Calibration - Scribd, [https://www.scribd.com/document/243159783/tennis-balls](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.scribd.com%2Fdocument%2F243159783%2Ftennis-balls)
25. Court Pace Index Explained - How Hawkeye Measures The Speed of a Tennis Court, [https://www.perfect-tennis.com/court-pace-index-explained/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.perfect-tennis.com%2Fcourt-pace-index-explained%2F)
26. ITF Approved Tennis Balls, Classified Surfaces & Recognised Courts 2011, [https://s25ce72f6afe8ee8f.jimcontent.com/download/version/1309961139/module/5199935409/name/Approved%20balls%20and%20classified%20surfaces.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fs25ce72f6afe8ee8f.jimcontent.com%2Fdownload%2Fversion%2F1309961139%2Fmodule%2F5199935409%2Fname%2FApproved%2520balls%2520and%2520classified%2520surfaces.pdf)
27. Tennis Court Surfaces and Court Speeds - Perfect Tennis, [https://www.perfect-tennis.com/tennis-court-surfaces-and-court-speeds/](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.perfect-tennis.com%2Ftennis-court-surfaces-and-court-speeds%2F)
28. ITF APPROVED TENNIS BALLS, CLASSIFIED SURFACES & RECOGNISED COURTS A GUIDE TO PRODUCTS & TEST METHODS, [https://www.itftennis.com/media/14104/2025-technical-booklet.pdf](https://www.google.com/url?sa=E&q=https%3A%2F%2Fwww.itftennis.com%2Fmedia%2F14104%2F2025-technical-booklet.pdf)

Citadas no relatório

28

Não citadas

6