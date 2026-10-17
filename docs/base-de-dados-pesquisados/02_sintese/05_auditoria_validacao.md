# Auditoria inicial dos dados e da física

**Data:** 15/10/2026  
**Escopo:** primeira verificação independente da síntese existente, priorizando especificações de bolas e interpretações físicas de alto impacto. Isto ainda não é uma revisão completa das ~120 fontes.

## Método de validação

Cada valor deve ser tratado como uma observação com contexto, não como uma constante universal. Para cada registro, manter: grandeza e unidade; bola/modelo; fonte original e página, tabela ou figura; método; superfície; velocidade ou altura; pressão; temperatura/umidade; incerteza; e se o valor foi medido, regulamentado, derivado ou ajustado.

Regulamentos respondem “o que precisa passar no ensaio”; artigos de medição respondem “o que aquela amostra fez naquelas condições”; modelos calibrados respondem “o que reproduz um ensaio”. Esses três tipos de dado não devem ocupar o mesmo campo sem rótulo.

## Achados confirmados

| Prioridade | Dado/afirmação | Verificação | Encaminhamento |
|---|---|---|---|
| Alta | Basquete nº 7: circunferência e massa regulamentares | Pesquisa 2 conferiu FIBA Equipment 2026: tamanho 7 750–770 mm e 580–620 g; tamanho 6 715–730 mm e 510–550 g; tamanho 5 685–700 mm e 465–495 g; tamanho 5 leve 360–390 g. O ensaio de quique da FIBA é queda ≈1.800 mm e retorno da base a 1.035–1.085 mm; não declara COR intrínseco nem pressão universal. | **Atualizado** na tabela de bolas. Fonte e demais tamanhos: [02 — Dados normativos confirmados](../../segunda-pesquisa-bolas/processso-pesquisa/02-dados-normativos-confirmados.md). |
| Alta | Conversão do quique FIBA para `e ≈ 0,76–0,78` | Pela aproximação sem arrasto, `e = sqrt(h_retorno/h_queda)` dá 0,758–0,776. A FIBA regula as alturas do ensaio; ela não declara esse intervalo como COR medido. Com arrasto, a razão das alturas não é exatamente a razão das velocidades de saída e chegada. | Manter como **estimativa equivalente do ensaio**, não como restituição intrínseca da bola. Para calibrar `e`, usar velocidades imediatamente antes/depois do contato ou corrigir a trajetória do ar. |
| Alta | Deformação ITF da bola tipo 1 | O Apêndice I das [Rules of Tennis 2026](https://www.itftennis.com/media/7221/2026-rules-of-tennis-english.pdf), tabela da p. 19, dá tipo 1: deformação para a frente **0,56–0,74 cm** e de retorno **0,74–1,08 cm**. A faixa 0,495–0,600 cm não consta como valor atual nessa tabela. Tipos 2, 3 e altitude têm retorno 0,80–1,08 cm. | Encerrar o conflito no catálogo. Não inferir que tipo 1 tenha deformação para a frente menor por ser “mais rápido”; a tabela oficial dá a mesma faixa para os quatro tipos. |
| Alta | Deformação de retorno ITF interpretada como histerese direta | O método oficial ITF 2026 mede avanço e retorno em etapas diferentes: aplica a carga de ensaio, registra a leitura; comprime mais 2,54 cm; retorna à carga de ensaio e registra a segunda leitura. A diferença entre as duas leituras não é, por si só, energia dissipada. Para calcular perda de energia é preciso a curva força–deslocamento (área do ciclo), não apenas esses dois números. | Corrigir a frase em `04_bolas_pressurizadas.md` que chama a diferença de “medida direta da perda de energia”. Usar os limites ITF apenas como limites do ensaio de deformação. Fonte primária: [ITF 2026 Technical Booklet](https://www.itftennis.com/media/15639/2026-technical-booklet.pdf), método TB 03/01. |
| Alta | Futebol: densidade de 590 kg/m³ e parede de 5,5 mm | Aplicando a fórmula de casca esférica do próprio catálogo a `R=0,110 m`, `t=0,0055 m` e `ρ=590 kg/m³`, resulta `m_casca ≈ 0,469 kg`. Isso já excede a massa total máxima de 0,450 kg da bola, sem incluir câmara, válvula ou ar. | Não usar os três números juntos como propriedades físicas. Marcar a densidade como efetiva/ajustada ou revalidar a espessura e a definição de camada antes de derivar massa. |
| Média | `e = sqrt(h₂/h₁)` na validação | A relação presume voo balístico sem arrasto entre o ponto de soltura, o impacto e o ápice do quique. Bolas leves, especialmente pingue-pongue, violam essa hipótese de modo relevante. | Marcar a fórmula F81 como “sem arrasto” e não usá-la para validar COR de medições com grande efeito aerodinâmico. Preferir velocidades de impacto medidas ou a correção de arrasto F82. |
| Média | Basquete com `p=55 kPa` como pressão padrão | A FIBA define o resultado do ensaio de quique e exige que o fabricante marque a pressão recomendada; não fixa uma pressão universal para a bola. Logo, 55 kPa é um ponto de calibração/uma convenção do catálogo, não um requisito FIBA geral. | Manter a pressão como padrão escolhido pelo projeto ou associá-la a uma bola/modelo e fonte próprios; não etiquetar como valor oficial universal. |

## O que fica pendente antes de fechar a tabela

1. Conferir diretamente os limites de homologação do FIFA Football Testing Manual 2026; não confundir homologação FIFA com requisitos de jogo IFAB.
2. Rastrear cada parâmetro de bola até a fonte original. Há células na síntese que vêm de resumos de pesquisa ou compilações, e não de artigo/regulamento aberto.
3. Revisar `μ`, `e_x`, `μ_r`, `C_d`, `C_L`, `τ_spin`, módulos e espessuras por condição experimental. Não tratar faixas genéricas como propriedades fixas da bola.
4. Conferir as fórmulas de amortecimento do contato (Hunt–Crossley, Lankarani–Nikravesh e Flores), além dos limites de validade e da conversão entre `e` e o coeficiente de amortecimento. As fórmulas da síntese não devem ser chamadas de “exatas” sem reproduzir a derivação ou a calibração publicada.
5. Para as medições de quique, registrar se a altura é da base ou do topo, a superfície e a velocidade de impacto. O mesmo `e` não deve misturar aço, concreto, madeira, velocidades ou pressões diferentes.

## Referências primárias consultadas nesta rodada

- FIBA, *Official Basketball Rules 2024 — Basketball Equipment*, §2.4 e Tabela 1, pp. 12–13. Especificação e método de quique do basquete.
- FIBA, *Official Basketball Rules 2026 — Basketball Equipment*, publicação listada como vigente desde 1º de outubro de 2026; comparação numérica ainda pendente.
- ITF, *Rules of Tennis 2026*, Appendix I, p. 19. Massa, dimensões, rebote e deformação regulamentares.
- ITF, *2026 Technical Booklet*, método TB 03/01. Procedimento de deformação para a frente e de retorno.
- FIFA, página oficial do programa de bolas, que lista o *FIFA Quality Programme for Football — Testing Manual 2026*; comparação numérica ainda pendente: [Footballs — FIFA Quality Programme](https://grassroots.fifa.com/innovation/standards/footballs).

## Atualização após a pesquisa 2

- A pasta de referência foi renomeada para `docs/base-de-dados-pesquisados/`; suas tabelas e fórmulas incorporam as respostas utilizáveis da pesquisa 2. O registro completo, com comparação P01–P65, está em [05-registro-dados-respostas.md](../../segunda-pesquisa-bolas/processso-pesquisa/05-registro-dados-respostas.md).
- P30 e P32 foram incorporadas como modelos teóricos de indentação quase-estática localizada. Suas equações não foram transformadas em lei genérica de impacto ou compressão total da bola: [P30](../../segunda-pesquisa-bolas/temas-pesquisa/P30.md), [P32](../../segunda-pesquisa-bolas/temas-pesquisa/P32.md).
- P43 corrigiu o status de Magnus: Robinson & Robinson Eq. (10) é um ajuste empírico de `ω`; a fórmula racional `1/(2+1/S)` não foi localizada nos trabalhos investigados e foi removida como padrão: [P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md).
- P52 substituiu a antiga atribuição genérica a Kajiyama pelas equações publicadas sob `e=1`; a generalização para `e≠1` permanece derivação separada: [P52](../../segunda-pesquisa-bolas/temas-pesquisa/P52.md).
- Para restituição, atrito, rolamento e propriedades de materiais, as tabelas agora mantêm condições e amostras separadas. Onde a pesquisa não sustenta um número transferível, a célula foi marcada como sem dado confirmado em vez de manter estimativa como padrão.
