# Segunda pesquisa de bolas: critérios de síntese

Esta pasta guarda a síntese verificável da segunda pesquisa. Os seis relatórios originais ficam em [`relatorios/`](relatorios/) como registro bruto; os documentos da primeira pesquisa não foram alterados e continuam servindo de referência histórica.

## Como ler os registros

- **Confirmado — regulamento:** requisito publicado por federação ou entidade normativa. É um limite de conformidade, não necessariamente a medida de uma bola comercial específica.
- **Confirmado — estudo identificado:** resultado experimental vinculado ao artigo, à amostra e às condições daquele ensaio. Não deve ser generalizado para toda bola da modalidade.
- **Pista:** conceito ou método útil para orientar a próxima busca, ainda sem parâmetro primário suficientemente rastreável.
- **Pendente:** dado que não deve entrar no modelo como valor validado.

Cada número precisa manter unidade, modalidade/variante, versão da regra ou condição experimental e fonte direta. Se duas fontes divergem, registrar qual edição, categoria ou método produziu cada valor; não calcular uma média entre elas.

## Documentos desta pasta

- [`01-avaliacao-dos-relatorios.md`](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/01-avaliacao-dos-relatorios.md): utilidade, limitações e redundâncias dos seis relatórios.
- [`02-dados-normativos-confirmados.md`](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/02-dados-normativos-confirmados.md): requisitos de bolas confirmados em regras atuais consultadas.
- [`03-fisica-confirmada-e-limites.md`](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/03-fisica-confirmada-e-limites.md): equações úteis, hipóteses e resultados aerodinâmicos que só valem para estudos específicos.
- [`04-pendencias-de-validacao.md`](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/04-pendencias-de-validacao.md): dados necessários ainda sem confirmação adequada.
- [`07-consulta-rapida.md`](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/07-consulta-rapida.md): tabelas de consulta rápida para especificações das bolas, resultados experimentais específicos e fórmulas confirmadas.

## Regra de uso e documentos novos

- [05-registro-dados-respostas.md](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/05-registro-dados-respostas.md): índice com um registro para cada pergunta P01–P65 e o suplemento P18b, incluindo dados extraídos, comparação inicial e link à resposta integral.
- [06-comparacao-pesquisa1.md](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/06-comparacao-pesquisa1.md): divergências com a primeira pesquisa, valores que podem seguir para a base de referência e fórmulas que continuam pendentes.
- [08-fontes-para-perguntas-pendentes.md](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/08-fontes-para-perguntas-pendentes.md): fontes oficiais e estudos primários encontrados para responder lacunas ou corrigir atribuições da segunda pesquisa.
- [10-pesquisas-de-fontes-notebooklm.md](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/10-pesquisas-de-fontes-notebooklm.md): consultas da **etapa 1**, para pedir ao NotebookLM novas fontes para cada lacuna.
- [11-matriz-e-perguntas-parametros-bolas.md](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/11-matriz-e-perguntas-parametros-bolas.md): inventário da cobertura atual e perguntas de busca/extração por bola para completar parâmetros publicados.
- [13-auditoria-pendencias-P01-P65.md](13-auditoria-pendencias-P01-P65.md): auditoria das perguntas P01–P65 que permanecem abertas fora da fila específica de parâmetros por bola.
- [09-perguntas-refeitas-com-fontes.md](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/09-perguntas-refeitas-com-fontes.md): perguntas da **etapa 2**, para extrair dados depois de importar as fontes e selecionar somente as recém-adicionadas.
- [respostas/00-indice-perguntas.md](respostas/00-indice-perguntas.md): índice P01–P65 pelos títulos originais do roteiro, com links para cada resposta integral.

Não copiar automaticamente tabelas numéricas dos relatórios para o simulador. Um relatório de busca é um mapa de referências: o dado só passa a confirmado depois de conferir a fonte primária, a edição vigente e o método de medição. Os marcadores internos do NotebookLM, como `[cite: 12]`, não substituem uma referência bibliográfica identificável.

## Ordem da próxima pesquisa

1. Use uma consulta por vez do arquivo 10 em “Pesquise novas fontes na web” para obter sugestões de documentos.
2. Revise e importe as fontes novas pertinentes. O mapa 08 contém referências candidatas e seus limites para ajudar a reconhecer fontes úteis; não é a primeira etapa de pesquisa.
3. Para cada resposta, desmarque as fontes antigas do notebook e selecione somente as fontes recém-importadas relevantes àquele P-ID. Então use a pergunta correspondente no arquivo 09.

As perguntas do arquivo 09 pedem localização exata e classificação do dado. Assim, cada resposta fica restrita às fontes novas daquela busca e não mistura dados antigos ou de outros modelos.
