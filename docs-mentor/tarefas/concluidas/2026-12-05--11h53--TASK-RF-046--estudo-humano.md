# TASK-RF-046 · Seletor de local do estúdio no sorteio: busca por nome (Open-Meteo), lista offline País → Estado → Cidade e cidade brasileira aleatória

## Pedido

> "por enquanto faça apenas poder escolher o local, com uma UI/UX amigável prática (...) pode usar interface nativa do bevy; só pode ter cidades que a API que gera os dados cobre"

Até aqui, `[L]` e a pílula `Local` só sorteavam outra cidade brasileira do catálogo embutido (~52 brasileiras e 18 estrangeiras). Não dava para escolher.

**Esclarecimento registrado:** o Open-Meteo calcula clima para qualquer coordenada do planeta; o que limita é transformar nome em coordenada. A geocodificação do próprio Open-Meteo resolve isso, então toda cidade da busca tem clima. O catálogo embutido fica como reserva offline.

## Plano aprovado (Portão 1)

### Como fica para o usuário

- `L` ou clique na pílula `Local` abrem o painel **"Local do estúdio"**; `Esc` fecha.
- **Buscar cidade:** digita-se o nome e aparecem até 8 resultados, como "Monte Verde · Camanducaia · MG, Brasil · 1551 m". Escolha **Brasil** (padrão) ou **Mundo**. Precisa de internet.
- **Lista offline:** País → Estado → Cidade com o catálogo embutido.
- **Sortear cidade brasileira:** botão no painel e atalho `Shift+L` (o que `L` fazia antes).
- **Local atual** no rodapé do painel, com temperatura e origem dos dados.
- **Quatro estados da busca:** vazia ("digite ao menos 2 letras"), carregando ("buscando..."), erro ("sem resposta da busca (internet?), use a lista abaixo"), resultados ou "nenhuma cidade encontrada".
- **Enquanto se digita, os atalhos ficam desligados** (sem isso, "Porto" pausaria com `P` e reiniciaria com `R`).

### Por dentro

- Campo de texto: `TextInput` do Bevy 0.20 (`bevy_ui_widgets`, já em `DefaultPlugins`), sem dependência nova.
- Busca em `https://geocoding-api.open-meteo.com/v1/search`, no mesmo padrão da consulta de clima: thread separada, timeout de 3 s, disparo depois de 0,4 s sem digitar.
- Escolhida a cidade, ela segue pelo `definir_localidade` existente (clima real, semente nova, física).

### Arquivos

- `src/sorteio/localidade.rs`: busca, leitura pura da resposta, UF derivada do catálogo, estados da busca com descarte de respostas velhas, consultas do catálogo por país, estado e cidade, campo `municipio`.
- `src/sorteio/painel_local.rs` (novo): o painel.
- `src/sorteio/mod.rs`: registro, teclas `L` / `Shift+L`, clique na pílula, trava de atalhos com campo em foco, zoom da câmera bloqueado sobre o painel.
- `src/sorteio/graficos_ui.rs`: paleta passa a `pub(super)` para o painel reutilizar.
- `docs-mentor/contexto.json`: perfil de segurança registra o host de geocodificação.
- `Como funciona o sorteio e a aleatoriedade.md`: seção de abertura e troca de cidade.

### Alternativas

- **UI nativa do Bevy com `TextInput` (escolhida pelo mantenedor):** mesmo visual dos painéis atuais.
- **`bevy_egui`:** componentes prontos, mas visual diferente e dependência nova.
- **5.570 municípios do IBGE embutidos:** só o Brasil, base grande para manter; a busca já cobre tudo com clima garantido.

**Proporcionalidade:** 1 arquivo novo de painel e extensões em `localidade.rs` e `mod.rs`, sem dependência nova.

**Fora do escopo (pedido do mantenedor):** escolher o modo da física, liga/desliga de dados reais, base IBGE embutida.

## Desfecho e Validação Real

### O que foi feito

- Painel com campo de busca focado ao abrir, chips Brasil/Mundo, até 8 resultados, chips de países, UFs (ordenadas pela sigla no Brasil) e cidades do catálogo, botão "Sortear cidade brasileira [Shift+L]" e linha "Atual".
- `localidades_da_busca` filtra lugares habitados, ordena por população e corta em 8; UF brasileira vem do próprio catálogo (`ufs_brasileiras_por_nome`), sem tabela digitada à mão.
- `EstadoBusca` com número de geração: resposta que chega depois de uma busca mais nova é descartada; limpar o campo invalida a busca em voo.
- `sem_texto_em_foco` como condição de execução de `teclas` e `orbitar_camera`.
- `rotulo_local_com_clima` é usado pela pílula do topo e pela linha "Atual" do painel (a primeira versão cortava o prefixo do texto da pílula; corrigido na revisão).
- Opção de desenvolvimento `--painel-local` abre o painel na partida, usada para a captura de tela que conferiu o visual.

### Descobertas que mudaram o desenho

- **A API devolve montanhas com o mesmo nome** (`feature_code: "MT"`): "Monte Verde" trazia 5 montanhas antes do primeiro povoado. Daí o filtro `PPL*`.
- **A busca mundial esconde distritos brasileiros:** Monte Verde/MG não aparecia nos 30 primeiros sem `countryCode=BR`. Daí Brasil como padrão.
- **Mesmo no Brasil, o distrito turístico ficava fora dos 8 primeiros:** a API lista antes povoados sem população informada. O teste com a internet mostrou isso, e a ordenação por população colocou Monte Verde/Camanducaia (4.132 habitantes) no topo.
- **`InputFocus::set` no Bevy 0.20 pede a causa do foco** (`FocusCause::Navigated`).

### Evidência TDD

- Vermelho (`task gate testes`): os 3 testes novos de `localidade.rs` falharam com os corpos vazios, e os 221 antigos passaram. A primeira tentativa falhou na compilação (o teste da câmera lenta montava `Localidade` sem `municipio`) e foi corrigida antes do vermelho válido.
- **Registro no mentor:** o vermelho foi rodado sem `--esperando-vermelho`, então o mentor não o gravou. No fechamento usei a dispensa com prova por mutação: trocar o filtro `starts_with("PPL")` por `starts_with("")` derruba `busca_le_resposta_real_e_filtra_lugares_habitados` ("a montanha (MT) tinha que sair"). Lição: com método TDD, rodar o primeiro gate de testes sempre com `--esperando-vermelho`.
- Verde: 227 passaram, 7 ignorados (entre eles o teste da busca real, que depende da internet e passou quando rodado com `--include-ignored`).

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-RF-046-tipos-1796481613006.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-RF-046-lint-1796481617921.log` |
| testes | APROVADO (vermelho visto antes) | `cargo test`, `docs-mentor/.evidencias/logs/TASK-RF-046-testes-1796481663085.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-RF-046-build-1796481686081.log` |
| validação manual | APROVADO | mantenedor em 05/12/2026 seguiu o roteiro abaixo e confirmou o funcionamento |

### Roteiro de validação manual

1. `cargo run --release -- --sorteio` e aperte `L`.
2. Digite "Monte Verde": o primeiro resultado deve ser Monte Verde · Camanducaia · MG. Clique e confira a pílula no topo.
3. Abra de novo, troque para **Mundo** e busque "Curitiba".
4. Escolha pela lista: Argentina → um estado → uma cidade.
5. Digite "Porto" no campo: o sorteio não pode pausar nem reiniciar.
6. `Esc` fecha; `Shift+L` sorteia uma cidade brasileira.

### Varredura §6

- Classe 2 (dado pessoal): o texto digitado na busca vai para `geocoding-api.open-meteo.com`. É nome de cidade, não dado pessoal; registrado no perfil de segurança. Nada mais encontrado nas cinco classes.
