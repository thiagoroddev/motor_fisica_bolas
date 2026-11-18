# Geometria da Stresa medida em fotos

## Ilustração proposta por IA · avaliação para a F6b

O mantenedor enviou `fotos/27-ilustracao-ia-projeto-cad-stresa.png` como sugestão em 17/11/2026. É uma imagem raster gerada por IA; não foi apresentado um CAD editável, um método de medição ou um conjunto de pontos sobre fotos. Portanto, não é evidência independente das medidas nem da construção interna. Várias cotas reproduzem estimativas já presentes neste documento.

- **Útil como roteiro visual:** vistas frontal, lateral e traseira, corte longitudinal, detalhes da pá, aro, tubos e saída ajudam a planejar desenhos separados e a verificar conexões e folgas.
- **Esfera:** o fabricante informa esfera de 700 mm, mas não esclarece se o diâmetro é externo ou interno. A ilustração rotula esse valor como diâmetro externo oficial sem sustento. Os 690 mm internos são uma escolha derivada, não medição oficial.
- **Precisão:** a afirmação geral de 5–10% na ilustração não tem levantamento de erro associado; as dimensões devem ser reavaliadas por peça e foto. A perspectiva, a variação de configuração e partes encobertas impedem atribuir essa precisão indistintamente.
- **Pás nas hastes:** a ilustração mostra hastes sem representar claramente as placas com abas desenhadas pelo mantenedor em `fotos/24-esboco-pa-do-mantenedor.png`. Estudar a forma nas fotos e no esboço antes de desenhar ou alterar contatos.
- **Parede e rotores:** as fotos e a patente deixam em aberto se a parede traseira gira com as quatro pás; a ilustração escolhe uma das hipóteses. A configuração atual usa `parede_de_tras_gira: false`, e a hipótese alternativa continua disponível. O desenho não resolve a divergência.
- **Acionamento e captura:** correias, motores, eixo, suportes e interior da saída aparecem na imagem sem evidência rastreável para cada peça; servem como ideias, não como descrição comprovada. A sequência visível de captura deve ser verificada separadamente nos quadros de vídeo.
- **Cotas e variantes:** os 430 mm da câmara e 500 mm dos tubos são estimativas deste levantamento para referências fotográficas anteriores; o JSON da versão Caixa adota faixa de 270 mm e tubos de 360 mm. As medidas não se referem necessariamente aos mesmos pontos nem à mesma versão. A cota de 210 mm do cubo também não deve ser confundida automaticamente com o raio de 45 mm do cubo do agitador no JSON. Conferir a correspondência antes de alterar o modelo.

A imagem não substitui os desenhos cotados rastreáveis às fotos. Em particular, não usar a própria ilustração como régua para gerar ou validar as medidas que ela apresenta.

## Estudo das abas da pá desenhada pelo mantenedor

O esboço `fotos/24-esboco-pa-do-mantenedor.png` mostra uma face central e uma aba em cada lado. Para uma primeira aproximação visual, foram lidas na imagem as extremidades das bordas externas: esquerda aproximadamente `(159, 162)` a `(174, 259)` px; direita `(394, 162)` a `(377, 253)` px. As inclinações projetadas em relação à vertical são, respectivamente, `atan(15/97) ≈ 8,8°` e `atan(17/91) ≈ 10,6°`. Adota-se **10° como hipótese ajustável** para as abas no protótipo; a espessura das linhas, a natureza esquemática do desenho e a ausência de uma vista ortogonal cotada impedem tratar esse ângulo como medida tridimensional ou especificação real. As duas abas se abrem simetricamente para fora da placa; o contato físico deve acompanhar a mesma inclinação.

### Limites das vistas disponíveis

| Referência | Formato | O que permite observar | Limite para cotas |
|---|---:|---|---|
| `01-stresa-cinza-frente-site-oficial.png` | 454 × 428 px | Aro, três hastes e placas nas pontas da versão cinza, quase de frente. | Outra variante; profundidade e inclinação das abas não são identificáveis de frente. |
| `05-stresa-branca-frente.png` | 394 × 536 px | Aro, haste central e reservatório de uma versão branca. | Perspectiva oblíqua e reflexos; não é a mesma configuração da bandeja Caixa. |
| `10-stresa-branca-lateral-interior-melhor.webp` | 410 × 617 px | Profundidade aparente, hastes inclinadas e placas nas pontas. | Vista de três quartos, com refração na câmara; não mede diretamente profundidade ou ângulo 3D. |
| `26-caixa-hastes-vista-frontal.png` | 1054 × 1011 px | Três hastes, cubo e aro da versão mostrada na transmissão. | Câmara parcialmente cortada; movimento e bolas encobrem detalhes das pontas e saída. |

As dimensões em pixels foram extraídas dos próprios arquivos com `ffprobe`. Estas vistas servem para comparação qualitativa e identificação de marcos, não para declarar erro de ajuste de 3%: é necessário calibrar câmeras e marcar pontos correspondentes na mesma versão, com incerteza, antes de reivindicar esse critério.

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

Para a bola, a diferença está no atrito com a parede de trás: ela é arrastada em (a) e não é em (b). A F6a seguiu a leitura (a); na configuração F6b atual, `camara.parede_de_tras_gira` está em `false`, escolhendo provisoriamente (b). Um close em movimento pode ajudar a decidir.

## 2. Medidas

| Item | Medida | Como saiu | Confiança |
|---|---|---|---|
| Esfera | **~710 mm por fora** | silhueta de 405 px contra bolas de 28,5 px na foto frontal oficial | estimativa compatível com o valor nominal de 700 mm; não confirma se este é interno ou externo |
| Esfera por dentro | **690 mm adotados** | 700 mm menos a parede, que é fina demais para medir | derivado |
| Aro | ~680 mm por fora, ~600 mm por dentro, ~40 mm de largura | foto frontal oficial | média |
| Posição do aro | ~0,22 do raio à frente do centro (~75 mm) | elipse do aro e silhueta na foto da oficina, supondo esfera | média |
| Profundidade da câmara | ~0,6 do diâmetro (~430 mm), do aro ao fundo de trás | derivado da linha anterior | média |
| Cubo | disco de ~210 mm (aproximadamente 0,30 do diâmetro nominal da esfera); placa recortada de ~230 mm na versão cinza | close da Caixa e foto frontal oficial | estimativa; identificar peça e perspectiva antes de comparar com o JSON |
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
