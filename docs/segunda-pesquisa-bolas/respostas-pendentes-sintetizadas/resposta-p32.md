### Expressões de Couturier et al. e Vella et al. para Cascas Esféricas Pressurizadas

A resposta mecânica de uma casca esférica elástica pressurizada (raio \(R\), espessura \(h\), Módulo de Young \(E\), coeficiente de Poisson \(\nu\), rigidez à flexão \(B = \frac{E h^3}{12(1-\nu^2)}\) e rigidez à extensão \(K = \frac{E h}{1-\nu^2}\)) submetida à indentação local ou compressão depende do parâmetro de pressão adimensional \(\tau\):

\[\tau = \frac{p R^2}{4 \sqrt{12(1-\nu^2)} B} = \frac{p R^2}{2 E h^2 \sqrt{\frac{1}{3}(1-\nu^2)}}\]

onde os comprimentos característicos do sistema são a escala de flexão \(\ell_b = \left( \frac{B R^2}{E h} \right)^{1/4} = \left( \frac{h^2 R^2}{12(1-\nu^2)} \right)^{1/4}\) e a escala de estiramento de membrana \(\ell_p = \sqrt{\frac{E h}{p}}\).

---

#### A. Indentação por Probe Esférica e Sonda Pontual

1. **Parâmetros de Geometria e Contato**:
    
    - **Raio/Curvatura**: Sonda esférica rígida de raio de curvatura \(R_p\) atuando sobre a casca de raio \(R\).
    - **Condições de Borda do Contato**: Para sondas pequenas (\(R_p \ll \ell_b\)), o contato é efetivamente pontual. Para sondas de tamanho finito (\(R_p \ge \ell_b\)), o contato expande-se com um raio de contato \(a_c\), combinando a deformação de achatamento Hertziano local com a deflexão global da casca.
2. **Regime de Pequena Indentação (\(w_0 \ll h\))**:
    
    - **Equação do Deslocamento Radial \(w(r)\)**: \[w(r) = - \frac{2 w_0}{\log(\lambda_- / \lambda_+)} \left[ K_0(\lambda_+^{1/2} r / \ell_b) - K_0(\lambda_-^{1/2} r / \ell_b) \right]\] onde \(\lambda_\pm = \tau \pm \sqrt{\tau^2 - 1}\) e \(K_0\) é a função de Bessel modificada de segunda espécie de ordem zero.
    - **Relação Força-Deslocamento (\(F = k_1 w_0\))**: \[k_1 = \frac{4 \pi B}{\ell_b^2} \sqrt{\tau^2 - 1}\]
    - **Limite de Baixa Pressão (\(\tau \ll 1\) ou \(p \to 0\))**: \[k_1 \approx \frac{8 B}{\ell_b^2} = \frac{4 E h^2}{\sqrt{3(1-\nu^2)} R}\] Regime governado estritamente pela flexão da parede (\(B\)), independente da pressão interna \(p\) (Limite de Reissner).
    - **Limite de Alta Pressão (\(\tau \gg 1\))**: \[k_1 \approx \frac{4 \pi B \tau}{\ell_b^2 \log(2\tau)} \approx \pi p R\] Regime dominado pela tensão prévia de membrana de Laplace (\(\sigma_\infty = \frac{p R}{2 h}\)), tornando a rigidez \(k_1\) proporcional à pressão \(p\) e ao raio \(R\), e independente do módulo de elasticidade \(E\) e da espessura \(h\).
3. **Regime de Grande Indentação (\(w_0 \gg h\))**:
    
    - **Geometria da Deformação**: Formação de um _dimple_ (calota) isometricamente invertido de Pogorelov com raio \(r_d \approx \sqrt{w_0 R}\).
    - **Relação Força-Deslocamento em Alta Pressão (\(\tau \gg 1\))**: \[F = k_2 w_0 \quad \text{onde} \quad k_2 = 2 \pi p R\] Neste regime, a rigidez em grande indentação \(k_2\) é exatamente duas vezes maior que a rigidez inicial \(k_1 = \pi p R\) devido ao rearranjo das tensões azimutais e ao trabalho mecânico do volume invertido contra a pressão.

---

#### B. Compressão por Placa Plana (Aplanamento)

1. **Parâmetros de Geometria e Contato**:
    
    - **Geometria**: Aplanamento por uma superfície plana rígida criando uma zona de contato circular de raio \(a = R \sin\alpha\), onde \(\alpha\) é o ângulo polar de contorno.
    - **Pressão Interna**: \(p\).
    - **Indentação/Deslocamento**: Deslocamento vertical \(w_0\) da placa.
2. **Distribuição da Pressão de Contato \(q(r)\)**:
    
    - A distribuição de pressão na área aplanada (\(0 \le r \le a\)) é expressa analiticamente por (Modelo de Updike–Kalnins e Essenburg): \[q(r) = p + P_c(r) = p - \frac{C_4 A_1}{R} J_0\left(k_1 \frac{r}{R}\right)\] onde \(J_0\) é a função de Bessel de primeira espécie, \(C_4\) é uma constante de acoplamento de borda e \(k_1\) é o parâmetro de Reissner.
    - **Propriedade do Centro de Contato**: No centro da zona aplanada (\(r = 0\)), \(P_c(0) \to 0\), o que implica \(q(0) \approx p\). As forças de flexão e cortante concentram-se no bordo periférico (\(r = a\)), enquanto o centro transmite diretamente a pressão interna do fluido (princípio dos tonômetros de Mackay-Marg).
3. **Relação Força-Deslocamento e Regimes**:
    
    - **Força Total**: Transmitida pela cortante de borda \(Q_0\): \[F = 2 \pi a Q_0\]
    - **Regime Pré-Flambagem**: Resposta linear suave com crescimento contínuo do raio de contato \(a\).
    - **Instabilidade / Post-Buckling**: Em cascas de baixa pressão, ocorre instabilidade de _snap-through_. Em cascas fortemente pressurizadas (\(\tau \gg 1\)), a pressão interna suprime a inversão espontânea de curvatura, exigindo forças maiores e resultando em modos de pós-flambagem com ondas perimetrais.

---

### Domínio Geométrico de Sun–Paulose

**não encontrado nas fontes deste notebook**.

_(Nota: As fontes deste notebook tratam dos modelos de Paulose et al. e Datta/Paulose et al. referentes à flambagem de cascas com manchas macias/soft spots e flutuações térmicas, bem como das formulações de Su & Sun para fendas em placas/cascas, contudo um "domínio geométrico de Sun–Paulose" não consta nos documentos carregados)._

---

### Isolamento Estrito de Geometrias e Não-Universalidade da Força de Indentação

A força de indentação **não constitui uma lei universal aplicável indiscriminadamente a qualquer bola ou casca**. A resposta mecânica depende estritamente da geometria do invólucro, do indenter e do nível de pressão:

1. **Casca Esférica**: Curvatura constante \(K = 1/R^2\). Tensão prévia isotrópica (\(\sigma_{\theta\theta} = \sigma_{\phi\phi} = \frac{p R}{2 h}\)). Rigidez isotrópica \(k_1 = \pi p R\) e \(k_2 = 2 \pi p R\) sob alta pressão.
2. **Casca Elipsoidal**: Curvaturas principais distintas (\(\kappa_1 = 1/R_1\), \(\kappa_2 = 1/R_2\)). A resposta local de pequena indentação é regida pelo raio de curvatura gaussiano local \(R_{loc} = \frac{1}{\sqrt{K}} = \sqrt{R_1 R_2}\), gerando uma rigidez de indentação local de: \[k_{1,elips} \approx \pi p R_{loc} = \pi p \sqrt{R_1 R_2}\] Em esferoides ortotrópicos e heterogêneos, a resposta na região equatorial sob alta pressão converge assintoticamente em função do raio de curvatura distensiva \(R_d\).
3. **Casca Cilíndrica**: Curvatura axial nula (\(\kappa_x = 0\)) e curvatura perimetral \(\kappa_\theta = 1/R\). Estado tensional altamente anisotrópico (\(\sigma_{\theta\theta} = \frac{p R}{h}\) e \(\sigma_{xx} = \frac{p R}{2 h}\)). A indentação local não gera a rigidez esférica isotrópica \(\pi p R\), pois a deformação se estende ao longo da calha axial formando uma faixa genicular. Para fendas axiais sob pressão, o fator de abulamento (_bulging factor_) é \(M = \sqrt{1 + 0{,}59 \lambda^2}\) com \(\lambda = [12(1-\nu^2)]^{1/4} \frac{a_c}{\sqrt{R h}}\).

---

### Dados Numéricos e Parâmetros Físicos de Bolas/Modelos nas Fontes

A tabela a seguir compila os dados numéricos, modelos e condições experimentais e computacionais publicados nas fontes deste notebook:

|Bola / Modelo Físico|Parâmetro / Variável|Valor e Unidade|Condições do Teste / Parâmetros|Localização na Fonte|Classificação do Dado|
|:--|:--|:--|:--|:--|:--|
|**Bola Pezzi (Ledragomma)**|Raio (\(R\))|\(18{,}5\text{ cm} = 0{,}185\text{ m}\)|Ambiente laboratorial, deformação estática|Vella et al. (2011), Fig. 2b, Fig. 3|Parâmetro de Modelo / Medição Experimental|
|**Bola Pezzi (Ledragomma)**|Espessura (\(h\))|\(1{,}0\text{ mm} = 0{,}001\text{ m}\)|Parede polimérica homogênea|Vella et al. (2011), Fig. 2b, Fig. 3|Medição Experimental|
|**Bola Pezzi (Ledragomma)**|Módulo de Young (\(E\))|\(2{,}3\text{ MPa}\)|Ensaio de tração / indentação|Vella et al. (2011), Fig. 2b, Fig. 3|Medição Experimental|
|**Bola Pezzi (Ledragomma)**|Pressão interna (\(p\))|\(1{,}2\text{ kPa}\) e \(5{,}4\text{ kPa}\)|Níveis de inflamento testados|Vella et al. (2011), Fig. 2b, 4a|Medição Experimental|
|**Bola Pezzi (Ledragomma)**|Velocidade de carga|\(200\ \mu\text{m/s}\) (carga) / \(1000\ \mu\text{m/s}\) (descarga)|Indentador rígido polar|Vella et al. (2011), Fig. 2b|Medição Experimental|
|**Bola de Tênis de Mesa (Ping-Pong)**|Diâmetro (\(D\)) / Raio (\(R\))|\(D = 39{,}4\text{ mm}\) (\(R = 19{,}7\text{ mm}\))|Celuloide padrão de competição|Karagiozova et al. (2012), Seção 2|Requisito de Norma / Medição|
|**Bola de Tênis de Mesa (Ping-Pong)**|Espessura da parede (\(h\))|\(0{,}38\text{ mm}\)|Parede delgada constante|Karagiozova et al. (2012), Seção 2|Medição Experimental|
|**Bola de Tênis de Mesa (Ping-Pong)**|Módulo de Young (\(E\))|\(2{,}4\text{ GPa}\)|Ensaio estático de celuloide|Karagiozova et al. (2012), Seção 2|Medição Experimental|
|**Bola de Tênis de Mesa (Ping-Pong)**|Densidade (\(\rho\))|\(1400\text{ kg/m}^3\)|Propriedade do celuloide|Karagiozova et al. (2012), Seção 2|Parâmetro de Modelo|
|**Bola de Tênis de Mesa (Ping-Pong)**|Pressão interna inicial (\(p_g\))|\(101{,}325\text{ kPa}\)|Igual à pressão atmosférica (\(p_a\))|Karagiozova et al. (2012), Seção 6, Eq. 32|Parâmetro de Modelo|
|**Bola de Tênis de Mesa (Ping-Pong)**|Velocidade de compressão estática|\(2\text{ mm/min}\)|Máquina UTM RT/10 em PMMA|Karagiozova et al. (2012), Seção 2|Medição Experimental|
|**Bola de Tênis de Mesa (Ping-Pong)**|Velocidades de impacto dinâmico|\(10\text{ a } 50\text{ m/s}\) (\(20\text{ m/s}\) e \(30\text{ m/s}\))|Aceleração por canhão de ar contra PMMA|Karagiozova et al. (2012), Seção 2, Fig. 5|Medição Experimental|
|**Bola de Tênis de Mesa (Ping-Pong)**|Diâmetro crítico de _snap-through_|\(D \approx 16{,}5\text{ mm}\) (estático) / \(22\text{ mm}\) (dinâmico max)|Contato contra placa plana de PMMA|Karagiozova et al. (2012), Seção 2|Valor Derivado|
|**Casca de Referência FEA (ABAQUS)**|Raio (\(R\)) e Espessuras (\(h\))|\(R = 1{,}0\text{ m}\); \(h = 2\text{ mm}\) e \(5\text{ mm}\)|Módulo \(E = 70\text{ GPa}\), Poisson \(\nu = 0{,}3\)|Vella et al. (2011), Fig. 2a, 3, 4a|Parâmetro de Modelo / FEA|
|**Casca de Referência FEA (ABAQUS)**|Pressões aplicadas (\(p\))|\(10^4\text{ Pa}\), \(10^5\text{ Pa}\), \(0{,}1\text{ MPa}\), \(1\text{ MPa}\), \(10\text{ MPa}\)|Faixa de inflamento numérico|Vella et al. (2011), Fig. 2a, 4a|Parâmetro de Modelo / FEA|

---

🪀 Se desejar, podemos avançar construindo um mapa comparativo dos caminhos de flambagem e barreiras energéticas para cascas esféricas submetidas a cargas combinadas de pressão e força localizada.