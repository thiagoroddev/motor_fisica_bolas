# Roteiro · Produto de sorteio na web: épicos e ordem

- **Data:** 2026-12-05
- **Status:** roteiro aprovado pelo mantenedor ("salve o roteiro. concordo"). Nenhum épico planejado em detalhe, nenhuma tarefa aberta. Cada épico é planejado pela skill `planejamento` e por `processos/planejamento.md` só quando chegar a vez dele.
- **Origem:** conversa de 05/12/2026 sobre levar o modo `--sorteio` a público: ideias de acesso, custos, monetização, sementes e sorteio oficial.

---

## 1. Princípio do mantenedor

> "prefiro tudo pronto antes de lançar, sem pressa."

O jogo só é lançado com o módulo de estudo e as simulações em massa prontos, porque são eles que dão base aos artigos. A ordem abaixo segue duas regras:

1. **Base antes de quem depende dela.**
2. **Maior risco testado cedo,** mesmo sem pressa. Não é para lançar antes, é para não construir duas vezes.

## 2. Decisões já tomadas na conversa

- **Semente no sandbox:** nasce no aparelho da pessoa (`getrandom` local), sem servidor e sem custo.
- **Semente no sorteio oficial:** servidor com compromisso antes e revelação depois:
  - segredo de 32 bytes gerado no Worker;
  - publicação do hash do segredo e do hash da lista de palpites no fechamento;
  - a física roda no navegador de quem quiser conferir.
- **Sorteio oficial × sandbox (decisão de 09/12/2026):**
  - no sorteio oficial nenhuma variável muda livremente: os rotores usam sempre a rpm padrão do `globo_stresa.json` (57 rpm na rotação normal e 27 rpm na fase lenta, nos dois rotores);
  - mexer em variável (rpm, quantidade de bolas, local) é do sandbox, onde o interessante é ver o resultado mudar;
  - **a rpm é uma variável de categoria especial, que pode mudar durante o sorteio, e só no sandbox:** nenhum outro modo (simulador normal, oficial, reprodução) permite alterá-la, nem antes nem durante o sorteio; é sempre a padrão configurada. As teclas de rpm saíram do `--sorteio` na TASK-BG-009; o `Globe::definir_rpm` do núcleo fica para o sandbox;
  - **reproduzir, em qualquer modo, inclusive no sandbox, não deixa mudar nada** (rpm, quantidade de bolas, local etc.): o modo Reproduzir (`--reproduzir`, TASK-BG-009) carrega as variáveis do registro e trava todas; reproduzir com uma variável mexida e ainda dar o mesmo resultado seria prova de manipulação.
- **Um `getrandom` por sorteio:** os outros valores derivam da semente com rótulo (BLAKE3 com separação de domínio).
- **Sem dinheiro em ponto nenhum:**
  - "palpite", nunca "aposta";
  - recompensa só simbólica (apelido no quadro de honra, selos, ranking);
  - anúncio nunca ligado a palpite;
  - nomes próprios ou descritivos para os modos, sem logo nem identidade visual das loterias reais.
- **Anúncios × clima:** a Open-Meteo gratuita não permite uso comercial. Sem anúncios, usa a API gratuita com cache no Worker. Com anúncios, o padrão passa a ser o clima salvo ("offline (2024)"); o ao vivo só volta se a receita pagar o plano (cerca de € 29/mês, valor a confirmar).
- **Internacionalização (pedido de 13/12/2026, a planejar):**
  - o original é o português do Brasil, como está;
  - o idioma vem do país do aparelho, e a pessoa pode trocar;
  - entra no E6 (web) e no E12 (app nativo); o E11, que é teste, fica só em português;
  - os textos da interface saem do código para tabelas por idioma, no formato de cada engine (Babylon: JSON por idioma; Godot: `TranslationServer`; Unity: pacote Localization; Unreal: Localization Dashboard);
  - os nomes no código continuam em português (`contexto.json`: `idioma_do_codigo` pt-BR): a tradução é só do que a pessoa lê.
- **Clima sorteado:** só como opção extra declarada ("clima aleatório"). O clima não dá justiça ao sorteio; quem dá é o `getrandom` e o segredo do servidor.
- **Hospedagem prevista:**
  - Cloudflare Pages (sem cobrança de tráfego, limite de 25 MiB por arquivo);
  - Workers grátis ou US$ 5/mês;
  - D1/KV para dados.

  A física do sandbox no navegador mantém o custo quase independente do tráfego.
- **Limites do sorteio oficial (proposta, a confirmar no E9):**
  - 1 palpite por conta por sorteio (no máximo 3);
  - fechamento 10 minutos antes, com compromisso publicado;
  - login no modo oficial;
  - captcha invisível (Turnstile);
  - limite de chamadas;
  - regras de apelido;
  - pontuação por faixas e por temporada;
  - dados mínimos (LGPD).

## 3. Os épicos

| # | Épico | O que entrega | Depende de |
|---|---|---|---|
| **E1** | Núcleo independente | física, regras e semente num pacote Rust sem Bevy; teste de que a mesma semente dá o mesmo resultado no desktop, na web e no servidor (mesma biblioteca matemática) | — |
| **E2** | Teste da plataforma web (SPIKE) | Bevy web × Babylon.js × Three.js (PlayCanvas até 12/12/2026) com a mesma cena e o núcleo do E1: download compactado, tempo até o primeiro quadro, FPS num celular intermediário e num notebook, física em Web Worker a 240 Hz × 4 | E1 |
| **E3** | Modos de sorteio | modos inspirados nos reais (loterias federais do Brasil, EuroMillions, Shuangseqiu) e modo livre; regras em dados; três tipos de regra: k de N num globo, regras diferentes por globo, globos de dígitos; 100 bolas num globo e mais de 6 globos | E1 |
| **E4** | Simulações em massa configuráveis | lotes de sorteios sem tela, tabelas de resultados, testes estatísticos (qui-quadrado da frequência por bola), medição do custo de CPU por sorteio antes de prometer volumes | E1, E3 |
| **E5** | Análise de históricos reais | importação dos resultados oficiais, estratégias e padrões com filtros que se combinam, geração de palpites e estudos; usa as simulações do E4 como régua para mostrar, com números, o que um padrão prevê ou não | E3, E4 |
| **E6** | Produto web | o jogo no Babylon.js (escolhido no E2, ADR-010), interface do sandbox (modos e modo livre), páginas do módulo de estudo com gráficos em HTML/CSS (indexáveis) | E2, E3; mostra E4 e E5 |
| **E7** | Estúdio em primeira pessoa | andar pelo estúdio, pegar bolas de demonstração e arremessá-las; a física da bola livre contra o estúdio entra no núcleo e pode ser testada antes | E1, E6 |
| **E8** | Contas, quadro de honra e histórico | login (Google, Discord ou Twitch), apelidos com regras, perfil, registro histórico com dados mínimos | E6 |
| **E9** | Sorteio oficial | intervalo entre sorteios (a decidir; a proposta é diário em horário fixo, com edições especiais), compromisso no servidor, palpites com limites, pontuação por temporada | E1, E8 |
| **E10** | Artigos e lançamento | textos com os dados do E4 e do E5 (rascunhos podem começar nas fases 3 a 5), páginas legais (privacidade, termos, cookies), decisão sobre anúncios, checklist de lançamento | E4, E5, E6 |
| **E11** | Teste de engines nativas (SPIKE) | Godot (GDScript), Unity, Unreal e Babylon (web e Babylon Native) com a cena do E2 e a carga do produto copiada do app Bevy (globos de 1 a 6, TVs e CAM 2 ao vivo, placar, som), a física do núcleo por FFI, painel de efeitos com presets Mínima/Média/Alta e medida manual; Godot e Unity em desktop, Android e web, Unreal no desktop e no Android, Babylon na web e no Android; resultados num formato único em `benchmark/`; microteste de linguagem; decide a plataforma do app nativo (ADR-011). Plano: `2026-12-13--teste-de-engines-nativas.md`, épico TASK-SPIKE-010 (replanejado em 13/12/2026) | E1, E2 |
| **E12** | App nativo completo | o app do sorteio inteiro na engine escolhida pela ADR-011: o que o E11 já mediu (cena, carga do produto, painel) mais a regra de produto que ficou fora dele (clima e local, coleta da semente, registro e reprodução, atalhos), copiando o desenho do app Bevy | E11 |

**A confirmar com o mantenedor:** a **ferramenta de sorteio para streamers** (bola com nome até a capacidade do globo; bilhete com globos de dígitos acima dela, com novo sorteio visível; lista congelada com hash antes do sorteio) ficou fora da lista de 05/12. Se continuar nos planos, entra como E13 depois do E9 (o E11 passou a ser o teste de engines nativas e o E12 o app nativo completo, ambos em 13/12/2026), porque reaproveita a lista congelada e o compromisso da semente.

## 4. Ordem e raciocínio

| Fase | Épicos | Por que nesta posição |
|---|---|---|
| 1 · Fundações | E1, depois E2 | Tudo usa o núcleo (web, simulações em massa, servidor); separar agora evita três cópias. O E2 é o maior risco: decide onde a interface e o visual vão ser construídos. Com Babylon ou PlayCanvas, fazer sandbox e estúdio em primeira pessoa no Bevy seria trabalho dobrado |
| 2 · Domínio | E3 | Regras no núcleo; a interface do sandbox fica para o E6, já na plataforma definitiva |
| 3 · Dados | E4, depois E5 | As simulações em massa são a régua da análise de históricos: uma estratégia só mostra valor comparada com sorteios sabidamente justos. Isso mantém o módulo de estudo honesto, sem virar "dicas para ganhar" |
| 4 · Produto | E6, depois E7 | O E6 é a casca de tudo; o E7 é feito uma vez só, na plataforma final |
| 5 · Online | E8, depois E9 | O sorteio oficial precisa de contas e quadro de honra; é o único épico com servidor, custo e moderação |
| Paralela · Nativo | E11 | Não toca os arquivos do E6: a F1 vem antes, e as fatias de engine correm em paralelo com o produto web |
| 6 · Lançamento | E10 | Junta tudo: artigos, páginas legais, anúncios e checklist. Tudo é lançado de uma vez |

## 5. Pendências que destravam épicos

- **E5:** caminho da pasta de pesquisas do mantenedor sobre estudos de loteria ("depois adiciono o caminho aqui"). Foi dessa pesquisa que veio a decisão de começar pelo simulador.
- **E3:** confirmar nas fontes oficiais as regras atuais de cada modo antes de modelar, porque elas mudam com o tempo.
- **E9:** intervalo entre sorteios.
- **E13:** se a ferramenta para streamers continua nos planos.
- **E10:** preço real do plano comercial da Open-Meteo, se um dia o clima ao vivo voltar com anúncios.

## 6. Rascunhos ligados a este roteiro

- `docs-mentor/rascunhos/planejamentos/2026-12-05--sorteio-online-justo-verificavel.md` → base do **E9** (compromisso e revelação, modelo de ameaça, plataformas).
- `docs-mentor/rascunhos/analises/2026-12-05--sorteio-justo-verificavel-e-dados-reais.md` → base do **E9** e da seção 2 deste roteiro.
- `docs-mentor/rascunhos/ideias/2026-12-05--comparar-engines-e-levar-jogo-de-pc-para-web.md` → vira o **E2** (teste da plataforma web).
- `docs-mentor/rascunhos/ideias/2026-12-05--modulo-web-de-aleatoriedade-para-estudo-de-loterias.md` → dividida entre **E4**, **E5** e **E6**.
- `docs-mentor/rascunhos/planejamentos/2026-12-01--acabamentos-estudio-tv-e-portabilidade-multi-engine.md` → a seção de portabilidade multi-engine alimenta o **E2**.

## 7. Fora deste roteiro

Os outros modos do motor (futebol, biomecânica, carrinho, falta) seguem os planejamentos próprios e não fazem parte deste produto.

## Destino

Roteiro em aberto. Cada épico vira planejamento próprio em `docs-mentor/rascunhos/planejamentos/` quando chegar a vez dele; o primeiro é o **E1**.

- **E1** planejado em `docs-mentor/rascunhos/planejamentos/2026-12-06--e1-nucleo-independente.md` (06/12/2026) e aprovado no mesmo dia. Concluído em 10/12/2026 (TASK-REF-002 a TASK-TEST-002) e revisado na RG-002.
- **E2** planejado em `docs-mentor/rascunhos/planejamentos/2026-12-12--e2-teste-da-plataforma-web.md` (12/12/2026) e aprovado no mesmo dia, com **Three.js no lugar do PlayCanvas**. É o épico TASK-SPIKE-003, com as fatias TASK-SPIKE-004 a 009. Concluído em 20/12/2026.
  - **Resultado (13/12/2026, F4 · TASK-SPIKE-009):** a plataforma web é o **Babylon.js** (ADR-010, `docs-mentor/decisoes/2026-12-13--ADR-010--plataforma-web-babylonjs.md`, aprovada em 13/12/2026).
  - **Babylon e Three:** os dois passam no celular. O Babylon ganhou pela beleza e pelo desktop estável.
  - **Bevy web:** não passa no celular.
  - **O que isso muda no E6 e no E7:** os dois são escritos em JavaScript com o Babylon, sobre os contratos do E2 (cena, quadro da física e bola por shader). O E6 começa com o painel de efeitos da reserva.
  - **Nativo:** Godot, Unity e Unreal no desktop e no Android viram um épico próprio, ainda em rascunho (`docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md`).
