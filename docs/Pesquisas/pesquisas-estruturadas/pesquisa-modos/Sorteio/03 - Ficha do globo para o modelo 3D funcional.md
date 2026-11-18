# Ficha do globo para o modelo 3D funcional

## Registro original reenviado pelo mantenedor em 17/11/2026

Transcrição preservada. Esclarecimento do mantenedor: os tempos foram lidos num editor de vídeo, sobre um recorte curto de um vídeo maior que não foi exportado. Por exemplo, `26:00` marca 26 segundos e 00 milissegundos no editor. As marcações servem para calcular a duração entre eventos, não para localizar pontos no vídeo original. O número de casas e a resolução efetiva da parte fracionária ainda não foram confirmados; não interpretá-la como número de quadros.

**Atenção aos intervalos calculados abaixo:** não usar como medições validadas até conferir a unidade e a precisão do editor. Por exemplo, `26:00` → `32:14` é 6,014 s se `14` significar literalmente 14 milissegundos, ou 6,14 s se significar 14 centésimos; nenhum dos dois equivale aos 6,590 s anotados na seção 9.3. A origem desse cálculo anterior não está demonstrada. Preservam-se os números como registro histórico pendente de revisão.

```text
26:00 alavanca abre 1 (velocidade diminui)
26:06 Pá moninotarada na vertical de baixo , volta 0
27:14 Pá seguinte chega na vertical (velocidadeo volta ao normal):
28:17 Uma volta da pá monitorada
29:07 Pá seguinte chega na vertical
30:10 Dois voltas da pá
31:00 Pá seguinte chega na vertical
32:02 tres voltas da pa
32:14 alavanca abre 2
32:18 Pa seguinte chega na vertical
34:19 5 voltas da pá
35:07 pá seguinte chega na vertical
36:11 6 voltas da pá
37:01 pa seguinte chega na vertical
38:02 7 voltas da pá
38:17 pá seguinte chega na vertical
39:03 abre alavanca 3(rpm diminui)
39:08 quando a proxima pa pos abrir fica na vertical
40:13 8 voltas e rpm volta ao normal
41:03 proxima pá chega na vertical
42:06 9 voltas
43:22 10 voltas
45:10 abre a alavanca 4
45:17 11 voltas

tempos de rolagem das bolas:
primeira bola:
26:11 cai no suporte
27:19 começa a rolar (alavanca fecha)
30:14 toca no final e volta
31:13 chega no limite da sua inercia e retorna
32:10 toca no fical e volta
33:04 limite da inercia e retorna
33:16 toca no final e volta
34:03 limite da inercia
35:02 toca no final e para

segunda bola
33:05 cai no suporte
34:16 começa a rolar (alavanca fecha)
37:15 toca na ultima bola e volta
38:05 chega no limite e retorna
39:01 toca e volta
39:23 para

teceira bola:
39:19 cai no suporte
40:20 começa a rolar (alavanca fecha)
43:07 toca na ultima boa e volta pra tras
43:21 para e retorna
44:20 a bola para
```

Ficha trazida pelo mantenedor em 16/11/2026: o objetivo do modo Sorteio e os dados já obtidos em vídeo, para qualquer IA ou pessoa que continue o trabalho. A ficha original está transcrita na íntegra abaixo da nota de contexto.

## Nota de contexto (16/11/2026)

- **Objetivo:** um globo inspirado na Stresa que funcione de ponta a ponta:
  - as bolas começam nos tubos e caem no globo ao iniciar;
  - os rotores misturam;
  - uma bola por ciclo sai por um buraco no fundo, passa pela comporta e pelo suporte, desce a canaleta e para na bandeja.
- **Onde estão as outras fontes:**
  - fotos de referência: `fotos/`, com um índice;
  - ficha da bola: `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/`, com o dossiê em `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/`;
  - medidas tiradas das fotos: `02 - Geometria da Stresa medida em fotos.md`;
  - mecanismo e vídeos da Caixa: `01 - Globo Stresa, mistura e captura.md`;
  - números usados pelo código: `assets/sorteio/globo_stresa.json`.
- **Correções feitas depois da ficha, pelo mantenedor:** as "3 pás" da ficha são as **3 hastes** presas no centro, que giram no sentido oposto. As **4 pás** transparentes fazem parte da calota de trás, que gira.
- **Tempos:** os intervalos de captura e da canaleta da ficha vêm de um vídeo da Happy 8. Na Mega-Sena da Caixa, foram medidos de 7 a 9 s entre capturas (arquivo 01). A máquina-alvo dos tempos fica para decidir na F6b.
- **Situação no código** (F6a, `TASK-RF-029`, concluída em 16/11/2026):
  - **Já existe:** a câmara, os dois rotores, a mistura das 60 bolas e o modo `--sorteio`.
  - **Não existe ainda** (F6b, `TASK-RF-031`):
    - os tubos liberando as bolas;
    - o buraco no fundo com a comporta;
    - o suporte de saída, a canaleta e a bandeja;
    - o ciclo de captura sincronizado com as hastes;
    - as bolas numeradas.
  - **Avaliação do mantenedor:** a geometria das hastes e das pás da F6a seguiu as fotos só como orientação. Por isso as bolas sobem menos que no vídeo. A F6b (ou uma fatia antes dela) precisa ajustar a geometria às fotos com rigor.

---

# Ficha do globo de sorteio — modelo 3D funcional em Rust

Esta ficha reúne os dados que temos para criar, no jogo, um globo **inspirado na Stresa da Ryo-Catteau**, com bolas físicas, mistura por pás e captura sequencial.

Não precisamos de mais análise manual para começar. Os dados que você observou serão usados como **regras iniciais do modelo**; os detalhes desconhecidos ficam ajustáveis para calibrar o comportamento durante o desenvolvimento.

> **Objetivo:** uma máquina visualmente semelhante, que funcione de forma convincente e permita simular sorteios. Não é necessário reproduzir exatamente a máquina real.

---

## 1. Visão geral

| Item | Definição para o jogo |
|---|---|
| Referência visual | Stresa, da Ryo-Catteau |
| Formato | Câmara transparente aproximadamente esférica |
| Diâmetro nominal de referência | **700 mm** |
| Material visual da câmara | Acrílico transparente |
| Mistura | Dois rotores com sentidos de rotação opostos |
| Movimento na captura | Os dois rotores desaceleram juntos |
| Referência de pás | Três pás na sequência visual acompanhada |
| Captura | Abertura inferior com trava |
| Apresentação | Canaleta transparente abaixo da câmara |
| Regra inicial de captura | Aproximadamente três voltas entre ciclos |
| Funcionamento das bolas | Corpos físicos com colisão, rotação e rolamento |

A fabricante informa uma esfera de **700 mm** e um sistema duplo de mistura com rotação em sentidos opostos. A página não esclarece se os 700 mm correspondem ao diâmetro interno ou externo.

**Decisão para o jogo:** usar inicialmente **0,70 m como diâmetro interno aproximado**, deixando o valor configurável. Isso é uma escolha de implementação baseada na dimensão nominal, não uma medida interna confirmada.

---

# 2. Escala do mundo

Use metros, quilogramas e segundos:

| Grandeza | Unidade |
|---|---|
| Distância | metro — `m` |
| Massa | quilograma — `kg` |
| Tempo | segundo — `s` |
| Velocidade linear | `m/s` |
| Velocidade angular | `rad/s` |
| Rotação de referência | rotações por minuto — `RPM` |
| Força | newton — `N` |
| Torque | `N·m` |

### Conversão de RPM

\[
\omega = RPM \times \frac{2\pi}{60}
\]

| Estado | RPM de referência | Velocidade angular aproximada |
|---|---:|---:|
| Mistura normal | **35,5 RPM** | **3,72 rad/s** |
| Captura lenta | **14,5 RPM** | **1,52 rad/s** |

**Origem:**

- **35,5 RPM:** estimativa a partir das suas marcações de voltas da pá monitorada.
- **14,5 RPM:** estimativa para a fase lenta, supondo que o deslocamento observado entre pás corresponda a **120°**.
- **Unidade:** rotações por minuto.
- **Tipo:** valores experimentais aproximados para iniciar o modelo, não especificações da fabricante.

A velocidade exata do segundo rotor não foi medida separadamente. Na primeira versão, use o mesmo módulo para os dois, em sentidos opostos, mas mantenha ambos configuráveis.

---

# 3. Câmara do globo

## 3.1. Geometria

| Propriedade | Valor inicial |
|---|---:|
| Formato | Esférico |
| Diâmetro interno inicial | **0,70 m** |
| Raio interno inicial | **0,35 m** |
| Espessura visual | Ajustável |
| Material visual | Transparente |
| Movimento da câmara | Fixa |
| Abertura de captura | Inferior |

O diâmetro de 0,70 m é uma **aproximação de implementação** baseada na dimensão nominal da Stresa.

## 3.2. Representação visual

A câmara pode ser dividida em:

```text
CamaraVisual
├── Casca transparente
├── Aro frontal
├── Fixações do aro
├── Região posterior
├── Abertura inferior
└── Suportes
```

As imagens oficiais mostram o aro, suportes, câmara transparente e abertura inferior.

**Espessura real da parede, geometria exata da região posterior e folgas internas: não encontradas nas fontes.**

## 3.3. Colisão

A superfície de colisão precisa agir como **interior de um recipiente**, não como uma esfera sólida que empurra objetos pelo lado de fora.

Para a primeira versão:

- criar uma superfície interna côncava;
- manter a geometria estática;
- preservar a curvatura da região inferior;
- adicionar a abertura e a trava separadamente;
- evitar frestas nas emendas do colisor.

A malha física pode ser mais simples que a visual, desde que as bolas não atravessem a câmara nem fiquem presas nas junções.

---

# 4. Estrutura da máquina

```text
GloboSorteio
├── Base
├── Suportes
├── Camara
│   ├── MalhaVisual
│   ├── ColisorInterno
│   └── AberturaInferior
├── RotorA
│   ├── Eixo
│   ├── Cubo
│   ├── Bracos
│   ├── PasVisuais
│   └── ColisoresDasPas
├── RotorB
│   ├── Eixo
│   ├── Cubo
│   ├── Bracos
│   ├── PasVisuais
│   └── ColisoresDasPas
├── ReservatorioSuperior
│   ├── Tubos
│   └── Travas
├── Captura
│   ├── Alavanca
│   ├── Abertura
│   └── SuporteDaBola
└── Canaleta
    ├── SuperficieDeRolamento
    ├── LimitadorFinal
    └── AreaDeApresentacao
```

As imagens oficiais servem como referência visual. As medidas e conexões internas que não forem visíveis podem ser adaptadas ao jogo.

---

# 5. Rotores e pás

## 5.1. Regras observadas

| Característica | Regra inicial |
|---|---|
| Quantidade de rotores | **2** |
| Sentido | Opostos |
| Mudança de velocidade | Os dois desaceleram juntos |
| Velocidade normal | Aproximadamente **35,5 RPM** para começar |
| Velocidade lenta | Aproximadamente **14,5 RPM** para começar |
| Referência visual | **3 pás** na sequência acompanhada |
| Início da captura | Próximo ao alinhamento de uma pá com a vertical inferior |
| Retomada | Quando a pá seguinte chega à vertical inferior |

**Não confirmado:** se cada rotor possui exatamente três pás, se as pás estão distribuídas igualmente e se os rotores têm o mesmo módulo de RPM.

## 5.2. Organização inicial

Para criar algo funcional sem esperar novas medições:

- modele dois conjuntos giratórios independentes;
- use três referências angulares no conjunto que controla o ciclo;
- se adotar distribuição igual, coloque as referências a **120°**;
- ajuste visualmente as pás do outro rotor;
- controle a desaceleração dos dois conjuntos de forma sincronizada.

Os **120° são uma escolha de modelo**, baseada em três referências igualmente espaçadas. Não foram confirmados como medida da máquina real.

## 5.3. Movimento físico

As pás devem ter:

- geometria visual;
- colisor;
- posição angular;
- velocidade angular;
- capacidade de transferir movimento às bolas.

Para a primeira versão, os rotores podem ser **cinemáticos**: o algoritmo controla sua rotação e a física resolve o contato com as bolas.

A velocidade da superfície da pá deve ser considerada na colisão. Não basta girar apenas a aparência.

---

# 6. Bolas

## 6.1. Referência da CAIXA

A Agência Gov informou que as bolas das loterias CAIXA são de borracha maciça, com **66 g** de massa e **50 mm** de diâmetro. A fonte não informa no trecho consultado o método de medição, a temperatura ou as tolerâncias individuais.

| Propriedade | Valor inicial | Tipo |
|---|---:|---|
| Material de referência | Borracha maciça | Declarado |
| Diâmetro | **0,050 m** | Declarado e convertido |
| Raio | **0,025 m** | Calculado |
| Massa | **0,066 kg** | Declarado e convertido |
| Forma física | Esfera | Modelo |
| Corpo | Dinâmico | Decisão de implementação |

## 6.2. Momento de inércia

Para uma esfera homogênea ideal:

\[
I = \frac{2}{5}mr^2
\]

Com os valores acima:

\[
I = 0{,}0000165\ \text{kg·m}^2
\]

**Tipo:** cálculo teórico. A distribuição real de massa da bola da CAIXA não foi medida nas fontes consultadas.

Caso a biblioteca física calcule automaticamente o tensor de inércia a partir de uma esfera e sua massa, esse cálculo pode ser usado como ponto de partida.

## 6.3. Estado de cada bola

```text
NoReservatorio
NaCamara
EmCaptura
NoSuporteDeSaida
NaCanaleta
NoReceptor
```

Cada bola deve guardar:

- número;
- cor;
- posição;
- orientação;
- velocidade linear;
- velocidade angular;
- massa;
- raio;
- estado atual.

## 6.4. Cores da CAIXA

| Final | Cor |
|---:|---|
| 0 | Branca |
| 1 | Vermelha |
| 2 | Amarela |
| 3 | Verde |
| 4 | Marrom |
| 5 | Azul |
| 6 | Rosa |
| 7 | Preta |
| 8 | Cinza |
| 9 | Laranja |

Fonte: regra de identificação publicada pela CAIXA.

## 6.5. Números na superfície

As imagens mostram o número repetido em diferentes regiões da bola.

A fonte da Happy 8 informa **12 marcações numéricas por bola**, mas isso não confirma a quantidade usada nas bolas da CAIXA.

**Para o jogo:** usar inicialmente 12 marcações distribuídas pela superfície como referência visual ajustável.

---

# 7. Física das bolas

## 7.1. Colisões necessárias

```text
Bola × bola
Bola × parede interna
Bola × pá
Bola × trava
Bola × suporte de saída
Bola × canaleta
Bola × limitador final
Bola × bola no receptor
```

## 7.2. Parâmetros por contato

Cada par de materiais deve permitir ajuste de:

- restituição;
- atrito estático;
- atrito cinético;
- resistência ao rolamento, se o motor físico ou o modelo escolhido oferecer suporte;
- amortecimento adicional, se necessário.

### Valores reais encontrados

| Propriedade | Situação |
|---|---|
| Restituição bola da CAIXA × acrílico | **Não encontrada nas fontes** |
| Atrito estático bola × acrílico | **Não encontrado nas fontes** |
| Atrito cinético bola × acrílico | **Não encontrado nas fontes** |
| Restituição bola × bola | **Não encontrada nas fontes** |
| Atrito bola × bola | **Não encontrado nas fontes** |
| Resistência ao rolamento da bola na canaleta | **Não encontrada nas fontes** |

Para executar o jogo, esses parâmetros precisarão de **valores de teste**. Eles devem ser identificados como parâmetros de calibração do jogo, e não como propriedades medidas da bola real.

---

# 8. Reservatório superior

## 8.1. Função

Armazenar as bolas antes do início do sorteio e liberá-las para dentro da câmara.

A CAIXA informa que as bolas são colocadas em um repositório e liberadas automaticamente para o globo quando o equipamento é acionado.

## 8.2. Componentes

```text
Reservatorio
├── Tubos transparentes
├── Compartimentos das bolas
├── Suportes
└── Sistema de liberação
```

## 8.3. Comportamento no jogo

1. As bolas começam organizadas no reservatório.
2. Ao iniciar, as travas são liberadas.
3. As bolas caem na câmara.
4. Os rotores entram em funcionamento.
5. O sistema inicia a mistura.

**Dimensões e mecanismo real dos tubos:** não encontrados. Podem ser ajustados para facilitar a queda das bolas no protótipo.

---

# 9. Sistema de captura

## 9.1. Componentes

```text
Captura
├── Abertura inferior
├── Trava ou alavanca
├── Região de retenção
├── Saída para a canaleta
└── Sensor lógico de captura
```

A aparência externa pode seguir as imagens oficiais.

O funcionamento interno exato da máquina real não foi encontrado. Portanto, a implementação pode usar um mecanismo simplificado que:

- abra uma passagem;
- permita a entrada de uma bola;
- reconheça que uma bola atravessou;
- impeça a captura de outra durante o mesmo ciclo;
- conduza a bola ao suporte de saída.

## 9.2. Regra observada

No seu recorte:

1. A alavanca começa a abrir.
2. Os dois rotores desaceleram.
3. Uma pá se aproxima do alinhamento vertical inferior.
4. Uma bola é capturada.
5. A pá seguinte chega ao alinhamento.
6. Os rotores retornam à velocidade normal.
7. A bola segue para a canaleta.

**Momento exato de fechamento da trava dentro da máquina:** manter configurável.

## 9.3. Intervalo de captura

Nos eventos anotados por você, os intervalos entre aberturas ficaram em:

| Intervalo observado | Tempo calculado |
|---|---:|
| Primeira → segunda abertura | **6,590 s** |
| Segunda → terceira abertura | **6,548 s** |
| Terceira → quarta abertura | **6,298 s** |

**Tipo:** calculado a partir das suas marcações em um recorte de vídeo.

Para o jogo, use como regra principal:

> **Contagem de voltas e alinhamento das pás.**

O intervalo em segundos será consequência da velocidade dos rotores e da duração da fase lenta. Os tempos observados servem para comparar e ajustar o resultado.

---

# 10. Ciclo dos rotores e da captura

```mermaid
flowchart TD
    A["Mistura normal"] --> B["Contar voltas"]
    B --> C["Aguardar alinhamento"]
    C --> D["Abrir trava e desacelerar"]
    D --> E["Capturar uma bola"]
    E --> F["Próxima pá na vertical"]
    F --> G["Retomar velocidade normal"]
    G --> H{"Sorteio concluído?"}
    H -- "Não" --> A
    H -- "Sim" --> I["Encerrar captura"]
```

## Estado: mistura normal

- Rotores em sentidos opostos.
- Velocidade inicial: aproximadamente **35,5 RPM**.
- Bolas permanecem dinâmicas.
- Contar as passagens da pá de referência.

## Estado: preparação da captura

- Após aproximadamente **três voltas**, aguardar o alinhamento definido.
- Abrir a trava.
- Iniciar desaceleração simultânea.

## Estado: captura lenta

- Manter os dois rotores em movimento lento.
- Velocidade média inicial de teste: aproximadamente **14,5 RPM**.
- Permitir a passagem de uma bola.
- Impedir que uma segunda bola seja capturada no mesmo ciclo.

## Estado: retomada

- Quando a próxima pá atingir a vertical inferior, iniciar a retomada.
- Aumentar a velocidade dos rotores até a velocidade normal.
- Reiniciar a contagem do ciclo.

### Ponto configurável

As marcações corrigidas mostram um padrão próximo de três voltas, mas a fase exata em que a contagem reinicia ainda precisa ser ajustada no protótipo. Exponha:

- quantidade de voltas;
- ângulo de abertura;
- ângulo de retomada;
- duração da desaceleração;
- duração da aceleração;
- velocidade normal;
- velocidade lenta.

---

# 11. Canaleta e receptor

## 11.1. Comportamento observado

As bolas:

- caem primeiro em um suporte;
- começam a rolar quando a alavanca fecha;
- percorrem a canaleta;
- podem colidir com o final;
- podem colidir com bolas já presentes;
- podem voltar e mudar de direção;
- param gradualmente.

A próxima captura pode acontecer **enquanto a bola anterior ainda está em movimento**.

## 11.2. Eventos observados no seu recorte

| Bola | Do início da rolagem ao primeiro contato no final ou com outra bola | Da queda no suporte até parar |
|---|---:|---:|
| Primeira | **2,794 s** | **8,634 s** |
| Segunda | **2,961 s** | **6,757 s** |
| Terceira | **2,461 s** | **5,047 s** |

**Tipo:** intervalos calculados a partir das suas marcações.
**Método:** identificação manual de eventos na linha do tempo.
**Condições:** bolas da Happy 8 no vídeo; inclinação, comprimento e parâmetros de contato não medidos.

Esses tempos servem como **referência de comportamento**, não como obrigação exata do jogo.

## 11.3. Implementação

- A canaleta deve ter um colisor.
- As bolas continuam sendo corpos dinâmicos depois da captura.
- O receptor deve impedir que as bolas caiam para fora.
- O fim da canaleta deve permitir impacto e retorno.
- A próxima bola pode colidir com as anteriores.
- O ciclo de captura não deve esperar a bola anterior parar.

A inclinação da canaleta é um parâmetro visual e físico ajustável; **valor real não encontrado nas fontes**.

---

# 12. Configurações de sorteio

## Mega-Sena

| Propriedade | Valor |
|---|---:|
| Bolas | **60** |
| Numeração | **01 a 60** |
| Quantidade sorteada | **6** |
| Repetição no mesmo sorteio | Não |

Fonte: regras da CAIXA.

## Happy 8

| Propriedade | Valor |
|---|---:|
| Bolas | **80** |
| Numeração | **01 a 80** |
| Quantidade sorteada | **20** |

Fonte: descrição do jogo e do equipamento chinês.

---

# 13. Dados sugeridos em Rust

Esta estrutura é independente de uma biblioteca física específica:

```rust
#[derive(Debug, Clone)]
pub struct GlobeConfig {
    pub chamber: ChamberConfig,
    pub ball: BallConfig,
    pub rotors: RotorConfig,
    pub capture: CaptureConfig,
    pub draw: DrawConfig,
}

#[derive(Debug, Clone)]
pub struct ChamberConfig {
    /// Aproximação inicial baseada no diâmetro nominal da Stresa.
    pub internal_diameter_m: f32,

    /// Espessura visual ajustável.
    pub wall_thickness_m: f32,
}

#[derive(Debug, Clone)]
pub struct BallConfig {
    pub radius_m: f32,
    pub mass_kg: f32,

    /// Parâmetros de teste: ainda sem medições da bola real.
    pub restitution_ball_ball: f32,
    pub restitution_ball_wall: f32,
    pub friction_ball_ball: f32,
    pub friction_ball_wall: f32,
}

#[derive(Debug, Clone)]
pub struct RotorConfig {
    pub normal_rpm_a: f32,
    pub normal_rpm_b: f32,

    pub slow_rpm_a: f32,
    pub slow_rpm_b: f32,

    pub direction_a: RotationDirection,
    pub direction_b: RotationDirection,

    /// Referências visuais usadas pelo controle do ciclo.
    pub reference_blade_count: u32,
}

#[derive(Debug, Clone)]
pub struct CaptureConfig {
    pub reference_rotations_between_draws: u32,

    /// Alinhamento inferior usado como referência.
    pub opening_angle_rad: f32,

    /// Deslocamento angular até a próxima pá de referência.
    pub slow_phase_angle_rad: f32,

    /// Durações de teste, a calibrar no jogo.
    pub deceleration_seconds: f32,
    pub acceleration_seconds: f32,
}

#[derive(Debug, Clone)]
pub struct DrawConfig {
    pub first_number: u32,
    pub last_number: u32,
    pub draw_count: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum RotationDirection {
    Clockwise,
    CounterClockwise,
}
```

### Parâmetros conhecidos e parâmetros de teste

A estrutura usa `f32` para propriedades físicas porque o jogo precisa de valores para rodar. Porém, nesta ficha:

- raio, massa e referências de RPM possuem as origens descritas acima;
- atrito, restituição, espessura e tempos de aceleração precisam ser escolhidos e calibrados no projeto;
- esses valores de teste não devem ser apresentados como medições reais.

---

# 14. Estados do sorteio em Rust

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawState {
    Loading,
    ReleasingBalls,
    Mixing,
    WaitingForAlignment,
    SlowingForCapture,
    Capturing,
    ReturningToNormalSpeed,
    Finishing,
    Finished,
}
```

A canaleta deve continuar sendo simulada **independentemente** do estado principal:

```text
Sistema do globo:
    mistura
    desaceleração
    captura
    retomada

Sistema da canaleta:
    queda
    rolamento
    colisões
    repouso
```

Isso permite que uma bola continue rolando enquanto a máquina prepara a próxima captura.

---

# 15. Funções principais

```rust
fn create_draw_balls();
```

Cria as bolas de acordo com a modalidade.

```rust
fn release_balls_into_chamber();
```

Libera as bolas do reservatório.

```rust
fn update_rotor_motion();
```

Atualiza posição e velocidade dos rotores.

```rust
fn count_reference_rotations();
```

Conta as voltas da pá de referência.

```rust
fn crossed_bottom_alignment();
```

Detecta se uma pá atravessou a vertical inferior entre dois passos da física.

```rust
fn open_capture_gate();
```

Abre a trava e inicia a fase de captura.

```rust
fn slow_rotors_together();
```

Desacelera os dois rotores de forma sincronizada.

```rust
fn detect_captured_ball();
```

Identifica a bola que atravessou a região de captura.

```rust
fn prevent_second_capture();
```

Impede a entrada de outra bola no mesmo ciclo.

```rust
fn resume_rotor_speed();
```

Retoma a velocidade normal.

```rust
fn update_exit_track();
```

Mantém a física das bolas na canaleta e no receptor.

```rust
fn finish_draw();
```

Encerra a captura depois que a quantidade desejada foi sorteada.

## Detecção de alinhamento

Não use apenas:

```rust
angle == target_angle
```

A pá pode passar pelo ângulo-alvo entre dois passos da simulação. Detecte se o alvo foi **atravessado entre a posição angular anterior e a atual**, considerando também a passagem de uma volta para a seguinte e o sentido de rotação.

---

# 16. Critérios para considerar a primeira versão pronta

A primeira versão será funcional quando:

- [ ] a câmara contiver as bolas sem atravessamentos frequentes;
- [ ] os dois rotores misturarem as bolas em sentidos opostos;
- [ ] ambos desacelerarem juntos durante a captura;
- [ ] a abertura ocorrer próxima ao alinhamento configurado;
- [ ] apenas uma bola for registrada por ciclo;
- [ ] a bola capturada sair fisicamente para a canaleta;
- [ ] as bolas rolarem, colidirem e pararem no receptor;
- [ ] a captura seguinte puder ocorrer enquanto a anterior ainda se move;
- [ ] o sorteio encerrar após a quantidade configurada;
- [ ] massa, raio, RPM, atrito, restituição e tempos puderem ser ajustados.

---

# 17. Dados ainda desconhecidos

| Dado | Situação |
|---|---|
| Diâmetro interno real da Stresa | Não confirmado |
| Espessura da câmara | Não encontrada |
| Geometria e dimensões exatas das pás | Não encontradas |
| Distribuição exata das pás entre os rotores | Não confirmada |
| RPM independente do segundo rotor | Não medida |
| Perfil exato de aceleração e desaceleração | Não medido |
| Desenho interno da captura | Não encontrado |
| Dureza da bola da CAIXA | Não encontrada |
| Atrito e restituição dos pares de materiais | Não encontrados |
| Inclinação real da canaleta | Não encontrada |
| Comprimento real da canaleta | Não encontrado |

Esses dados **não impedem a primeira versão**. Eles ficam como parâmetros de ajuste.

Minha dica: para o jogo, comece com um **globo simplificado, bolas físicas e dois rotores ajustáveis**. Depois adicione a captura e a canaleta. Assim você consegue acertar primeiro a mistura e só então calibrar o ciclo completo.
