# Roteiro de pesquisa do modo Sorteio

Roteiro aberto pela `TASK-RF-026` (F3 do épico `TASK-RF-023`, simulador de sorteio de alta fidelidade). Resultado: `01 - Globo Stresa, mistura e captura.md`, nesta pasta.

## Cenário

Um globo de sorteio mecânico mistura 60 bolas numeradas de borracha maciça e captura uma por vez. O modo é **demonstração física**, não um jogo nem uma réplica de sorteios reais. Ninguém controla as bolas; o operador só liga a mistura e a captura.

**Globo de referência:** a Stresa da Ryo-Catteau, escolhida pelo mantenedor ao responder a pergunta P3 do épico. Esfera de 700 mm, "sistema de mistura com rotação reversa dupla" e até 100 bolas, segundo o fabricante (`pesquisa-bolas/bola-de-sorteio/1. Levantamento de características estáticas - bola de sorteio.md`, §2).

**Bolas:** as 60 bolas de 66 g e 50 mm da Caixa. A combinação Stresa com bolas da Caixa é decisão de projeto.

## Corpos e contatos

| Corpo | Graus de liberdade | Contatos |
|---|---|---|
| Bola de sorteio (×60) | corpo rígido com deformação de contato, 6 graus de liberdade | outra bola, parede interna do globo, elementos internos da mistura, mecanismo de captura |
| Globo (esfera) | a levantar: gira, fica parado ou alterna | bolas |
| Elementos internos da mistura (pás, hastes, bandejas ou outro) | a levantar | bolas |
| Mecanismo de captura | a levantar | bola capturada |
| Ar dentro do globo | — | pergunta P4 do épico, antes da F6; fora desta rodada |

## Fronteira com as outras pesquisas

- **A bola:** dados próprios (massa, diâmetro, restituição, rigidez, atrito, rolamento) vêm de `pesquisa-bolas/bola-de-sorteio/`. Não se copiam aqui.
- **O contato entre duas bolas** como física geral vem da `pesquisa-fisica-geral/Pesquisa 12. Contato entre bolas/`.
- **Este modo pesquisa** o globo, a mistura, a captura, as velocidades que aparecem no globo e o contato bola–parede próprio da Stresa.

## Perguntas

### Continuação F6b · desenhos e captura

Objetivo: fundamentar as vistas 2D cotadas e o modelo funcional antes do ajuste visual 3D. Fontes: fotos 01–23, desenho fornecido pelo mantenedor em 17/11/2026 e suas marcações de vídeo na ficha 03. A esfera nominal de 700 mm é referência de escala, sem confirmação de ser diâmetro interno ou externo. Não transferir diretamente para outra profundidade a escala de uma fotografia em perspectiva.

| Pergunta focada | Decisão | Estado e próxima ação |
|---|---|---|
| Quais contornos e posições das pás, hastes, aro e tubos são observáveis nas vistas frontal e lateral? | Desenhos e geometria ajustável | Parcial; comparar fotos e desenho do mantenedor, anotando variante, pontos e incerteza. |
| Como o mecanismo isola uma bola e a libera para rolar? | Modelo da captura | Parcial; analisar quadros e registrar alternativas para o interior encoberto, sem confundir observação com hipótese. |
| Que tempos correspondem às aberturas, rotações e deslocamentos das bolas? | Parâmetros do ciclo e comparação | Parcial; marcações originais na ficha 03. O mantenedor esclareceu que são tempos de um recorte no editor; confirmar a precisão da parte fracionária antes de converter e rever os intervalos históricos que não conferem. |
| Quais cotas são oficiais, derivadas, estimadas ou adotadas? | Cotas dos desenhos | Parcial; diâmetro nominal documentado; demais cotas e tolerâncias devem identificar fonte e método. |

O desenho esquemático `04 - Estudo 2D da pa na haste.svg` distingue o formato fornecido pelo mantenedor dos números provisórios já existentes no JSON. Não é desenho de fabricação nem resultado de ajuste fotográfico.

As vistas `05 - Vistas 2D preliminares do globo.svg` expressam a configuração atual em escala para comparação; as cotas são derivadas do JSON, não medições novas das fotos. A vista lateral usa a hipótese geométrica de meia esfera mais faixa cilíndrica. A configuração de 615 mm de profundidade deve ser comparada ao levantamento de 430 mm, que usa outra interpretação e imagens de outra variante.

O perfil `06 - Perfil estimado da pa na haste.svg` registra a hipótese de 10° para as abas, derivada das linhas do esboço enviado pelo mantenedor, com as limitações da projeção explicitadas no documento 02.

Estados: **pendente**, **respondida**, **parcial** ou **lacuna**.

| ID | Pergunta | Decisão que sustenta | Depende de | Estado |
|---|---|---|---|---|
| S1 | Na Stresa, o que é o "sistema de mistura com rotação reversa dupla": quais peças giram, em torno de que eixos e em que sentidos, segundo o fabricante, patentes da Ryo-Catteau e vídeos de sorteios com a máquina? | Modelo cinemático do globo na F6 | — | respondida: patente e observação das máquinas da Caixa (Globo, §2 e §7) |
| S2 | Que geometria e materiais a Stresa tem: diâmetro e espessura da esfera, material da parede, elementos internos, abertura de entrada e de saída, capacidade e diâmetros de bola compatíveis (em especial 50 mm)? | Geometria do globo e do modelo 3D; compatibilidade com as bolas da Caixa | S1 | parcial: 700 mm e acrílico provável; espessura e barras desconhecidas (Globo, §2) |
| S3 | Com que velocidades de rotação e por quanto tempo a Stresa (ou máquinas de gravidade comparáveis) mistura antes e entre as capturas, segundo fabricante, procedimentos de loteria ou vídeos medidos? | Parâmetros de rotação e de tempo da F6 | S1 | parcial: cerca de 37 rpm na frente, incerto; 7 a 9 s entre capturas (Globo, §5) |
| S4 | Em que regime as bolas se movem num globo com poucas bolas (60 bolas de 50 mm numa esfera de 700 mm): número de Froude, grau de enchimento, regimes de tambor rotativo, e que velocidades de impacto bola–bola e bola–parede isso produz? | Faixa de velocidade das tabelas da bola (hipótese de 0 a 6 m/s da F1) e passo da F4 | S1, S3 | respondida: camada de cerca de 8 cm, impactos até 3,6 m/s (Globo, §4) |
| S5 | Como a Stresa captura uma bola por vez (tubo, gaveta, sucção, braço) e que física envolve a captura? | Mecanismo de captura da F6 | S1, S2 | parcial: saída inferior e trajetória externa observadas; mecanismo interno e isolamento da segunda bola não confirmados (Globo, continuação F6b) |
| S6 | Que espessura e que apoio tem a parede do globo, e o que as fontes dizem sobre a restituição e o atrito de borracha contra uma parede de policarbonato fina e curva? | Contato bola–globo da F5; risco da parede fina registrado na F1 | S2 | lacuna: espessura e apoio desconhecidos; risco para a F5 (Globo, §4) |
| S7 | Que exigências de fabricantes, certificadoras e loterias existem para demonstrar que a mistura de um globo mecânico é boa (ensaios, critérios), sem entrar em estatística de sorteios reais? | Demonstrações da F7 e métrica de mistura | — | parcial: sem critério numérico publicado; métrica é decisão da F7 (Globo, §7) |
| S8 | Como combinar entropia local do SO, dados ambientais da localidade escolhida e beacons físicos em tempo real numa semente `u64` mais aleatória sem quebrar o determinismo reproduzível nem depender de internet? | Gerador de semente e auditoria do modo Sorteio | — | respondida (`08 - Ambiente real, entropia em tempo real e impacto fisico na bola de sorteio.md`, §2) |
| S9 | Quais APIs públicas gratuitas e sem chave atendem seleção País → Estado → Cidade, busca por nome, abertura em cidade brasileira aleatória e leitura em tempo real de clima, altitude, poeira e fenômenos físicos? | Integração HTTP assíncrona, catálogo embutido e fallback offline | S8 | respondida (`08 - Ambiente real, entropia em tempo real e impacto fisico na bola de sorteio.md`, §3) |
| S10 | Qual é o impacto físico quantitativo real de gravidade $g(\phi, h)$, densidade do ar $\rho(T, P, RH)$, temperatura $T$ no COR da borracha natural e umidade/poeira no atrito sobre a bola de `66 g` / `50 mm`? | Decisão sobre o que entra no solver físico vs fica apenas na semente | S4, S6 | respondida: $g$ e $\rho$ exatos; $e(T)$ e $\mu(RH,\text{dust})$ entraram limitadas (`0,92..1,06` e `±5%`) após o SPIKE `TASK-SPIKE-002` e a correção geométrica `TASK-BG-004` (`08 - ...md`, §7) |
| S11 | O acoplamento físico ambiental (principalmente $e(T)$ e $\mu$) preserva o esvaziamento dos 10 tubos, a mistura e a retenção no `pino_trava` (`17,24 mm`) em cidades extremas? | Aprovação ou descarte dos modificadores físicos no modo Sorteio | S10 | respondida: o SPIKE `TASK-SPIKE-002` mostrou pulos do pino causados pela geometria da calha; após a `TASK-BG-004` (pino +8 mm, `25,24 mm`), 110 de 110 sorteios perfeitos nos cenários extremos |
| S12 | Como modelar a micro-vibração estrutural do próprio globo (excitação do motor/rotores + recuo dos impactos das 60 bolas na carcaça/pedestal, observável em vídeo) sem quebrar a estabilidade nem o determinismo? | Etapa de vibração estrutural do épico de realismo ambiental/físico | S1, S6, S11 | pendente (aberta por decisão do mantenedor em 03/12/2026; `08 - ...md`, §3.3) |

## Regras de evidência

As mesmas do dossiê da bola de sorteio:
- **Fonte direta sempre:** página ou documento do fabricante, patente, procedimento oficial ou artigo.
- **Não contam como fonte:** resposta de IA, relatório gerado por caderno de IA e página que só repete outra.
- **Vídeo é observação:** mostra o que acontece, não como foi construído. Cada medida tirada de vídeo registra o método (escala usada, quadros contados).
- **Situação de cada dado:** fabricante, patente, procedimento, medido, observado em vídeo, derivado, hipótese ou desconhecido.
- Nenhum nome de arquivo leva `:`.
