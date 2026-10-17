### Confirmação da Configuração Geométrica
O modelo teórico, numérico e experimental desenvolvido por Vella et al. considera uma **carregamento concentrado por ponta/indentador pontual** atuando no polo de uma casca esférica pressurizada, e **NÃO** uma compressão entre duas placas paralelas rígidas. 
* **Modelagem Teórica/Numérica:** A força \\(F\\) é pontual no polo (\\(r=0\\)), introduzida como uma carga concentrada descrita pela função delta de Dirac \\(\frac{F}{2\pi r}\delta(r)\\).
* **Realização Experimental:** Utiliza-se um indentador de ponta hemisférica rígida com raio \\(R_{ind} \approx 3\text{ mm}\\). Como \\(R_{ind}\\) é muito menor que a escala lateral de deformação da casca (\\(\sim 3\text{ cm}\\)), a zona de contato é restrita e a resposta converge para a solução teórica de força pontual concentrada.

---

### Geometria, Pressão e Equações Governamentais
* **Geometria:** Casca esférica fina de raio indeformado \\(R\\), espessura de parede \\(h\\), módulo de Young \\(E\\) e coeficiente de Poisson \\(\nu\\).
* **Rigidezes de Parede:**
  * Rigidez à flexão: \\(B = \frac{E h^3}{12(1-\nu^2)}\\).
  * Rigidez ao estiramento (no plano): \\(C = E h\\).
* **Pressão Interna:** Pressão diferencial interna constante \\(p\\). No estado inflado não perturbado sem carga (\\(F=0\\)), a casca assume uma tensão isotrópica uniforme no plano dada por:
  \\[\sigma_{\theta\theta} = \sigma_{rr} = \sigma_\infty = \frac{p R}{2}\\]
* **Equações Governamentais (Cascas Rasas com Simetria Axial):**
  \\[\begin{aligned}
  B \nabla^4 w - \frac{1}{r} \frac{d}{dr}\left( \psi \frac{dw}{dr} \right) + \frac{1}{R}\nabla^2 \psi &= p - \frac{F}{2\pi r} \delta(r) \quad &\text{[Eq. 1 / Eq. 2.1]} \\
  \frac{1}{E h} \nabla^4 \psi + \frac{1}{R} \nabla^2 w &= -\frac{1}{2r}\frac{d}{dr}\left[\left(\frac{dw}{dr}\right)^2\right] \quad &\text{[Eq. 2 / Eq. 2.2]}
  \end{aligned}\\]
  onde \\(w(r)\\) representa o deslocamento normal (com \\(w(0) = -w_0\\), onde \\(w_0\\) é a profundidade de indentação no polo) e \\(\psi(r)\\) é a função de tensão de Airy (\\(\sigma_{rr} = \psi/r\\), \\(\sigma_{\theta\theta} = \psi'\\)).

---

### Leis Força–Indentação e Rigidez Tangente

A relação entre a força aplicada \\(F\\) e o deslocamento \\(w_0\\) exibe **dois regimes lineares distintos**:

#### 1. Regime de Pequenas Indentações (\\(w_0 \ll h\\))
* **Lei Força–Indentação:**
  \\[F = k_1 w_0 \quad \text{[Eq. 3.6 / Eq. 8]}\\]
* **Rigidez Tangente Inicial (\\(k_1\\)) — Expressão Analítica Exata:**
  \\[k_1 = \frac{4\pi B}{\ell_b^2} \frac{(\tau^2 - 1)^{1/2}}{\mathrm{arctanh}\left[(1 - \tau^{-2})^{1/2}\right]} \quad \text{ou} \quad k_1 = \frac{8 B}{\ell_b^2} \sqrt{1 + \tau} \quad \text{[Eq. 3.6 / Eq. 8]}\\]
* **Limites e Aproximações de \\(k_1\\):**
  * *Casca Não Pressurizada (\\(\tau \ll 1\\) ou \\(p \to 0\\)):* Recupera exatamente a solução clássica de Reissner:
    \\[k_1 \sim \frac{8 B}{\ell_b^2} = \frac{4 E h^2}{\sqrt{3(1-\nu^2)} R}\\]
  * *Casca Fortemente Pressurizada (\\(\tau \gg 1\\)) (**Aproximação Assintótica/Ajuste**):*
    \\[k_1 \sim \frac{\pi p R}{\log(2\tau)} \quad \text{[Eq. 3.7 / Eq. 9]} \quad \text{ou} \quad k_1 \approx 2\pi \sqrt{p E h R}\\]

#### 2. Regime de Grandes Indentações (\\(w_0 \gg h\\))
* **Lei Força–Indentação:**
  \\[F = k_2 w_0 \quad \implies \quad F \sim \pi p R w_0 \quad \text{[Eq. 4.8 / Eq. 17 / Eq. 18 / Eq. 5.1]}\\]
* **Rigidez Tangente de Grande Deformação (\\(k_2\\)):**
  \\[k_2 = \pi p R \quad \text{[Eq. 5.1 / Eq. 18]}\\]
* **Aproximação e Hipóteses Físicas:**
  Esta expressão é uma **aproximação baseada na teoria de membranas**, obtida ao negligenciar a rigidez à flexão (\\(B \to 0\\), válido quando \\(\tau \gg 1\\)). FISICAMENTE, a força decorre do trabalho mecânico necessário para comprimir o gás interno devido à variação volumétrica de uma calota esférica invertida de Pogorelov (*mirror buckling*) \\(\Delta V \approx \frac{1}{2} \pi R w_0^2\\):
  \\[W = p \Delta V \approx \frac{1}{2} \pi p R w_0^2 \implies F = \frac{d W}{d w_0} = \pi p R w_0\\]
  A rigidez \\(k_2 = \pi p R\\) depende estritamente da pressão \\(p\\) e do raio \\(R\\), sendo **independente do módulo de Young (\\(E\\)) e da espessura (\\(h\\))**.

---

### Parâmetros Adimensionais e Escalas de Comprimento
* **Pressão Adimensional (\\(\tau\\)):** Razão entre a pré-tensão de membrana induzida por pressão e a rigidez flexo-extensional:
  \\[\tau = \frac{1}{2} \sigma_\infty \left(\frac{R^2}{E h B}\right)^{1/2} = \frac{1}{4} p R^2 (E h B)^{-1/2} = \frac{1}{2}\sqrt{3(1-\nu^2)}\frac{p R^2}{E h^2} \quad \text{[Eq. 3.5 / Eq. 7]}\\]
* **Comprimento Característico de Flexão (\\(\ell_b\\)):** Escala espacial associada ao decaimento da flexão em torno da carga concentrada:
  \\[\ell_b = \left(\frac{B R^2}{E h}\right)^{1/4} \sim (h R)^{1/2} \quad \text{[Eq. 3.3 / Eq. 5]}\\]
* **Comprimento Característico de Pressão (\\(\ell_p\\)):** Escala espacial resultante do balanço entre o estiramento no plano e a curvatura sob pressão \\(p\\):
  \\[\ell_p = \left(\frac{p R}{E h}\right)^{1/2} R \quad \text{[Eq. 4.3]}\\]
* **Força Adimensional (\\(\mathcal{F}\\) ou \\(F/p \ell_p^2\\)):**
  \\[\mathcal{F} = \frac{F}{2\pi p \ell_p^2} \quad \text{[Eq. 4.5]}\\]
* **Variáveis Adimensionais de Membrana (Grandes Deflexões):**
  \\[\eta = \frac{r^2}{F \ell_p^2}, \quad \Phi = \frac{r \psi}{F p \ell_p^2}, \quad \omega = \frac{w R}{F \ell_p^2} \quad \text{[Sec. IV / Sec. 4]}\\]

---

### Condições de Contorno e Regimes de Validade

1. **Pequenas Indentações (\\(w_0 \ll h\\), tipicamente \\(w_0 < h/2\\)):**
   * No polo (\\(r = 0\\)): \\(w(0) = -w_0\\).
   * No campo distante (\\(r \to \infty\\)): \\(w(r) \to 0\\) (condição ajustada para eliminar a singularidade logarítmica na origem).
   * *Hipótese:* Comportamento elástico linear acoplado à pré-tensão de membrana.

2. **Grandes Indentações (\\(w_0 \gg h\\) e \\(w_0 \gg \ell_p^2 / R\\), sob \\(\tau \gg 1\\)):**
   * No polo (\\(r = 0\\)): \\(w(0) = -w_0\\) [Eq. 4.4 / Eq. 13].
   * Deslocamento horizontal nulo na origem: \\(\lim_{r\to 0} (r \psi' - \nu \psi) = 0\\) [Eq. 4.4 / Eq. 13].
   * Condições no infinito: \\(w(\infty) = 0\\) e \\(\psi'(\infty) = \frac{p R}{2}\\) [Eq. 4.4 / Eq. 13].
   * *Geometria do Perfil de Deformação (**Aproximação de Calota Invertida**):*
     \\[w(r) = \begin{cases} -w_0 + \dfrac{r^2}{R}, & r \le (w_0 R)^{1/2} \\ 0, & r > (w_0 R)^{1/2} \end{cases} \quad \text{[Eq. 4.7]}\\]

---

### Tabela de Dados Numéricos, Localização e Classificação

| Bola / Modelo / Objeto | Parâmetro / Propriedade | Valor e Unidade | Condições Disponíveis (Velocidade, Pressão, Temp., Superfície, Umidade) | Classificação do Dado | Fonte e Localização |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Bola Pezzi (Ledragomma)** | Raio indeformado (\\(R\\)) | \\(18.5\text{ cm}\\) (\\(0.185\text{ m}\\)) | Pressão \\(p \in [1.2, 5.4]\text{ kPa}\\); Temp. ambiente; Superfície/Umidade: não encontrado nas fontes deste notebook | Medição experimental | Oxford Report 11/31, Sec. II, p. 4 / PMC Sec. 2 |
| **Bola Pezzi (Ledragomma)** | Espessura da parede (\\(h\\)) | \\(1\text{ mm}\\) (\\(0.001\text{ m}\\)) | Temp. ambiente; Superfície/Umidade: não encontrado nas fontes deste notebook | Medição experimental | Oxford Report 11/31, Sec. II, p. 4 / PMC Sec. 2 |
| **Bola Pezzi (Ledragomma)** | Módulo de Young (\\(E\\)) | \\(2.3\text{ MPa}\\) | Medido via relação pressão *vs.* circunferência; Temp. ambiente; Superfície/Umidade: não encontrado nas fontes deste notebook | Valor derivado / Medição experimental | Oxford Report 11/31, Sec. II, p. 4 / PMC Sec. 2 |
| **Bola Pezzi (Ledragomma)** | Coeficiente de Poisson (\\(\nu\\)) | \\(0.5\\) (adimensional) | Assumido típico para borracha; Temp. ambiente | Parâmetro de modelo | Oxford Report 11/31, Sec. II, p. 4 / PMC Sec. 2 |
| **Bola Pezzi (Ledragomma)** | Raio do Indentador (\\(R_{ind}\\)) | \\(\approx 3\text{ mm}\\) | Ponta hemisférica; Velocidade de carga: \\(200\text{ }\mu\text{m/s}\\); Descarga: \\(1000\text{ }\mu\text{m/s}\\) | Medição experimental / Parâmetro de teste | Oxford Report 11/31, Sec. II, p. 4, Fig. 2b / PMC Sec. 2, Fig. 2b |
| **Bola Pezzi (Ledragomma)** | Escala lateral de deformação | \\(\sim 3\text{ cm}\\) | Medida experimentalmente no polo submetido à carga | Medição experimental | Oxford Report 11/31, Sec. II, p. 4 / PMC Sec. 2 |
| **Bola Pezzi (Ledragomma)** | Pressão interna (\\(p\\)) | \\(1.2\text{ kPa}\\) e \\(5.4\text{ kPa}\\) | Temp. ambiente | Medição experimental | Oxford Report 11/31, Sec. II, p. 4, Fig. 2b / PMC Sec. 2, Fig. 2b |
| **Simulação FEM (ABAQUS)** | Raio da casca (\\(R\\)) | \\(1\text{ m}\\) | Elementos de casca axissimétricos de 3 nós | Parâmetro de modelo | Oxford Report 11/31, Sec. II, p. 3, Fig. 1b / PMC Sec. 2, Fig. 1b |
| **Simulação FEM (ABAQUS)** | Espessura da casca (\\(h\\)) | \\(2\text{ mm}\\) e \\(5\text{ mm}\\) | Geometria de casca fina | Parâmetro de modelo | Oxford Report 11/31, Sec. II, p. 3-4, Fig. 1b, Fig. 3 / PMC Sec. 2, Fig. 3 |
| **Simulação FEM (ABAQUS)** | Módulo de Young (\\(E\\)) e Poisson (\\(\nu\\)) | \\(E = 70\text{ GPa}\\), \\(\nu = 0.3\\) | Comportamento elástico linear | Parâmetro de modelo | Oxford Report 11/31, Sec. II, p. 3 / PMC Sec. 2 |
| **Simulação FEM (ABAQUS)** | Pressão interna (\\(p\\)) | \\(10^4\text{ Pa}\\), \\(10^5\text{ Pa}\\) (\\(0.1\text{ MPa}\\)), \\(1\text{ MPa}\\), \\(10\text{ MPa}\\) | Mantida constante durante a aplicação da força pontual | Parâmetro de modelo | Oxford Report 11/31, Sec. II, IV, p. 3-6, Fig. 1b, Fig. 2a, Fig. 4a / PMC Sec. 2, Fig. 4a |
| **Levedura (*S. cerevisiae*)** | Raio da célula (\\(R\\)) e Espessura (\\(h\\)) | \\(R \approx 2.75\text{ }\mu\text{m}\\), \\(h \approx 70\text{ nm}\\) | Indentador AFM (\\(\lesssim 15\text{ nm}\\)); Indentação máx \\(\approx 50\text{ nm}\\) | Valor derivado / Literatura | Oxford Report 11/31, Sec. V, p. 7 / PMC Sec. 5 |
| **Levedura (*S. cerevisiae*)** | Módulo de Young (\\(E\\)) e Turgor (\\(p\\)) | \\(12\text{ MPa} \le E \le 46\text{ MPa}\\); \\(p \approx 0.1 - 0.2\text{ MPa}\\) | Pressão osmótica externa \\(P_{ext} \le 2.1\text{ MPa}\\) | Valor derivado | Oxford Report 11/31, Sec. V, p. 7, Fig. 5 / PMC Sec. 5, Fig. 5 |

---

💡 **Gostaria de explorar o modelo de enrugamento (*wrinkling*) azimutal que ocorre sob grande indentação ou realizar uma simulação computacional dos dois regimes de rigidez para um diâmetro e pressão específicos?**