### Formas Algébricas e Expressões Transcritas das Fontes

#### 1. Formulação Linear de Reissner (1946)

A teoria linear clássica de Eric Reissner para cascas esféricas rasas expressa o equilíbrio e a compatibilidade do sistema por meio de duas equações diferenciais parciais de quarta ordem acopladas para o deslocamento normal \(w(r)\) e a função de tensão de Airy \(F(r)\):

\[\nabla^4 w + \frac{1}{D R} \nabla^2 F = \frac{q}{D}\] \[\nabla^4 F - \frac{E h}{R} \nabla^2 w = 0\]

em que \(D = \frac{E h^3}{12(1-\nu^2)}\) representa a rigidez à flexão da casca, \(q(r)\) é a distribuição de carga normal aplicada e \(\nabla^2 = \frac{d^2}{dr^2} + \frac{1}{r}\frac{d}{dr}\) é o operador laplaciano bidimensional em coordenadas polares.

A solução homogênea para o deslocamento normal é obtida em termos das funções de Thomson (funções de Kelvin de ordem zero):

\[w(r) = C_1 ,\text{ber}(\lambda r) + C_2 ,\text{bei}(\lambda r) + C_3 ,\text{ker}(\lambda r) + C_4 ,\text{kei}(\lambda r)\]

onde o parâmetro de atenuação espacial \(\lambda\) é definido por \(\lambda = \frac{\sqrt{12(1-\nu^2)}}{\sqrt{R h}}\). A partir dessa solução, a força concentrada \(P\) aplicada no ápice é relacionada à deflexão pontual \(w(0)\) por:

\[P = \frac{8 D \lambda^2}{\text{kei}'(0)} w(0) \implies P \propto \frac{E h^2}{\sqrt{3(1-\nu^2)}} \frac{w}{R}\]

#### 2. Teoria Geométrica Pós-Crítica de Pogorelov (1960 / 1988)

Para o regime pós-crítico dominado pela inversão isométrica (_mirror buckling_), Pogorelov estabeleceu que a energia elástica de deformação do sistema se concentra na camada limite anelar (_Pogorelov Ridge_), obedecendo à funcional:

\[U_{\text{ridge}} = c_0 , E , h^{5/2} R^{-1/2} \delta^{5/2}\]

na qual \(\delta\) representa a profundidade de indentação no ápice e \(c_0\) é uma constante adimensional dependente do coeficiente de Poisson e das condições de contorno. A diferenciação em relação ao deslocamento \(\delta\) fornece a lei pós-crítica de força-deslocamento:

\[F(\delta) = \frac{d U_{\text{ridge}}}{d\delta} = \frac{5}{2} c_0 , E , h^{5/2} R^{-1/2} \delta^{3/2} \quad \implies \quad F(\delta) \propto E h^2 \sqrt{\frac{h}{R}} \left(\frac{\delta}{h}\right)^{1/2}\]

A largura característica da camada limite anelar escala como \(\xi \sim \sqrt{R h}\).

---

### Limites de Validade Publicados

- **Regime de Reissner**:
    
    - **Geometria de casca rasa (_Shallow Shell_)**: Ângulo de abertura reduzido (\(\theta \lesssim 30^\circ\)) ou razão entre altura do topo \(H\) e raio da base \(R\) inferior a \(1/8\).
    - **Pequenas deflexões**: \(w \ll h\) (deslocamento normal significativamente menor que a espessura da casca).
    - **Comportamento elástico-linear**: Relação de resposta estritamente proporcional, sem instabilidades geométricas ou bifurcações.
- **Regime de Pogorelov**:
    
    - **Grandes indentações**: \(h \ll \delta \ll R\) (profundidade de indentação muito superior à espessura, mas inferior ao raio global).
    - **Cascas extremamente delgadas**: \(h/R \ll 1\) (garantindo a localização da energia flexo-membranar no anel de transição sem escoamento difuso).
    - **Mecanismo de inversão isométrica**: Deformação pós-crítica caracterizada pelo espelhamento da calota apical com curvatura \(-R\).

---

### Geometria de Contato e Estado de Pressurização Prespostos

- **Teoria de Reissner**:
    
    - **Geometria de contato**: Carga pontual/concentrada no ápice ou distribuída sobre uma área infinitesimal \(q(r)\).
    - **Estado de pressurização**: Casca não pressurizada (\(p = 0\)) ou sob ação de pressões desconsideradas na formulação linear de flexão.
- **Teoria de Pogorelov**:
    
    - **Geometria de contato**: Indentador concentrado atuando na calota invertida, permitindo a livre formação do anel de inversão sem restrição de plano rígido.
    - **Estado de pressurização**: Casca não pressurizada (\(p = 0\)) ou com pressões internas insuficientes para alterar a mecânica do anel de inversão.

---

### Restrição quanto à Aplicação a Bolas Esportivas entre Placas

As expressões clássicas de Reissner e Pogorelov **não devem ser aplicadas diretamente à compressão de uma bola esportiva (como uma bola de tênis ou ping-pong) entre duas placas rígidas paralelas** sem as devidas adaptações e validações registradas na literatura:

1. **Alteração na geometria de contato**: A compressão entre placas rígidas introduz uma etapa inicial de pré-flambagem caracterizada pelo **achatamento em disco plano** de raio \(r_c \approx \sqrt{R \delta}\), apresentando uma escala de força pré-crítica \(F \propto \delta^{3/2}\). Somente após um salto de estabilidade (_snap-through_) em \(\delta_c \approx h\) é que o contato migra para uma linha anelar que coincide com o anel de Pogorelov.
2. **Efeito da pressurização interna**: Bolas esportivas reais frequentemente possuem pressurização interna (\(p > 0\)), a qual altera substancialmente as leis de escala e a rigidez do sistema quando comparadas com as teorias clássicas para cascas não pressurizadas.

---

### Comparação Estritamente Algébrica

Sem atribuir ou completar valores para as constantes adimensionais indeterminadas, a comparação das formas algébricas puras revela:

|Parâmetro / Relação|Teoria Linear de Reissner|Teoria Pós-Crítica de Pogorelov|
|:--|:--|:--|
|**Dependência com a Deflexão**|\(F(\delta) \propto \delta^1\) (Linear)|\(F(\delta) \propto \delta^{1/2}\) em termos de escala de rigidez pós-crítica (\(F = \frac{5}{2} c_0 E h^{5/2} R^{-1/2} \delta^{3/2}\))|
|**Comportamento da Rigidez (\(dF/d\delta\))**|\(\frac{dF}{d\delta} = \text{constante} \propto \frac{E h^2}{R \sqrt{1-\nu^2}}\)|\(\frac{dF}{d\delta} \propto \delta^{-1/2}\) (Rigidez decrescente com o avanço da indentação)|
|**Escala em Função da Espessura \(h\)**|\(F \propto h^2\)|\(F \propto h^{5/2}\)|
|**Escala em Função do Raio \(R\)**|\(F \propto R^{-1}\)|\(F \propto R^{-1/2}\)|
|**Constantes Adimensionais**|Determinadas analiticamente por \(\text{kei}'(0)\) e \(\nu\)|Mantida a constante indolor/indeterminada \(c_0\) da funcional variacional original|

💡 _Se quiser aprofundar, posso detalhar como a transição de instabilidade por snap-through altera o ponto de bifurcação sob compressão entre placas ou formular uma tabela detalhada com outras soluções assintóticas da literatura._