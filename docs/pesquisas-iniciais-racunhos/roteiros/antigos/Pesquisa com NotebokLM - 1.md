Plano revisado para o novo NotebookLM

## O que estava se repetindo

- As mesmas regras metodológicas eram copiadas nos seis prompts. Deixe um protocolo comum e use em cada etapa só as instruções específicas daquele tema.
- As normas de quique apareciam tanto na etapa de regulamentos quanto na etapa de restituição. Separe **o limite do ensaio oficial** da **medição experimental de COR**.
- Tempo de contato, força–deformação, módulo elástico e teoria de cascas estavam misturados. São evidências diferentes: resposta medida da bola, propriedades do material e modelo teórico.
- Restituição normal e impacto oblíquo/grip-slip se sobrepunham. Reserve a etapa de impacto normal para `e_n`; atrito, spin e rolamento ficam em outra etapa.
- A etapa bibliográfica repetia referências já pedidas nas etapas anteriores. Bibliografia deve ser um registro transversal final, sem uma nova pesquisa paralela.
- A etapa de lançamento incluía chute, atletas, raquetes e tacos. Isso traz biomecânica e implementos para o notebook que você quer manter focado na física das bolas.
- A geometria das costuras e covinhas é um tema visual. Deixe-a em outro notebook, se ainda for necessária.

## Escopo do novo caderno

**Nome sugerido:** Calibração Física — Bolas, Contato e Voo

**Incluir:** dimensões e propriedades regulamentares, materiais e cascas, impacto bola–superfície, aerodinâmica, atrito, spin, rolamento e colisão bola–bola.

**Deixar fora:** biomecânica humana, chute/arremesso por atletas, velocidade de segmentos corporais, propriedades de taco/raquete/pé e geometria visual de costuras/covinhas. Esses tópicos podem ter cadernos próprios. Se uma fonte misturar temas, extraia apenas os resultados da bola e do contato físico que estejam dentro do escopo.

## Protocolo comum de pesquisa

Use este bloco uma vez como orientação do caderno. Se cada consulta começar sem esse contexto, cole o bloco antes do prompt da etapa.

```text
Projeto: simulação física de bolas esportivas em uma sala de 3 m. Pesquise apenas propriedades da bola e sua interação física com o ar, superfícies e outras bolas. Não pesquise biomecânica humana ou desempenho de atletas.

REGRAS DE EVIDÊNCIA
1. Priorize a fonte primária: regulamento, norma, manual de ensaio, artigo original, tese ou relatório do laboratório que fez a medição. Use fonte secundária apenas para localizar a fonte original ou quando a original não estiver disponível; identifique-a como secundária.
2. Para cada número ou equação, informe o ID da fonte, título, autores/instituição, ano e página/seção/tabela/figura. Inclua DOI ou link estável quando houver. Para normas sem DOI, informe edição, data e seção.
3. Registre as condições relevantes: bola/modelo, superfície ou objeto de impacto, velocidade ou altura, pressão, temperatura, umidade e método de medição. Diga se a altura foi medida até a base ou o topo.
4. Classifique cada dado como: requisito regulamentar, medição experimental, valor derivado por conta, ou parâmetro de modelo/calibração. Não misture essas classes.
5. Preserve valores conflitantes como registros separados, com fonte e condições. Não tire média nem escolha um valor sem critério documentado.
6. Não preencha lacunas. Escreva “não encontrado na fonte consultada” e identifique o que faltou.
7. Ao refazer uma conta, mostre fórmula, valores de entrada, unidades e hipótese. Não apresente o resultado calculado como medição publicada.
8. Não trate respostas geradas por IA, resumos ou outras sínteses como evidência primária. Não repita dados já registrados: cite o ClaimID ou SourceID anterior e apresente somente informação nova ou correção.
9. Responda apenas ao escopo da etapa solicitada. Não reabra tópicos de etapas anteriores, exceto para apontar uma contradição específica.
```

## Etapa 1 — Regulamentos e ensaios oficiais das bolas

**Objetivo:** registrar limites de tamanho, massa, pressão indicada e procedimentos oficiais de ensaio. Esta etapa não determina propriedades físicas universais nem converte automaticamente um teste em COR.

```text
ETAPA 1 — NORMAS E REGULAMENTOS

Pesquise as edições oficiais vigentes e, quando houver alteração relevante, compare com a edição anterior.

Inclua as bolas presentes no projeto: futebol e futsal (FIFA/IFAB), basquete tamanhos 7/6/5 (FIBA), tênis (ITF), tênis de mesa (ITTF), vôlei de quadra e de praia (FIVB), golfe (USGA/R&A), beisebol (MLB/ASTM) e softball (WBSC/ASTM), conforme a documentação disponível.

Para cada bola, informe somente o que a fonte normativa especifica: circunferência/diâmetro, massa, pressão ou método de ajuste, altura e faixa de rebote, deformação e aparelho/superfície de referência. Registre a edição, vigência, unidades originais e pontos de medição. Se uma entidade não definir uma dessas propriedades, escreva “não especificado”.

Não derive COR como se fosse dado oficial; se uma conversão de altura for útil, deixe-a para a etapa de síntese e marque-a como estimativa derivada.
```

**Saída:** tabela de requisitos, uma linha por edição/norma e classe de bola; lista de ensaios e condições. Não repetir medições de artigos.

## Etapa 2 — Impacto normal e restituição

**Objetivo:** reunir medições da resposta normal da bola contra superfícies de referência: tempo de contato, força/deformação e `e_n`.

```text
ETAPA 2 — IMPACTO NORMAL

Busque estudos experimentais primários de impacto normal para futebol, futsal, basquete, vôlei, tênis, tênis de mesa, golfe, beisebol, softball e superball maciça, conforme existirem.

Registre separadamente:
a) tempo de contato e sua dependência da velocidade, pressão e temperatura;
b) curvas medidas de força–tempo ou força–deformação;
c) coeficiente de restituição normal em função da velocidade, pressão ou temperatura.

Para cada medição, identifique o modelo da bola, a superfície e sua rigidez, velocidade imediatamente antes do impacto, instrumentação, pressão, temperatura e método usado para calcular a restituição. Diga se o valor veio de velocidades medidas, alturas de quique ou intervalo acústico. Não use limites regulamentares da Etapa 1 como se fossem dados experimentais independentes.

Não infira módulo de Young, espessura ou parâmetros de casca a partir de uma curva nesta etapa. Não substitua velocidades pré/pós-impacto por alturas sem declarar e avaliar a hipótese de arrasto do ar.
```

**Saída:** tabelas de medições por condição experimental; curvas só se a fonte publicar pontos suficientes; lacunas explícitas. Não sintetizar uma única curva com fontes incompatíveis.

## Etapa 3 — Materiais, construção e teoria de cascas

**Objetivo:** registrar propriedades medidas de materiais e modelos estruturais, sem repetir os resultados de quique da Etapa 2.

```text
ETAPA 3 — MATERIAIS E CASCAS

Pesquise propriedades de construção e materiais de bolas ocas e maciças: composição e espessura das camadas; densidade; módulo de Young ou cisalhamento; coeficiente de Poisson; dureza; e perdas viscoelásticas, quando medidos. Inclua pingue-pongue (celuloide e plásticos atuais), núcleo/feltro de tênis, futebol/basquete/vôlei, golfe, beisebol e superball comercial pequena.

Separe medições diretas de valores inferidos a partir de massa, geometria, dureza ou tempo de contato. Para cada camada, diga se a fonte mediu a bola inteira, retirou/cortou uma amostra ou apenas modelou a construção.

Para Vella et al., Pogorelov, Reissner, Sun & Paulose e cascas entre placas: transcreva a equação publicada, defina variáveis/unidades e identifique a geometria e as condições de carga (indentador pontual, plano ou placas paralelas). Não reconstrua equações ilegíveis por suposição. Não use esses modelos para declarar um COR ou tempo de contato experimental.
```

**Saída:** tabela por material/camada com método e incerteza; quadro separado para equações e hipóteses dos modelos.

## Etapa 4 — Aerodinâmica e rotação em voo

**Objetivo:** caracterizar forças no ar; não repetir propriedades de contato.

```text
ETAPA 4 — AERODINÂMICA

Reúna resultados de túnel de vento, balística ou trajetórias validadas para coeficiente de arrasto Cd(Re), crise do arrasto, coeficiente de sustentação CL(S), Magnus reverso e decaimento do spin em futebol, basquete, vôlei, tênis, tênis de mesa, golfe e beisebol.

Para cada conjunto, informe bola/modelo, diâmetro, velocidade, Reynolds, parâmetro de spin, configuração/orientação da bola, condições do ar e método. Preserve curvas de bolas diferentes separadamente. Indique o intervalo efetivamente medido; marque qualquer extrapolação.

Para leis de spin, diferencie medição direta de ajuste exponencial ou modelo de torque. Não use “constante de tempo” como propriedade universal da modalidade sem dados de velocidade e bola.
```

**Saída:** tabela de dados aerodinâmicos por modelo e intervalo; equações acompanhadas de domínio de validade.

## Etapa 5 — Atrito, impacto tangencial e superfícies

**Objetivo:** organizar a interação tangencial e a dissipação do piso; o COR normal permanece na Etapa 2.

```text
ETAPA 5 — ATRITO E CONTATO TANGENCIAL

Pesquise medições bola–superfície de atrito estático/dinâmico, restituição tangencial ou grip-slip, transferência de spin, resistência ao rolamento e efeito da complacência do piso. Considere concreto, madeira de quadra, vidro e aço somente quando houver ensaio publicado. Inclua bola-pula maciça separadamente das bolas pressurizadas.

Para cada coeficiente, registre material/superfície, rugosidade, limpeza/umidade, carga ou velocidade normal e tangencial, temperatura e método. Não produza uma matriz preenchida por “valores típicos”: célula sem fonte primária = “não encontrado”. Distinga coeficiente de atrito de uma razão de forças medida durante o regime grip-slip.

Inclua EN 14904 apenas para o comportamento do piso esportivo e sua referência de ensaio; não repita certificação da bola. Para colisões bola–bola, procure as equações e medições relativas; use os dados de restituição normal da Etapa 2 por referência, sem redigitá-los.

Exclua chute, arremesso humano, biomecânica, taco, raquete e máquinas lançadoras. Esses temas pertencem a outro caderno.
```

**Saída:** registros experimentais por par bola–superfície e um quadro de modelos tangenciais, com parâmetros e limites de validade.

## Etapa 6 — Reconciliação e validação cruzada

Esta etapa **não abre uma nova busca temática**. Ela revisa os registros das etapas 1–5 e consulta as fontes primárias já anexadas apenas para resolver dúvidas pontuais.

```text
ETAPA 6 — RECONCILIAÇÃO

Use os ClaimIDs e SourceIDs das etapas 1–5. Não repita tabelas completas e não adicione resumos de IA como fontes.

1. Identifique duplicatas, contradições e valores cuja condição de ensaio foi omitida.
2. Para cada conflito, mostre os registros lado a lado com edição, fonte, método e condições. Não escolha ou faça média sem critério físico/documental.
3. Refazer apenas conversões e verificações dimensionais necessárias, mostrando entradas e hipótese; se faltar entrada, declare a conta inconclusiva.
4. Consolidar uma bibliografia única, conferindo título, autores, periódico, ano, volume, páginas e DOI. Marcar “não encontrado” quando não confirmar.
5. Entregar a lista de pendências ordenada por impacto na simulação: requisito oficial, medição direta, parâmetro modelado, estimativa, não encontrado.
```

## Estrutura dos registros

Use um identificador por afirmação para as etapas não duplicarem conteúdo:

`ClaimID | bola/modelo | grandeza | valor | unidade | classe (norma/medição/derivado/modelo) | método | superfície | velocidade/altura | pressão | temperatura/UR | incerteza/N | SourceID + página | status | observações`

Mantenha um inventário separado de fontes:

`SourceID | título original | autores/instituição | ano/edição | tipo de fonte | DOI/link | arquivo anexado | páginas relevantes | primária/secundária | tópicos cobertos`

## Fluxo de montagem do caderno

1. Crie o notebook com o escopo acima e não importe o acervo misturado anterior.
2. Adicione os documentos originais: regulamentos, manuais, artigos e relatórios experimentais. Use nomes claros e registre SourceIDs.
3. Não adicione respostas geradas por LLM como fontes do caderno. Salve as respostas como notas de trabalho fora do conjunto de evidências; se precisar anexá-las, rotule-as explicitamente como “síntese de IA — não é fonte primária” e exclua-as das consultas de evidência.
4. Rode uma etapa por vez. Ao final, confira se cada número tem uma fonte original ou está marcado como derivado, estimado, calibrado ou não encontrado.
5. Faça a Etapa 6 depois de fechar as buscas temáticas. Geometria visual e biomecânica ficam em notebooks separados.