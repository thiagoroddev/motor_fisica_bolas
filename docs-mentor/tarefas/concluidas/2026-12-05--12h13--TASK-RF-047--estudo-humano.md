# TASK-RF-047 · Catálogo único de atalhos [K] no sorteio e barra superior com botões que mostram a própria tecla

## Pedido

> "reveja as outras UIs, tem coisa repetida (mostra atalhos em dois lugares, melhor ter uma UI só dos atalhos por categoria)"
>
> "todo comando deve mostrar o atalho, mas catálogo de atalho deixe em um só lugar"

## O que existia

- A barra superior listava os atalhos em texto.
- O cartão `[I]` repetia a lista no bloco "ATALHOS RÁPIDOS" e misturava dicas de tecla na informação técnica (rotores, volume, câmeras).
- O painel de globos repetia "[1..n] individual · [ESPAÇO] todos", embora os botões já dissessem `G1 [1]`…
- O cabeçalho de `src/sorteio/mod.rs` era um terceiro catálogo, em comentário.
- Já seguiam a regra: `Música [M]`, `Aumentar [Q]` / `Diminuir [E]`, `[G]` do painel de gráficos e "Pressione ESPAÇO" do placar.

## Plano aprovado (Portão 1)

- **Tecla nova `[K]`:** abre o painel **"Atalhos"**, por categoria: Sorteio, Globos e rotores, Câmera, Painéis, Local, Áudio, Depuração.
- **Uma tabela só** (`src/sorteio/atalhos.rs`) gera o painel; um teste garante que nenhuma tecla se repete.
- **Barra superior:** sai a lista, entram botões clicáveis com a tecla: `Atalhos [K]` · `Gráficos [G]` · `Info [I]` · `Música [M]` · `Local [L]: …`.
- **Cartão `[I]`:** só informação técnica, renomeado "Info técnica [I]".
- **Painel de globos:** sai a linha de dicas.

### Arquivos

- `src/sorteio/atalhos.rs` (novo): tabela e painel.
- `src/sorteio/mod.rs`: barra superior, cartão `[I]`, tecla `K`, painéis exclusivos, cabeçalho do módulo.
- `src/sorteio/multi_globo.rs`: linha de dicas.

### Alternativas

- **Tabela única + painel gerado dela (escolhida).**
- **Mapa de ações dirigido por dados (`leafwing-input-manager`):** permitiria remapear teclas, mas é dependência nova e reescrita de todo o tratamento de teclas.
- **Só apagar a lista da barra:** tira a duplicação, mas mantém atalhos misturados no cartão técnico e sem categorias.

**Proporcionalidade:** 1 arquivo novo e remoção das listas repetidas; nenhuma tecla muda de função.

## Desfecho e Validação Real

### O que foi feito

- `CATALOGO_ATALHOS`: 7 categorias; cada atalho guarda o texto que o usuário lê, a ação, os `KeyCode` físicos e se exige Shift (`L` e `Shift+L` convivem).
- Painel `[K]` em três colunas de cartões, com `Fechar [Esc]`.
- Barra superior: `SORTEIO · STRESA` e os botões `Atalhos [K]`, `Gráficos [G]`, `Info [I]`, que ficam acesos em laranja enquanto o painel está aberto (mesma linguagem do botão de música).
- Os painéis de atalhos e de local nunca abrem juntos: tecla, botão e pílula fecham o outro.
- Cartão `[I]` sem nenhuma dica de tecla além do próprio `[I]`.
- Opção de desenvolvimento `--atalhos` abre o painel na partida; usada nas capturas que conferiram o visual.
- Desvio do plano: `painel_local.rs` não precisou mudar; a exclusividade ficou em `mod.rs`, onde já ficam a tecla e a pílula.

### Teste que mantém o catálogo honesto

`catalogo_cobre_todas_as_teclas_tratadas` lê o texto de `mod.rs` e `painel_local.rs`, extrai cada `KeyCode::…` e exige que esteja no catálogo (Shift é modificador e fica de fora). Uma tecla nova tratada sem entrar no catálogo quebra o teste. Limite: tecla tratada em outro arquivo só é vigiada se o arquivo entrar na lista `FONTES_COM_TECLAS`.

### Evidência TDD

- Vermelho registrado com `--esperando-vermelho` (lição da TASK-RF-046): com a tabela vazia, "a tecla Space é tratada no código mas falta no catálogo" e "o próprio catálogo precisa estar no catálogo".
- Verde: 229 passaram, 7 ignorados.

### Armadilhas

- Campos só lidos em teste (`codigos`, `com_shift`) disparam `dead_code` no lint de produção; marcados com `cfg_attr(not(test), allow(dead_code))` e comentário.
- "Escolher o local do estúdio" quebrava em duas linhas no cartão de 192 px; encurtado para "Escolher o local".

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-RF-047-tipos-1796482825349.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-RF-047-lint-1796482829582.log` |
| testes | APROVADO (vermelho registrado antes) | `cargo test`, `docs-mentor/.evidencias/logs/TASK-RF-047-testes-1796482875709.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-RF-047-build-1796482912906.log` |
| validação manual | APROVADO | mantenedor em 05/12/2026 seguiu o roteiro abaixo e confirmou o funcionamento |

### Roteiro de validação manual

1. `cargo run --release -- --sorteio`.
2. Barra superior: só título e botões com tecla. Clique em `Atalhos [K]`, `Gráficos [G]` e `Info [I]`: cada um abre e fecha o seu painel e fica aceso enquanto aberto.
3. `K` abre o catálogo por categoria; `Esc` ou `Fechar` fecha; com o catálogo aberto, `L` troca para o painel de local.
4. `I`: o cartão mostra só informação técnica.
5. Com 1 globo, o painel de globos não mostra mais "[1..6] individual · [ESPAÇO] todos".

### Varredura §6

Nada encontrado nas cinco classes.
