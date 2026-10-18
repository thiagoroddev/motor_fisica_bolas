# Auditoria das pendências das perguntas P01–P65 fora da matriz por bola

Este documento complementa a [matriz de parâmetros por bola (arquivo 11)](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/11-matriz-e-perguntas-parametros-bolas.md) e a [fila de pesquisa por bola (arquivo 12)](12-fila-executavel-pendencias.md). O arquivo 11 organiza propriedades que faltam nas fichas das bolas; esta auditoria verifica as perguntas originais P01–P65 como um todo, incluindo normas de piso, leis físicas, superfícies, colisões e referências.

“Respondida” aqui significa que o pedido específico tem resultado rastreável e sem conflito material pendente. Uma resposta extensa ou uma fórmula transcrita não basta quando falta a publicação primária, a edição correta ou uma derivação coerente.

## Pendências adicionais ainda abertas

| P-ID | Estado atual | O que falta para considerar sanada |
|---|---|---|
| **P08** | Parcial | A resposta compara MLB com ASTM F1887/F1888, mas usa edições antigas e não estabelece qual edição dos métodos está vigente/aplicável. Conferir a edição exigida e manter COR dinâmico e compressão estática separados. |
| **P10** | Parcial | Foram identificados EN 14904 e EN 12235, mas os registros disponíveis não confirmam, com os textos integrais, a edição vigente, o critério exato, a equação, a bola/pressão e o procedimento. Não fixar esses detalhes com base apenas em prévia ou resumo. |
| **P18** | Parcial | A resposta traz Hertz, Hunt–Crossley e leis de histerese de Nathan/Cross, mas não reproduz de modo verificável as formulações originais de Lankarani–Nikravesh, Flores e Kuwabara–Kono, com equações, símbolos, unidades, hipóteses e páginas. Conferir cada artigo primário; se o texto não estiver acessível, registrar a lacuna. |
| **P27 e P33** | Conflito ainda sem decisão | As respostas transcrevem a equação de Georgallas–Landry, mas a própria derivação dá um fator diferente no termo de pressão. Conferir a versão final corrigida, registrar exatamente o que está impresso e mostrar a álgebra em separado. Até resolver se a divergência é da publicação ou da transcrição, a fórmula e os parâmetros derivados não estão validados para uso. Os dois P-ID pertencem ao mesmo problema de fonte. |
| **P31** | Parcial | A expressão de Reissner está resumida; a equação original atribuída a Pogorelov, suas hipóteses e seu domínio não foram localizados/transcritos. Manter a atribuição a Pogorelov em aberto e não usar a fórmula antiga como validada. |
| **P50** | Parcial | A resposta diferencia material base de pavimento instalado e traz algumas propriedades gerais. Ainda faltam dados rastreáveis de rugosidade `Ra` para concreto, madeira suspensa, vidro e aço; também não há resposta mecânica de um conjunto instalado de vidro. Registrar ausência por superfície, sem completar por analogia. |
| **P51** | Parcial | Há cálculo ideal para bolas empilhadas e dados de outras colisões entre esferas, mas a síntese depende de fonte secundária para o exemplo basquete–tênis e não documenta um ensaio primário desse par com massas, velocidades antes/depois e alturas medidos. Confirmar no artigo de Cross o que foi realmente ensaiado e separar observação de previsão ideal. |
| **P64** | Parcial | A síntese traz uma fórmula de densidade baseada em Bahill/Buck e valores convencionais, mas a pergunta pede a formulação CIPM-2007 do ar úmido, seu domínio, e comparação reproduzível entre ar seco/úmido a 20 °C e 1 atm, além de densidade e viscosidades com condições explícitas. Extrair da fonte NIST/CIPM e reconciliar as convenções antes de escolher valores de referência. Não é necessário medir o ar local. |
| **P65** | Incompleta | A tabela cobre uma seleção de referências, não comprova a auditoria de todas as referências do projeto e dos relatórios. O DOI de “Grip-slip behavior of a bouncing ball” foi corrigido na síntese P65 para `10.1119/1.1507792`; ainda falta continuar a conferência por lotes, validando o conteúdo de cada fonte além dos metadados. |

São **10 P-ID pendentes**, agrupados em **9 tópicos** porque P27 e P33 tratam da mesma divergência. Isso não significa que todos exijam uma nova busca ampla: P08/P10/P18/P31/P27/P33/P64/P65 têm fontes candidatas já identificadas em partes do mapa 08; falta conferir a fonte adequada ou deixar explícito que o dado não foi encontrado.

## Itens que já estão na fila do arquivo 12

P39 e P42 continuam sem fechamento integral, mas já estão cobertos pela fila de aerodinâmica do arquivo 12; por isso não são contados como pendências adicionais aqui. Em P42, estudos de vôlei foram localizados depois da resposta original, mas a extração por modelo ainda precisa ser feita. As lacunas de parâmetros por modelo — construção, contato, COR, atrito, aerodinâmica e geometria — permanecem na fila por bola do arquivo 12.

## Perguntas cujo estado foi fechado na síntese atual

- **P30:** Vella et al. sintetizado com variáveis, regimes e limites da indentação pontual.
- **P32:** Couturier et al. e Sun–Paulose sintetizados, com geometrias de contato separadas.
- **P43:** lei de Robinson separada das curvas Watts–Ferrer/Sawicki; a fórmula racional não foi atribuída a esses autores.
- **P52:** artigo de Kajiyama e equações publicadas sintetizados; a extensão para restituição não unitária permanece identificada como derivação, não como resultado do artigo.

Consulte o [registro P01–P65](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/05-registro-dados-respostas.md) para o resumo por pergunta e a [comparação com a pesquisa 1](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/06-comparacao-pesquisa1.md) para conflitos e decisões de uso. As perguntas de extração reutilizáveis estão no [arquivo 09](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/09-perguntas-refeitas-com-fontes.md); execute somente as perguntas dos P-ID que ainda estiverem abertos.
