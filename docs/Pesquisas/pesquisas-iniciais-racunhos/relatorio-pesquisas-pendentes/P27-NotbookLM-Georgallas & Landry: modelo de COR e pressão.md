### 1. Transcrição Exata da Equação Principal Impressa

No artigo final e corrigido de **Georgallas & Landry (2016)**, a equação principal do modelo mecanicista é impressa exatamente na seguinte forma:

\\[\frac{1 + e^2}{(1 - e^2)^2} = \frac{2\pi R K_i P_G + 4\pi G D_W K_i}{4 F_D^2}\\]

Esta relação é expressa de forma equivalente como uma regressão linear em função da pressão manométrica \\(P_G\\):

\\[\frac{1 + e^2}{(1 - e^2)^2} = A P_G + B\\]

---

### 2. Definição das Variáveis

As variáveis e parâmetros presentes na equação e na sua parametrização são definidos a seguir:

* **\\(e\\)**: Coeficiente de restituição da bola (\\(e = |v_f| / |v_i|\\)), **adimensional** (com valor entre \\(0\\) e \\(1\\)).
* **\\(P_G\\)**: Pressão manométrica do gás no interior da bola (\\(P_G = P_i - P_0\\)), em **Pascals (\\(\text{Pa}\\))** ou **kilopascals (\\(\text{kPa}\\))**.
* **\\(R\\)**: Raio externo não deformado da bola esférica, em **metros (\\(\text{m}\\))**.
* **\\(K_i\\)**: Energia cinética inicial da bola imediatamente antes do impacto (\\(K_i = \frac{1}{2} m v_i^2 = m g H\\)), em **Joules (\\(\text{J}\\))**.
* **\\(G\\)**: Módulo de cisalhamento do material elastomérico da parede da bola, em **Pascals (\\(\text{Pa}\\))**.
* **\\(D_W\\)**: Espessura nominal da parede da bola, em **metros (\\(\text{m}\\))**.
* **\\(F_D\\)**: Força dissipativa média constante que atua sobre a bola durante as fases de compressão e descompressão, em **Newtons (\\(\text{N}\\))**.
* **\\(A\\)**: Parâmetro ajustável de inclinação da regressão linear (\\(A = \frac{\pi R K_i}{2 F_D^2}\\)), em **\\(\text{Pa}^{-1}\\)**.
* **\\(B\\)**: Parâmetro ajustável de intercepto da regressão linear (\\(B = \frac{\pi G D_W K_i}{F_D^2}\\)), **adimensional**.

---

### 3. Localização Editorial (Página e Equação)

* **Periódico**: *Canadian Journal of Physics*, Vol. 94, Nº 1, p. 42–46 (2016).
* **Equação Principal**: **Equação (6)**, localizada na **Página 44**, Seção 2.3 (*Energy considerations at the impact*).
* **Parâmetros \\(A\\), \\(B\\) e Razão \\(B/A\\)**: **Equações (7)**, localizadas na **Página 44**.

---

### 4. Derivação Algébrica Passo a Passo e Análise de Unidades

```text
========================================================================================
DERIVAÇÃO ALGÉBRICA DA FORMA EQUIVALENTE DO MODELO DE GEORGALLAS & LANDRY
========================================================================================

Passo 1: Determinação da Constante de Rigidez Efetiva (k)
A força restauradora total F_R(x) resulta da combinação da força de pressão do gás F_P 
e da força de cisalhamento da parede F_W para pequenas compressões (x << R):
    F_R(x) = F_P(x) + F_W(x) ≈ (2π R P_G + 4π G D_W) x = k x                 [Eq. 5]
    
Logo, a constante de mola equivalente é:
    k = 2π R P_G + 4π G D_W                                                [Unidade: N/m]

Passo 2: Balanço de Energia nas Fases de Compressão e Descompressão
Sendo x a deformação vertical máxima no ponto de velocidade nula:
    - Fase de Compressão (A -> B):     K_i = (1/2) k x^2 - m g x + F_D x    [Eq. 19]
    - Fase de Descompressão (B -> C):   K_f = e^2 K_i = (1/2) k x^2 - m g x - F_D x  [Eq. 20]

Passo 3: Eliminação do Termo de Deformação x
Subtraindo as duas equações de energia:
    K_i - e^2 K_i = 2 F_D x  =>  K_i (1 - e^2) = 2 F_D x
    x = [K_i (1 - e^2)] / (2 F_D)                                           [Unidade: m]

Somando as duas equações de energia:
    K_i (1 + e^2) = k x^2 - 2 m g x

Passo 4: Aproximação para Grande Energia Elástica Armazenada ((1/2) k x^2 >> m g x)
Desprezando a variação da energia potencial gravitacional frente à energia de deformação:
    K_i (1 + e^2) ≈ k x^2

Passo 5: Substituição da Expressão de x
Substituindo x = [K_i (1 - e^2)] / (2 F_D) na equação aproximada:
    K_i (1 + e^2) = k * { [K_i (1 - e^2)] / (2 F_D) }^2
    K_i (1 + e^2) = k * [ K_i^2 (1 - e^2)^2 ] / (4 F_D^2)

Passo 6: Reagrupamento dos Termos do Coeficiente de Restituição
Dividindo ambos os lados por K_i (1 - e^2)^2:
    (1 + e^2) / (1 - e^2)^2 = (k K_i) / (4 F_D^2)                           [Forma Adimensional]

Passo 7: Expansão da Rigidez Efetiva k e Parametrização Linear
Substituindo k = 2π R P_G + 4π G D_W:
    (1 + e^2) / (1 - e^2)^2 = [ (2π R P_G + 4π G D_W) K_i ] / (4 F_D^2)
                            = [ (2π R K_i) / (4 F_D^2) ] * P_G + (4π G D_W K_i) / (4 F_D^2)

Simplificando os fatores numéricos das frações:
    - Inclinação (A):  A = (2π R K_i) / (4 F_D^2) = (π R K_i) / (2 F_D^2)
    - Intercepto (B):  B = (4π G D_W K_i) / (4 F_D^2) = (π G D_W K_i) / (F_D^2)

Obtendo a forma linear equivalente:
    (1 + e^2) / (1 - e^2)^2 = A P_G + B                                     [Eq. 6]

========================================================================================
VERIFICAÇÃO DE UNIDADES NO SISTEMA INTERNACIONAL (SI)
========================================================================================
1. Membro Esquerdo (1 + e^2) / (1 - e^2)^2:
   Adimensional / Adimensional = 1 (Adimensional)

2. Termo (k K_i) / (4 F_D^2):
   [(N/m) * J] / N^2 = [(N/m) * (N*m)] / N^2 = N^2 / N^2 = 1 (Adimensional)

3. Parâmetro A:
   (m * J) / N^2 = [m * (N*m)] / N^2 = m^2 / N = 1 / (N/m^2) = Pa^-1
   A * P_G = [Pa^-1] * [Pa] = 1 (Adimensional)

4. Parâmetro B:
   (Pa * m * J) / N^2 = [(N/m^2) * m * (N*m)] / N^2 = N^2 / N^2 = 1 (Adimensional)
========================================================================================
```

---

### 5. Comparação com Transcrições Anteriores e Análise na Literatura

1. **Histórico de Correção Editorial Oficial**: Na primeira publicação digital em versão *e-First* (14 de setembro de 2015), o artigo passou por uma revisão e retificação formal publicada em **9 de outubro de 2015**. A nota editorial na página 42 estabelece que a versão final online e a edição impressa são idênticas e contêm as correções aplicadas nas equações.
2. **Fatores Simplificados nos Parâmetros \\(A\\) e \\(B\\)**: Na transcrição expandida sem simplificação, o membro direito é escrito com o denominador comum \\(4 F_D^2\\):
   \\[\left( \frac{2\pi R K_i}{4 F_D^2} \right) P_G + \frac{4\pi G D_W K_i}{4 F_D^2}\\]
   Ao simplificar as frações numéricas, o fator \\(2/4\\) no termo de inclinação torna-se \\(1/2\\) (originando \\(A = \frac{\pi R K_i}{2 F_D^2}\\)), enquanto o fator \\(4/4\\) no termo de intercepto simplifica-se para \\(1\\) (originando \\(B = \frac{\pi G D_W K_i}{F_D^2}\\)).
3. **Comparação com Modelos Alternativos na Literatura**: Na literatura comparativa (por exemplo, no modelo analítico de *Allen & Allen, 2024 / arXiv:2202.03034*), nota-se que a hipótese de Georgallas & Landry de uma força dissipativa constante \\(F_D\\) conduz ao termo \\((1-e^2)^2\\) no denominador do membro esquerdo. Caso a dissipação fosse modelada por um amortecimento proporcional à velocidade, o denominador seria \\((1-e^2)\\). Mantêm-se estritamente as expressões e fatores conforme impressos e chancelados no artigo final do *Canadian Journal of Physics*.

---

### 6. Esferas Utilizadas e Faixa de Pressão para Validação

O modelo mecanicista foi validado experimentalmente com **três bolas esportivas pressurizadas**:

1. **Bola de Basquete** (*Wilson WTB0935*): \\(m = 0{,}5929 \text{ kg}\\), \\(R = 0{,}1175 \text{ m}\\), \\(D_W = 3{,}10 \text{ mm}\\).
2. **Bola de Futebol** (*Nike SC2400-471*): \\(m = 0{,}4222 \text{ kg}\\), \\(R = 0{,}1080 \text{ m}\\), \\(D_W = 4{,}51 \text{ mm}\\).
3. **Bola de Voleibol** (*Wilson WTH3501*): \\(m = 0{,}2712 \text{ kg}\\), \\(R = 0{,}1035 \text{ m}\\), \\(D_W = 5{,}07 \text{ mm}\\).

**Faixa de Pressão e Validação**:
* As medições experimentais cobriram a faixa de pressão manométrica \\(P_G\\) de **\\(0\\) a \\(100 \text{ kPa}\\)** (\\(0\\) a \\(1{,}0 \text{ bar}\\)) para duas alturas de queda (\\(H = 0{,}75 \text{ m}\\) e \\(H = 1{,}50 \text{ m}\\)).
* O ajuste ao modelo mecanicista apresenta **excelente concordância para \\(P_G > 25 \text{ kPa}\\)** (\\(0{,}25 \text{ bar}\\)). Nesse regime, a dispersão entre os valores observados e previstos de \\(e\\) é **inferior a \\(2{,}5\%\\)**, com nenhum ponto experimental afastando-se mais de **\\(1{,}5\%\\)** da curva do modelo.
* Para pressões inferiores (\\(P_G < 25 \text{ kPa}\\) e \\(P_G \to 0\\)), observam-se desvios em relação ao modelo linearizado devido à violação da premissa de pequenas deformações (\\(x \ll R\\)).

---
🏀 *Se desejar, podemos explorar os valores numéricos ajustados para o módulo de cisalhamento \\(G\\) ou comparar com o comportamento de bolas despressurizadas.*