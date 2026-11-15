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

Estados: **pendente**, **respondida**, **parcial** ou **lacuna**.

| ID | Pergunta | Decisão que sustenta | Depende de | Estado |
|---|---|---|---|---|
| S1 | Na Stresa, o que é o "sistema de mistura com rotação reversa dupla": quais peças giram, em torno de que eixos e em que sentidos, segundo o fabricante, patentes da Ryo-Catteau e vídeos de sorteios com a máquina? | Modelo cinemático do globo na F6 | — | respondida: patente e observação das máquinas da Caixa (Globo, §2 e §7) |
| S2 | Que geometria e materiais a Stresa tem: diâmetro e espessura da esfera, material da parede, elementos internos, abertura de entrada e de saída, capacidade e diâmetros de bola compatíveis (em especial 50 mm)? | Geometria do globo e do modelo 3D; compatibilidade com as bolas da Caixa | S1 | parcial: 700 mm e acrílico provável; espessura e barras desconhecidas (Globo, §2) |
| S3 | Com que velocidades de rotação e por quanto tempo a Stresa (ou máquinas de gravidade comparáveis) mistura antes e entre as capturas, segundo fabricante, procedimentos de loteria ou vídeos medidos? | Parâmetros de rotação e de tempo da F6 | S1 | parcial: cerca de 37 rpm na frente, incerto; 7 a 9 s entre capturas (Globo, §5) |
| S4 | Em que regime as bolas se movem num globo com poucas bolas (60 bolas de 50 mm numa esfera de 700 mm): número de Froude, grau de enchimento, regimes de tambor rotativo, e que velocidades de impacto bola–bola e bola–parede isso produz? | Faixa de velocidade das tabelas da bola (hipótese de 0 a 6 m/s da F1) e passo da F4 | S1, S3 | respondida: camada de cerca de 8 cm, impactos até 3,6 m/s (Globo, §4) |
| S5 | Como a Stresa captura uma bola por vez (tubo, gaveta, sucção, braço) e que física envolve a captura? | Mecanismo de captura da F6 | S1, S2 | respondida: alçapão no fundo, tubo e rampa (Globo, §2) |
| S6 | Que espessura e que apoio tem a parede do globo, e o que as fontes dizem sobre a restituição e o atrito de borracha contra uma parede de policarbonato fina e curva? | Contato bola–globo da F5; risco da parede fina registrado na F1 | S2 | lacuna: espessura e apoio desconhecidos; risco para a F5 (Globo, §4) |
| S7 | Que exigências de fabricantes, certificadoras e loterias existem para demonstrar que a mistura de um globo mecânico é boa (ensaios, critérios), sem entrar em estatística de sorteios reais? | Demonstrações da F7 e métrica de mistura | — | parcial: sem critério numérico publicado; métrica é decisão da F7 (Globo, §7) |

## Regras de evidência

As mesmas do dossiê da bola de sorteio:
- **Fonte direta sempre:** página ou documento do fabricante, patente, procedimento oficial ou artigo.
- **Não contam como fonte:** resposta de IA, relatório gerado por caderno de IA e página que só repete outra.
- **Vídeo é observação:** mostra o que acontece, não como foi construído. Cada medida tirada de vídeo registra o método (escala usada, quadros contados).
- **Situação de cada dado:** fabricante, patente, procedimento, medido, observado em vídeo, derivado, hipótese ou desconhecido.
- Nenhum nome de arquivo leva `:`.
