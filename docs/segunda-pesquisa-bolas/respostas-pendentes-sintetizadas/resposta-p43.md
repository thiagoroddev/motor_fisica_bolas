**Robinson & Robinson não publicam a fórmula racional \(C_L = \frac{1}{2 + 1/S}\)**. Essa expressão não consta no trabalho dos autores e **não deve ser atribuída a eles**. Em seu lugar, Robinson e Robinson propõem uma **lei saturante exponencial** dependente da velocidade angular \(\omega\).

---

### 1. Localização Exata e Equação de Robinson & Robinson (2013)

- **Publicação**: _"The motion of an arbitrarily rotating spherical projectile and its application to ball games"_, publicado no periódico _Physica Scripta_, Vol. 88, N.º 1, Artigo 018101 (2013).
- **Localização**: **Página 6**, **Equação (10)**.
- **Equação Exata**: \[C_L(\omega) = 0{,}319 \left[ 1 - \exp\left(-2{,}48 \times 10^{-3} , \omega\right) \right]\] onde \(\omega\) é a velocidade angular de rotação do projétil medida em radianos por segundo (\(\text{rad/s}\)).
- **Forma Parametrizada Equivalente**: \[C_L(\omega) = C_{L,\text{sat}} \left( 1 - e^{-\frac{\omega}{\omega_0}} \right)\] com limite assintótico máximo de saturação \(C_{L,\text{sat}} = 0{,}319\) e constante de rotação característica \(\omega_0 = \frac{1}{2{,}48 \times 10^{-3}} \approx 403{,}23 \text{ rad/s}\). Para baixas velocidades angulares (\(\omega \to 0\)), a equação se reduz à aproximação linear \(C_L(\omega) \approx 7{,}91 \times 10^{-4} , \omega\).

---

### 2. Hipóteses do Modelo de Robinson & Robinson

1. **Ortogonalidade Vetorial**: A força Magnus (\(\vec{F}_L\)) atua em uma direção estritamente perpendicular ao plano formado pelo vetor velocidade translacional (\(\vec{V}\)) e pelo vetor velocidade angular (\(\vec{\omega}\)), orientada segundo o produto vetorial \(\vec{\omega} \times \vec{V}\) (\(\sin\theta\), onde \(\theta\) é o ângulo entre \(\vec{\omega}\) e \(\vec{V}\)).
2. **Proporcionalidade Quadrática**: A magnitude da força Magnus é proporcional à densidade do ar (\(\rho\)), à área transversal da esfera (\(A = \pi R^2\)), ao quadrado da velocidade translacional (\(V^2\)) e ao coeficiente \(C_L(\omega)\).
3. **Dependência Dominante do Spin**: Na faixa de velocidades típicas de esportes de bola, o coeficiente \(C_L\) é assumido como uma função dependente primariamente de \(\omega\), exibindo fraca dependência direta da velocidade translacional \(V\) para um valor fixo de rotação.
4. **Saturação Aerodinâmica da Camada Limite**: A resposta de \(C_L\) não cresce indefinidamente, pois o deslocamento do ponto de separação da camada limite no lado avançado da esfera atinge um limite físico próximo ao ponto de estagnação frontal, impondo um teto à circulação líquida (\(C_{L,\text{sat}} = 0{,}319\)).
5. **Regime de Arrasto Subcrítico**: O coeficiente de arrasto é tratado como constante (\(C_D \approx 0{,}45\)) e o vetor \(\vec{\omega}\) mantém sua orientação espacial inalterada ao longo do voo de curta duração.

---

### 3. Domínio de Validade

- **Velocidade Angular (\(\omega\))**: \(100 \text{ rad/s} \le \omega \le 450 \text{ rad/s}\) (\(\approx 955 \text{ rpm}\) a \(4300 \text{ rpm}\)).
- **Velocidade Translacional (\(V\))**: \(25 \text{ m/s} \le V \le 50 \text{ m/s}\) (\(90 \text{ km/h}\) a \(180 \text{ km/h}\)).
- **Número de Reynolds (\(Re\))**: \(3 \times 10^3 \le Re \le 10^5\) (regime subcrítico de esferas).
- **Razão de Spin (\(S = \frac{\omega R}{V}\))**: \(S \le 0{,}5\).
- **Geometria do Projétil**: Esferas rígidas suaves ou rugosas/alveoladas (bolas de golfe, críquete, beisebol e tênis).

---

### 4. Comparação Separada com Watts–Ferrer e Sawicki et al.

#### Comparação com Watts–Ferrer

- **Formulação de Parâmetro**: Watts–Ferrer expressam o coeficiente de sustentação Magnus em função da **razão de spin adimensional** \(S = \frac{\omega R}{V}\), capturando diretamente a acoplagem entre a rotação tangencial da superfície e a velocidade do escoamento. Em contraste, Robinson & Robinson parametrizam a curva diretamente em termos de \(\omega\) em \(\text{rad/s}\), assumindo que para as velocidades operacionais esportivas a variação de \(C_L\) com \(V\) é secundária.
- **Comportamento da Curva**: Os dados e ajustes de Watts–Ferrer mostram um crescimento inicial proporcional a \(S\) que atinge uma inflexão sublinear em razões de spin mais elevadas. A curva exponencial de Robinson & Robinson transita suavemente do regime linear inicial (\(7{,}91 \times 10^{-4} \omega\)) para o patamar assintótico de \(0{,}319\), ajustando-se especificamente aos dados experimentais de Davies (1949), Briggs (1959) e Daish (1972).

#### Comparação com Sawicki et al.

- **Ajuste Racional \(C_L = \frac{1}{2 + 1/S}\)**: A expressão \(C_L(S) = \frac{1}{2 + 1/S} = \frac{S}{2S + 1}\) é uma função racional hiperbólica proposta na literatura (associada a trabalhos como Sawicki et al.) para descrever a saturação do efeito Magnus em função de \(S\).
- **Limite Assintótico**: Na fórmula racional de Sawicki et al., quando a razão de spin tende ao infinito (\(S \to \infty\)), o coeficiente tende assintoticamente a \(C_L \to 0{,}5\). Na lei exponencial de Robinson & Robinson (2013), o teto assintótico é estritamente \(C_{L,\text{sat}} = 0{,}319\).
- **Sensibilidade à Velocidade**: Enquanto \(C_L = \frac{1}{2 + 1/S}\) varia dinamicamente ao longo da trajetória à medida que a velocidade \(V\) decai devido ao arrasto (fazendo \(S\) aumentar), a Equação (10) de Robinson & Robinson mantém \(C_L(\omega)\) dependente exclusivamente da taxa de rotação instantânea \(\omega\).

---

Se desejar, posso calcular trajetórias comparativas ou plotar os gráficos de \(C_L\) comparando a lei de Robinson & Robinson com a curva de Sawicki et al.!