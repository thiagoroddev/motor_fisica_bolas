# Base de dados pesquisados — consulta rápida

Esta pasta contém os dados pesquisados, organizados para consulta rápida e uso como referência do projeto. A síntese da pesquisa 1 foi atualizada com os resultados aproveitáveis da pesquisa 2. As fontes completas e respostas brutas permanecem em `docs/segunda-pesquisa-bolas/`; use os links nas tabelas quando precisar do contexto.

**Não trate toda célula preenchida como propriedade universal da modalidade.** Limites regulamentares, medições de amostras, valores derivados e parâmetros ajustados são tipos diferentes de dado. A tabela por bola registra essa distinção e aponta quando falta base para escolher um padrão.

**Para consulta rápida de uma bola:** comece por [03_tabela_bolas.md](03_tabela_bolas.md). Para uma equação, consulte [02_formulas.md](02_formulas.md). Abra os capítulos longos de `01_fisica/` ou as respostas brutas da pesquisa 2 somente quando precisar do método, das hipóteses ou da fonte original. `plano_notebooklm_revisado.md` é roteiro histórico de pesquisa, não fonte de parâmetros.

| Arquivo | Conteúdo | Vira no código |
|---|---|---|
| [01_constantes.md](01_constantes.md) | Valores fixos da física e do projeto (gravidade, ar, sala…) | `const` em `constantes.rs` |
| [02_formulas.md](02_formulas.md) | Lista numerada de fórmulas: **usar**, **opcional**, **só para teste**, **não usar** | funções nos módulos `voo`, `contato`, `atrito`… |
| [03_tabela_bolas.md](03_tabela_bolas.md) | Limites normativos, dados medidos por amostra/condição e lacunas por bola | base para preencher `.ron` sem generalizar amostras |
| [04_bibliotecas.md](04_bibliotecas.md) | O que já existe pronto (Rust e C/C++) e o que vale escrever | `Cargo.toml` |

## Legenda (a mesma em todos os arquivos)
| Marca | Significado | Como tratar no código |
|---|---|---|
| ✔ | confirmado para a norma, definição ou cálculo indicado | usar dentro do escopo; limite normativo não é valor nominal |
| ◐ | resultado publicado citado/extraído, ligado à amostra e condição | referência condicionada; não transferir para outra bola sem justificativa |
| ⚙ | estimativa ou parâmetro de modelo sem confirmação direta | manter como hipótese configurável; não chamar de dado medido |
| ⚠ | conflito ou suporte insuficiente | não escolher valor padrão; manter alternativas e condição explícitas |

## Regra de ouro
Toda grandeza do código tem **unidade SI**, tipo de dado e referência. Não derive um valor medido para outra bola ou condição sem justificativa. Qualquer ajuste deve usar somente resultados externos publicados e registrar o conjunto de dados e as condições usados; não pressupor ensaio do usuário.
