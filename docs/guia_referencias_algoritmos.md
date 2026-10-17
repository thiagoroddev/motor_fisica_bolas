# Guia Prático de Referências e Fontes para os Algoritmos

Este documento serve como um **mapa de consulta técnica** para desenvolvedores e IAs. Ele indica exatamente **onde encontrar o código-fonte, os repositórios abertos, os artigos e os arquivos específicos** para extrair as fórmulas e a lógica matemática necessárias para implementar cada sistema no **Bevy Engine**.

---

## 1. Diretriz de Ouro: Como Usar essas Referências

> [!IMPORTANT]
> **Nunca tente portar repositórios inteiros de C++ para Rust.**
> Softwares como SCONE, OpenSim ou Project Chrono contêm centenas de milhares de linhas de código médico/industrial, acoplamento orientado a objetos e dependências legadas.
>
> **O método correto:**
> 1. Abra o arquivo específico indicado neste guia.
> 2. Isole **apenas a equação matemática ou o algoritmo de controle**.
> 3. Reescreva essa lógica como uma função pura ou um **Sistema ECS idiomático do Bevy** usando os componentes do projeto.

---

## 2. Mapa de Referências por Módulo do Jogo

```
┌──────────────────────────────────────────────────────────────────────────────────┐
│                            ARQUITETURA DE ALGORITMOS                             │
├──────────────────────────────┬───────────────────────────────────────────────────┤
│ A. Biomecânica & Articulações│ SCONE (Reflexos), OpenSim (Torques), Avian (Juntas)│
│ B. Contato & Esmagamento     │ Project Chrono, MuJoCo (Solref), Lankarani-Flores │
│ C. Aerodinâmica & Voo        │ Kiratidis (Arrasto), Robinson (Magnus), Nathan    │
│ D. Shaders & Visual          │ Paul Bourke (Curvas), Inigo Quilez (SDFs/WGSL)    │
│ E. Simulação Física Geral    │ Ten Minute Physics (Müller / NVIDIA)              │
└──────────────────────────────┴───────────────────────────────────────────────────┘
```

---

### A. Biomecânica da Perna, Tornozelo e Chute

#### 1. Algoritmo de Controle por Reflexos (Geyer-Herr)
* **O que pegar:** A equação de disparo de torque neuromuscular quando a perna estica ou sofre impacto no quique da embaixadinha.
* **Onde olhar no código:**
  * Repositório: [`tgeijten/scone-core`](https://github.com/tgeijten/scone-core)
  * Arquivos-chave:
    * `src/sconelib/scone/controllers/ReflexController.cpp` (cálculo de ganho de comprimento e força).
    * `src/sconelib/scone/controllers/DofController.cpp` (aplicação de torques angulares em graus de liberdade).
* **Fórmula para extrair:**
  $$\tau = k_L \cdot (L - L_0) + k_V \cdot V + k_F \cdot F$$

#### 2. Limites Angulares e Torques Reais da Perna Humana
* **O que pegar:** Limites anatômicos (pitch/roll do tornozelo em radianos) e picos máximos de torque em $\text{N}\cdot\text{m}$.
* **Onde olhar:**
  * Repositório: [`opensim-org/opensim-models`](https://github.com/opensim-org/opensim-models)
  * Modelo: `Models/Gait2392_Simbody/gait2392_simbody.osim` (arquivo XML legível).
  * Seção: `<Coordinate name="ankle_angle">` e `<Coordinate name="knee_angle_r">`.
* **Valores de referência prontos para o código:**
  * **Tornozelo:** Amplitude de $-0,8\text{ a }+0,5\text{ rad}$; torque máximo: $180\text{--}250\text{ N}\cdot\text{m}$.
  * **Joelho:** Flexão de $0,0\text{ a }+2,1\text{ rad}$; torque máximo: $220\text{--}320\text{ N}\cdot\text{m}$.
  * **Quadril:** Extensão/Flexão de $-0,5\text{ a }+1,6\text{ rad}$; torque: $150\text{--}250\text{ N}\cdot\text{m}$.

---

### B. Contato Viscoelástico e Mecânica de Quique

#### 1. Implementação Aberta do Contato Hertz-Mindlin e Flores
* **O que pegar:** O algoritmo numérico estável para calcular a força normal de compressão $\delta^{1.5}$ amortecida e a força tangencial de atrito elástico.
* **Onde olhar no código:**
  * **Project Chrono:** [`ChContactSurfaceDEM.cpp`](https://github.com/projectchrono/chrono/blob/main/src/chrono/physics/ChContactSurfaceDEM.cpp) e [`ChMaterialSurfaceDEM.cpp`](https://github.com/projectchrono/chrono/blob/main/src/chrono/physics/ChMaterialSurfaceDEM.cpp).
    * Procure pela função `CalculateContactForces()`: modelo de Hertz com amortecimento não-linear.
  * **MuJoCo (Documentação Técnica):**
    * [MuJoCo Computation - Contact Parameters](https://mujoco.readthedocs.io/en/stable/computation/index.html#contact-parameters)
    * Veja os parâmetros `solref` e `solimp` (como o MuJoCo converte tempo de contato $t_c$ e taxa de amortecimento $d$ em rigidez elástica estável).

#### 2. Bolas Pressurizadas e Cascas com Ar
* **O que pegar:** Fórmulas de endurecimento adiabático do ar ($V_{\text{cap}}$) e rigidez da casca.
* **Artigos e Arquivos:**
  * Vella et al. (2012): *The indentation of pressurized elastic shells* ([PMC3262421](https://pmc.ncbi.nlm.nih.gov/articles/PMC3262421/)).
  * Síntese já compilada no projeto: [fórmulas de referência](base-de-dados-pesquisados/02_sintese/02_formulas.md) (inclui contato e modelos de casca).

---

### C. Aerodinâmica e Efeitos no Voo

#### 1. Curva Contínua da Crise do Arrasto no Futebol
* **Onde pegar:** Artigo de Kiratidis & Leinweber (2018): *An aerodynamic analysis of recent FIFA World Cup balls* ([Eur. J. Phys. 39 034001](https://iopscience.iop.org/article/10.1088/1361-6404/aaaa0b)).
* **O que extrair:** Os coeficientes da curva logística de $C_d(v)$ (transição suave da crise do arrasto a $v_c \approx 13\text{ m/s}$ para a Brazuca e $18\text{ m/s}$ para a Jabulani). Já transcrita na fórmula **F12b** em `02_formulas.md`.

#### 2. Saturação de Sustentação de Magnus
* **Fonte conferida:** Garry Robinson & Ian Robinson (2013), *The motion of an arbitrarily rotating spherical projectile and its application to ball games*, [Physica Scripta 88, 018101](https://doi.org/10.1088/0031-8949/88/01/018101).
* **Resultado:** Eq. (10), `C_L(ω)=0,319[1−exp(−0,00248ω)]`, com `ω` em rad/s, é um ajuste empírico baseado em dados de golfe/beisebol. Não é uma regra universal em `S`. A fórmula `1/(2+1/S)` não foi localizada nesse artigo nem nos ajustes Watts–Ferrer/Sawicki; ver [síntese P43](base-de-dados-pesquisados/02_sintese/02_formulas.md) e [resposta P43](segunda-pesquisa-bolas/temas-pesquisa/P43.md).

---

### D. Shaders Procedurais e Geometria das Bolas

#### 1. Curvas Matemáticas de Costuras em Esferas
* **Onde pegar:** Páginas de geometria de Paul Bourke:
  * [Paul Bourke - Spherical Geometry and Seam Curves](https://paulbourke.net/geometry/spherical/)
  * Exemplos de curvas de costura para bola de tênis, beisebol e gomos de basquete parametrizados analiticamente.
* **Implementação WGSL:**
  * Consulte as fórmulas de projeção central de poliedros esféricos compiladas em [geometria procedural](base-de-dados-pesquisados/01_fisica/10_geometria_procedural.md).

#### 2. Técnicas de Shaders Leves e Antialiasing de Linhas
* **Onde pegar:** Artigos de Inigo Quilez ([iquilezles.org](https://iquilezles.org/articles/)):
  * *Distance functions (SDFs)* em 3D.
  * *Filtering / Antialiasing with `fwidth()`*: Como desenhar réguas e grades métricas em WGSL sem serrilhado e sem texturas.
* **Exemplos no Bevy Engine:**
  * `examples/shader/extended_material.rs`: Como criar e anexar materiais customizados ao pipeline PBR do Bevy.

---

### E. Estrutura Física Geral e Didática em Código

#### 1. Ten Minute Physics (Matthias Müller / Chefe de Física da NVIDIA)
* **Website e Código:** [matthias-research.github.io/pages/tenMinutePhysics](https://matthias-research.github.io/pages/tenMinutePhysics/)
* **Demos mais relevantes para o projeto:**
  * *Demo 05: Compact Rigid Body Collision with Quaternions* (rotação 3D de esferas com quatérnios limpos).
  * *Demo 10: Position Based Dynamics Soft Bodies* (para quando as bolas de ar tiverem pressão variável murcha/cheia).
  * *Demo 16: Simulation of Articulated Bodies with Constraints* (juntas de perna e controladores de mola PD).

---

## 3. Checklist para o Agente ou Desenvolvedor ao Criar um Sistema

Antes de escrever qualquer código Rust no Bevy:

1. [ ] **Verificou a síntese local primeiro?** Consulte a [base de dados pesquisados](base-de-dados-pesquisados/02_sintese/00_leia_primeiro.md) e as [fórmulas](base-de-dados-pesquisados/02_sintese/02_formulas.md).
2. [ ] **A mecânica envolve articulação/chute?** Consulte [mecânicas de impacto e ambiente](mecanicas_impacto_e_ambiente.md) e as fontes de torque da perna (SCONE/OpenSim).
3. [ ] **A lógica está no schedule correto?** Cálculos e solvers em `FixedUpdate`; interpolação gráfica no `Update`.
4. [ ] **O tipo de dado está correto?** `f64` para integração interna; `f32` para desenho e envio à GPU.
