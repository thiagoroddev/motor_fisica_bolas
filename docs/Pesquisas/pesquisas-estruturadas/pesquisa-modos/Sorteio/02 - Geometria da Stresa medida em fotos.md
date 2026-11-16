# Geometria da Stresa medida em fotos

Arquivo do modo Sorteio. Complementa `01 - Globo Stresa, mistura e captura.md` com as medidas que o modelo 3D e a física do globo precisam, e corrige a estrutura descrita ali.

## Identificação e estado

- **Tarefa:** `TASK-RF-029` (F6a do épico `TASK-RF-023`), em 16/11/2026.
- **Estado:** base da geometria da F6a. Os números estão em `assets/sorteio/globo_stresa.json`, a fonte única da física e do modelo 3D.
  - *Avaliação do mantenedor (16/11/2026):* as hastes e as pás desta versão seguem as fotos só como orientação.
  - As medidas por proporção daqui não bastam para a forma das pás e a inclinação das hastes; o próximo passo é sobrepor o modelo às fotos.
  - O objetivo do modo está em `03 - Ficha do globo para o modelo 3D funcional.md`.
- **Fontes:** dez fotos enviadas pelo mantenedor em 16/11/2026. Elas estão em `fotos/` (repositório privado; são de terceiros), com um índice do que cada uma mostra.
  - site da Ryo-Catteau: a versão cinza de frente e a máquina inteira;
  - oficina com duas máquinas lado a lado;
  - estúdio de TV, de três quartos;
  - versão branca, de frente e de lado;
  - estúdio da loteria chinesa;
  - close da transmissão da Caixa.
- **Estrutura:** confirmada pelo mantenedor na mesma data (§1).

Situações usadas: **mantenedor** (descrição dele da máquina), **observado em foto** (com o método), **derivado**, **hipótese** e **desconhecido**.

## Método

- **Grade:** cada foto recebeu uma grade com coordenadas de pixel (ffmpeg), e as bordas foram lidas em ampliações de 4 a 8 vezes.
- **Régua:** a bola de 50 mm, dos dois jeitos:
  - solta dentro da esfera (28 a 29 px na foto frontal oficial);
  - encostada nas outras na bandeja da frente (26 px na foto da máquina inteira).
- **Conferência:** o diâmetro de 700 mm do fabricante.
- **Precisão:** de 5 a 10%. A perspectiva muda a escala com a profundidade, porque as bolas ficam atrás do aro e a bandeja fica na frente.

## 1. O que é fixo e o que gira

| Parte | O que é | Situação |
|---|---|---|
| Aro de alumínio e janela da frente | fixos, presos à estrutura; o aro fica um pouco à frente do centro da esfera | observado em foto |
| Calota de trás | gira, com 4 pás transparentes do mesmo material do globo | mantenedor |
| Cubo e 3 hastes | presos ao eixo central, vindo de trás; giram no sentido oposto ao da calota e atravessam o caminho das bolas | mantenedor e observado em foto |
| Acionamento | eixo e correia atrás da esfera, com motor na base | observado em foto (estúdio de TV, oficina) |
| Emenda entre a parte fixa e a que gira | perto do plano do centro da esfera | observado em foto (estúdio de TV), com incerteza alta |

**As duas leituras da calota.** A patente (fonte [1] do arquivo 01) descreve a esfera parada e duas peças concêntricas girando: uma central com barras e um anel com barras. O mantenedor descreve as 4 pás como "parte do globo que gira". As duas leituras cabem nas fotos:
- (a) a parede de trás gira junto com as pás;
- (b) uma peça transparente com as pás gira rente à parede de trás, que fica parada.

Para a bola, a diferença está no atrito com a parede de trás: ela é arrastada em (a) e não é em (b). O modelo segue a leitura do mantenedor, (a), e deixa um parâmetro (`calota.parede_gira`) para trocar. Um close em movimento decide.

## 2. Medidas

| Item | Medida | Como saiu | Confiança |
|---|---|---|---|
| Esfera | **~710 mm por fora** | silhueta de 405 px contra bolas de 28,5 px na foto frontal oficial | média; confirma os 700 mm do fabricante como medida externa |
| Esfera por dentro | **690 mm adotados** | 700 mm menos a parede, que é fina demais para medir | derivado |
| Aro | ~680 mm por fora, ~600 mm por dentro, ~40 mm de largura | foto frontal oficial | média |
| Posição do aro | ~0,22 do raio à frente do centro (~75 mm) | elipse do aro e silhueta na foto da oficina, supondo esfera | média |
| Profundidade da câmara | ~0,6 do diâmetro (~430 mm), do aro ao fundo de trás | derivado da linha anterior | média |
| Cubo | disco de ~210 mm (0,30 do diâmetro interno do aro); placa recortada de ~230 mm na versão cinza | close da Caixa e foto frontal oficial | média |
| Posição do cubo | no eixo, 10 a 15 cm atrás do centro | paralaxe no close da Caixa e hastes de ~0,3 m que precisam caber | baixa |
| Hastes | 3, a 120°, de ~8 mm de diâmetro, do cubo até 3 a 5 cm da parede, inclinadas para a frente | fotos frontal, da oficina e de lado da versão branca | média para o número, baixa para a inclinação |
| Pontas das hastes | placas âmbar pequenas (~5 × 6 a 14 cm) na versão cinza; peças brancas pequenas na versão branca | fotos | baixa |
| Pás da calota | 4, transparentes e curvas, do centro de trás até a casca | mantenedor e foto de lado da versão branca | alta para o número; forma, altura e espessura desconhecidas |
| Tubos de entrada | ~55 a 60 mm de diâmetro e ~0,5 m de altura na versão cinza (5 tubos); 10 tubos na Caixa (2026) | foto da máquina inteira | média |
| Altura da esfera | centro ~450 mm e fundo ~125 mm acima do tampo da base | foto da máquina inteira | média |
| Bloco de captura | transparente, ~120 mm de largura e ~125 mm de altura, entre as pernas | foto da máquina inteira | média |
| Bandejas | ~0,55 a 0,6 m; duas com 11 bolas cada na versão cinza, uma com 6 na Caixa | fotos | média |
| Máquina inteira | ~1,5 m de altura; base de ~0,68 m de largura | foto da máquina inteira | média |

## 3. Correções ao arquivo 01

- **Cubo:** não fica na frente. As fotos frontais enganam: o cubo vem de um eixo pela parede de trás e fica perto do centro. As vistas de lado e a paralaxe no close da Caixa mostram isso.
- **Barras da frente:** as "três barras largas da frente" são as 3 hastes finas, presas ao cubo.
- **Barras de trás:** as "perto de oito barras finas atrás", na versão branca, não se confirmam. O mantenedor contou 4 pás transparentes na calota que gira.
- **Os dois braços curvos** que sustentam o cubo existem só na versão cinza. A máquina da Caixa não tem.
- **"Esfera parada":** a leitura do mantenedor é que a calota de trás gira (§1).

## 4. Incertezas que viram parâmetro

Ficam no `assets/sorteio/globo_stresa.json`, com valor inicial e origem. A F5 calibra contra vídeo.
- Inclinação das hastes e posição do cubo.
- Forma, altura e espessura das pás. Na física, cada pá é uma placa plana; no modelo, ela é curva.
- Rotação da calota de trás, que não foi medida. Começa com o mesmo módulo das hastes, em sentido oposto.
- Se a parede de trás gira ou só as pás (§1).
- Espessura da parede e posição da emenda.
- Material: acrílico provisório até a F5.
