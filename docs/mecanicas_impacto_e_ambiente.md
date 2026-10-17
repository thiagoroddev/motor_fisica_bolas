# Mecânicas de Impacto, Biomecânica do Chute e Física de Ambientes Abertos

Este documento complementa os guias de cálculo e texturização, detalhando as fórmulas e parâmetros que governam a **interação com membros do jogador (chute, mão, raquete)**, o **torque por excentricidade no impacto**, a **biomecânica da força muscular**, e a transição de uma **sala pequena para quadras e campos abertos com vento**.

---

## 1. Mecânica de Chute e Impactos Excêntricos (Fora do Centro)

Quando o jogador chuta a bola escolhendo livremente o ponto de impacto, a velocidade do pé e a orientação da chuteira, a física depende de como o choque é decomposto geometricamente.

### A. O Braço de Alavanca (Excentricidade $\vec{b}$)
Seja $\vec{c}$ a posição do centro da bola (com raio $R$) e $\vec{p}$ o ponto de contato do pé na casca:
$$\vec{b} = \vec{p} - \vec{c}$$

### B. A Geração do Giro Real (Dois Torques Acoplados)
Em uma colisão real onde a bola se amassa contra o plano ou cápsula do calçado:
$$\vec{\tau}_{\text{total}} = \vec{\tau}_{\text{normal}} + \vec{\tau}_{\text{tangencial}}$$

1. **Torque da Força Normal ($\vec{\tau}_{\text{normal}} = \vec{b} \times \vec{F}_n$):**
   * Como o pé é uma superfície plana ou convexa, a força normal $\vec{F}_n$ atua na direção da normal do pé ($\hat{n}_{\text{pé}}$) e não necessariamente aponta para o centro da esfera.
   * A excentricidade $\vec{b}$ cria um braço de alavanca maciço. Em chutes fortes de "chapa" ou trivela, onde $F_n$ atinge picos de $2.000\text{ a }3.000\text{ N}$, este é o **principal mecanismo que gera o giro violento** da bola.
2. **Torque do Atrito Tangencial ($\vec{\tau}_{\text{tangencial}} = \vec{b} \times \vec{F}_t$):**
   * Ocorre pelo atrito da chuteira deslizando pela superfície da bola ($\vec{F}_t$, limitado por $\mu F_n$).
   * É o efeito de "escovada" no impacto oblíquo.

### C. Direção Real de Ejeção (*Launch Angle*)
A bola não sai exatamente na direção do vetor velocidade do pé ($\vec{v}_{\text{pé}}$), nem na direção normal da face da chuteira ($\hat{n}_{\text{pé}}$). Ela é ejetada pelo balanço vetorial dos impulsos:
$$\vec{v}_{\text{saída}} = \vec{v}_{\text{pé}} + \frac{\vec{J}_n + \vec{J}_t}{m}$$

* **$\vec{J}_n = \int F_n \, dt$ (Impulso Normal):** Empurra a bola para longe da face do pé.
* **$\vec{J}_t = \int F_t \, dt$ (Impulso Tangencial):** Puxa a bola na direção do movimento de raspagem do pé.
* Se a chuteira tiver alto atrito ($\mu \approx 0,7$), a bola sai mais puxada na direção do movimento do pé. Se o campo ou a bola estiverem molhados ($\mu \approx 0,2$), a bola escorrega e espirra mais perpendicularmente à face do pé.

---

## 2. Biomecânica: A "Força" do Chute e a Razão de Massas

Por que uma criança balançando a perna rápido não chuta uma bola de basquete longe, enquanto um atleta adulto faz a bola explodir em velocidade? A física explica isso através de dois fatores biomecânicos:

### A. Massa Efetiva da Perna ($M_{\text{ef}}$)
O pé não colide isolado; ele faz parte do sistema mecânico perna-coxa-quadril:
$$v_{\text{bola}} \approx \frac{(1 + e) \cdot M_{\text{ef}}}{M_{\text{ef}} + m_{\text{bola}}} \cdot v_{\text{pé}}$$

* **Bola de basquete ($m_{\text{bola}} \approx 0,62\text{ kg}$):**
  * **Criança ($M_{\text{ef}} \approx 0,6\text{ kg}$):** A massa do membro é menor ou igual à massa da bola.
    $$\frac{M_{\text{ef}}}{M_{\text{ef}} + m} = \frac{0,6}{0,6 + 0,62} \approx 0,49$$
    O pé da criança perde quase metade da velocidade no instante da pancada (o impacto desacelera o membro violentamente).
  * **Adulto ($M_{\text{ef}} \approx 2,5\text{ a }3,5\text{ kg}$):** A perna é muito mais pesada que a bola.
    $$\frac{M_{\text{ef}}}{M_{\text{ef}} + m} = \frac{3,0}{3,0 + 0,62} \approx 0,83$$
    A perna mal sente a massa da bola e transfere quase todo o momento linear.

### B. Complacência do Tornozelo (Rigidez Articular $k_{\text{tornozelo}}$)
No momento do impacto, a bola devolve até $3.000\text{ N}$ de força contra o pé.
* **Tornozelo Travado (Força isométrica dos músculos e tendões):** A articulação se comporta como um sólido rígido. O coeficiente de restituição aparente fica alto ($e \approx 0,55\text{--}0,65$).
* **Tornozelo Frouxo (Músculos fracos ou criança):** A força da bola dobra a articulação para trás. A energia cinética é absorvida e dissipada nos tecidos moles da perna, fazendo o coeficiente $e$ despencar para $0,20\text{--}0,30$.

### C. Como Parametrizar a "Força" do Jogador no Código
Em vez de simular cada músculo da perna, defina a "força" do chute através de duas propriedades do atacante:
```rust
pub struct ChuteParametros {
    pub massa_efetiva: f64,     // 0.6 kg (criança) a 3.5 kg (profissional travado)
    pub rigidez_tornozelo: f64, // Fator [0.0 a 1.0] que modula 'e' entre 0.20 e 0.65
    pub vel_pe: DVec3,          // Vetor de velocidade do pé (m/s)
    pub normal_pe: DVec3,       // Para onde a chuteira está apontando
    pub ponto_impacto: DVec3,   // Ponto onde atingiu a casca da bola
}
```

---

## 3. Embaixadinhas e Controle Articular Independente (Vibe "QWOP" / Física Emergente)

A essência de jogos onde a diversão nasce da **dificuldade mecânica recompensadora** (como *QWOP*, *Manual Samuel* ou *Surgeon Simulator*) reside em dar ao jogador o controle desacoplado das articulações em vez de disparar uma animação pronta. 

Na embaixadinha, o sistema é um **pêndulo invertido caótico**: a bola nunca quica exatamente no mesmo ponto duas vezes. Sem controle de rotação no tornozelo, o jogador perde a bola em 2 toques. Com o controle independente, a física emergente permite malabarismos, correções desesperadas e truques de habilidade.

### A. As Articulações Independentes (Graus de Liberdade - DoF)

A perna do jogador é dividida em subsistemas cinemáticos que alimentam o solver físico:

```
          [ Quadril ]  ──► Elevação da coxa (alcance frontal e altura macro)
               │
          [ Joelho ]   ──► Flexão/extensão (timing fino do impacto vertical)
               │
         [ Tornozelo ] ──► Rotação 3D da face do pé (pitch, roll, yaw)
```

1. **Quadril e Joelho (Controlam $\vec{v}_{\text{pé}}$ e a posição $\vec{p}$):**
   * Definem a velocidade vertical com que o pé sobe para encontrar a bola.
   * Em impactos lentos ($1\text{ a }3\text{ m/s}$), o $e$ da bola é alto ($0,75\text{--}0,80$). Logo, uma elevação suave de apenas $0,5\text{ m/s}$ da perna já faz a bola subir $\approx 0,8\text{ m}$.
2. **Tornozelo Independente (Controla a Normal $\hat{n}_{\text{pé}}$):**
   * **Dorsiflexão / Plantarflexão (Pitch - Ponta sobe/desce):**
     * Ponta levantada $\implies \hat{n}_{\text{pé}}$ aponta para trás e para cima. A bola sobe vindo em direção ao peito do jogador, e o atrito tangencial gera *backspin*, estabilizando o voo aerodinâmico.
     * Ponta esticada para baixo $\implies$ toque para a frente (para lançar ou chutar).
   * **Inversão / Eversão (Roll - Chapa / Trivela):**
     * Pé virado para dentro $\implies$ toque de chapa, corrigindo bolas que estão caindo para a direita.
     * Pé virado para fora $\implies$ toque de trivela, salvando bolas que caíram pelo lado de fora.

### B. Geometria de Colisão Anatômica do Membro

Para a física responder como no futebol real, o membro deve ser composto por formas de colisão simples com propriedades de contato distintas:

| Parte do Corpo | Geometria no Bevy | Restituição ($e$) | Comportamento Físico |
|---|---|---|---|
| **Peito do Pé** | Caixa chanfrada levemente côncava | Alta ($0,75\text{--}0,80$) | Toque limpo, sobe reto e previsível |
| **Bico / Dedos** | Cilindro horizontal arredondado | Média ($0,60$) | Área instável; gera rotação violenta por atrito |
| **Calcanhar** | Esfera / Caixa rígida | Média-baixa ($0,50$) | Toque seco para trás (recurso de emergência) |
| **Canela** | Cápsula vertical longa | Baixa ($0,30\text{--}0,40$) | Bola espirra para frente sem controle se errar o timing |
| **Coxa / Joelho** | Cápsula horizontal | Moderada ($0,55$) | Amortecimento para controle de bolas altas |

### C. Física do "Amortecimento" (Dormir a Bola no Pé)
Além de rebater para cima, o controle independente permite amortecer a bola até ela repousar no peito do pé:
* **Mecânica:** O jogador desce o pé acompanhando a velocidade de queda da bola ($\vec{v}_{\text{pé}} \approx \vec{v}_{\text{bola}}$) e reduz a rigidez do tornozelo ($k_{\text{tornozelo}} \to 0$).
* **Física:** A velocidade relativa no contato torna-se quase zero ($\vec{v}_{\text{rel}} \to 0$), eliminando a força elástica de expulsão. A bola para sobre a chuteira.

### D. Estrutura de Componentes para o Bevy ECS

```rust
use bevy::prelude::*;

#[derive(Component)]
pub struct PernaControlador {
    pub elevacao_quadril: f32, // Ângulo da coxa [0.0 a 1.2 rad]
    pub flexao_joelho: f32,    // Ângulo do joelho [0.0 a 2.0 rad]
    pub velocidade_subida: f32,// Impulso ativo vertical
}

#[derive(Component)]
pub struct TornozeloArticulacao {
    pub pitch: f32,            // Dorsiflexão: ponta sobe (+) ou desce (-) [-0.8 a 0.8 rad]
    pub roll: f32,             // Chapa (+) ou Trivela (-) [-0.6 a 0.6 rad]
    pub rigidez: f32,          // Firmeza muscular da articulação [0.0 (relaxado) a 1.0 (travado)]
}

// O sistema calcula a orientação final da caixa do pé:
// n_pe = Quat::from_euler(EulerRot::YXZ, 0.0, tornozelo.pitch, tornozelo.roll) * Vec3::Y;
```

### E. Mapeamento de Controles "Estilo QWOP"

Para entregar a diversão desafiadora de controlar o corpo:
* **No Teclado/Mouse:**
  * `W / S`: Sobe / desce a coxa (altura da perna).
  * `Espaço` ou `Shift`: Estica o joelho no momento exato do impacto (*timing* do quique).
  * `Mouse 2D` (ou `Setas`): Inclina a ponta do pé para cima/baixo e vira de chapa/trivela em tempo real.
* **No Gamepad (Controle Duplo):**
  * `Analógico Esquerdo`: Posição e altura da perna.
  * `Gatilho Direito (R2)`: Chute / impulso seco do joelho.
  * `Analógico Direito`: Direção do tornozelo em 360° (espelha a normal da chuteira diretamente no stick analógico).

---

## 4. Escala do Cenário: Sala de 3 m vs. Quadra / Campo Aberto

A mudança de uma sala cúbica pequena ($3 \times 3 \times 3\text{ m}$) para uma quadra ou campo aberto de futebol ($105 \times 68\text{ m}$) tem impactos diretos na computação:

### A. Desempenho da Física: O Campo é MAIS LEVE
* **Na Sala Pequena:** A cada fração de segundo (ex.: a cada $0,15\text{ s}$), a bola em alta velocidade colide contra as paredes, forçando o solver físico a rodar sub-passos microscópicos de $40\,\mu\text{s}$ para integrar a mola de contato de Hertz.
* **No Campo Aberto:** A bola passa a imensa maioria do tempo em **voo livre parabólico**. Durante o voo livre, o passo de integração roda no modo macro base ($1\text{ ms}$ ou até $16\text{ ms}$), consumindo ordens de magnitude menos ciclos de CPU.
* **Invariância de Escala:** A integração de Euler ($x \leftarrow x + v \cdot dt$) custa rigorosamente o mesmo número de ciclos de máquina se $x = 1.0\text{ m}$ ou $x = 80.0\text{ m}$.

### B. Objetos Estáticos do Cenário (Traves, Cestas, Cones, Barreiras)
* Dezenas de objetos estáticos distribuídos pelo campo **não pesam na física**:
  * O Bevy utiliza caixas delimitadoras alinhadas aos eixos (*AABB*).
  * A física só executa o teste estreito de colisão contra uma trave ou aro de cesta se a esfera da bola penetrar a AABB do objeto, o que quase nunca ocorre na maioria dos quadros.

---

## 5. Vento e Condições Atmosféricas

Adicionar vento ao jogo tem **custo computacional praticamente nulo** (uma única subtração de vetores por corpo no início do passo aerodinâmico).

### A. A Fórmula da Velocidade Relativa
O ar só exerce força sobre a bola com base na velocidade que o ar "enxerga" passando pela superfície da bola:
$$\vec{v}_{\text{rel}} = \vec{v}_{\text{bola}} - \vec{v}_{\text{vento}}$$

### B. Aplicação no Arrasto e no Efeito Magnus
Basta usar $\vec{v}_{\text{rel}}$ no lugar de $\vec{v}$ nas fórmulas da síntese:
1. **Arrasto Aerodinâmico (F11):**
   $$\vec{F}_d = -\frac{1}{2} \rho C_d A |\vec{v}_{\text{rel}}| \vec{v}_{\text{rel}}$$
2. **Efeito Magnus (F13):**
   $$\vec{F}_M = \frac{1}{2} \rho A C_L |\vec{v}_{\text{rel}}|^2 \left( \hat{\omega} \times \frac{\vec{v}_{\text{rel}}}{|\vec{v}_{\text{rel}}|} \right)$$

* **Custo computacional:** Exatamente 3 subtrações de números decimais por passo de simulação. Não há perda de frames.
* **Gradiente de Vento Opcional (Efeito Realista de Solo):** Perto do chão, o atrito com a grama reduz o vento. Pode-se usar um perfil simples:
  $$\vec{v}_{\text{vento}}(y) = \vec{v}_{\text{vento, topo}} \cdot \min\left(1.0, \frac{y}{h_{\text{referencia}}}\right)^{0.2}$$

---

## 6. Renderização Eficiente em Cenários Abertos

Para que o campo de futebol ou quadra não pese na GPU:

1. **Texturas Repetíveis (*Tileable*) com Variação de Cor:**
   * A grama de um campo de 100 metros **nunca** deve ser uma textura única gigante.
   * Usa-se uma textura compacta de $1\text{k}$ ou $2\text{k}$ que se repete a cada $2\text{ m}$, multiplicada no shader por um ruído de baixa frequência (*fBm*) que quebra a repetição visual com faixas de corte de grama.
2. **Iluminação Direta do Sol (*DirectionalLight*):**
   * Em ambientes abertos, uma única luz direcional com *Cascaded Shadow Maps (CSM)* do Bevy é suficiente.
   * Não há necessidade de calcular múltiplos rebotes de luz indireta nas paredes fechadas, o que torna o render limpo e muito rápido.
3. **Frustum Culling Automático:**
   * O Bevy descarta automaticamente da renderização qualquer parte da arquibancada ou objetos do estádio que estejam fora do campo de visão da câmera.

---

## 7. Resumo das Entradas para o Código Rust

```
┌──────────────────────────────────────────────────────────────────┐
│                   ENTRADAS DO JOGADOR / CHUTE                    │
├──────────────────────────────────────────────────────────────────┤
│ 1. Ponto na Bola (b = p - c)   ──► Define o braço de alavanca   │
│ 2. Velocidade do Pé (v_pe)     ──► Define energia cinética total │
│ 3. Normal da Chuteira (n_pe)   ──► Define direção do esmagamento │
│ 4. Força / Rigidez (M_ef, e)   ──► Evita perda de choque (músculo)│
└────────────────────────────────┬─────────────────────────────────┘
                                 │
                                 ▼
┌──────────────────────────────────────────────────────────────────┐
│                         NO SOLVER FÍSICO                         │
├──────────────────────────────────────────────────────────────────┤
│ • Força Normal: Fn(Hertz/Gás)  ──► τ_n = b × Fn                  │
│ • Força Atrito: Ft(Coulomb)    ──► τ_t = b × Ft                  │
│ • Torque Total: τ = τ_n + τ_t  ──► Gera spin violento (ω0)       │
│ • Saída: v0 = v_pe + (Jn + Jt)/m                                 │
└────────────────────────────────┬─────────────────────────────────┘
                                 │
                                 ▼
┌──────────────────────────────────────────────────────────────────┐
│                           NO VOO LIVRE                           │
├──────────────────────────────────────────────────────────────────┤
│ • v_rel = v - v_vento                                            │
│ • Arrasto Fd(v_rel) + Magnus FM(v_rel, ω)                        │
│ • Voo longo = Passo Macro (1 ms / 60 Hz) = Altíssimo Desempenho  │
└──────────────────────────────────────────────────────────────────┘
```
