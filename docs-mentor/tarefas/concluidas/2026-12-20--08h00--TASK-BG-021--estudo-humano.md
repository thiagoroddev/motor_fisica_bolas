# TASK-BG-021 · Godot, Unity e Babylon: alternar o tema volta exposição e rugosidade do piso ao padrão do tema (padrao_por_tema do contrato) e marca Personalizado, como o Bevy

## Plano técnico (Portão 1)

### Pedido original
Ao alternar o tema (T e botão do painel), voltar `exposicao` e `rugosidade_piso` ao `padrao_por_tema` do tema novo,
lido de `benchmark/contrato/painel.json` (com `calibracao.<engine>.<tema>.ajuste` se houver), e marcar Personalizado,
como o Bevy (`ConfigGrafica::alternar_tema`, `src/sorteio/graficos_ui.rs`).

Ampliação pedida pelo mantenedor na validação: as três engines herdaram os materiais próprios do claro (chão branco,
pódio e paredes claros). O claro deve usar os materiais do escuro, como o Bevy depois da TASK-BG-020.

### Causa (demonstrada no código)
As três engines tratam `tema` como chave comum em `mudar_chave` / `MudarChave` / `mudarChave`: troca o valor, marca
Personalizado, reaplica. O `padrao_por_tema` só era lido em `aplicar_preset`. Depois de T, o claro ficava com −1,0 de
exposição e 0,08 de rugosidade. No Babylon, `tema` estava na lista `apenasLuzes` de `mudarChave`, que pula `montarPos`,
onde a exposição é aplicada: resetar a exposição sem tirar `tema` dessa lista não mudaria a imagem.

Os materiais: cada `efeitos` tinha `escuro ? <cor do escuro> : <cor clara>` para piso, pódio, parede, teto, ripado, arco
e telão, e um fundo claro. O `cena.json` só traz os valores do escuro.

### O que muda, arquivo por arquivo
- `benchmark/engines/godot/projeto/principal.gd`: `padrao_no_tema(c, tema)` (ajuste da Godot → `padrao_por_tema[tema]` →
  `padrao`), usado por `aplicar_preset`; `mudar_chave("tema")` chama `_voltar_ao_padrao_do_tema`, que volta ao padrão do tema
  novo toda configuração visível com `padrao_por_tema`.
- `benchmark/engines/unity/projeto/Assets/Scripts/Runtime/PrincipalSorteio.cs`: `PadraoNoTema` e `VoltarAoPadraoDoTema`, mesma regra.
- `benchmark/engines/babylon/src/principal.js`: `padraoNoTema` e `voltarAoPadraoDoTema`, mesma regra; `tema` sai de `apenasLuzes`.
- `benchmark/engines/godot/projeto/efeitos.gd`, `benchmark/engines/babylon/src/efeitos.js`,
  `benchmark/engines/unity/projeto/Assets/Scripts/Runtime/EfeitosURP.cs`: o claro usa cor, metal e rugosidade do escuro em
  piso, pódio (topo e base), parede, teto, ripado e arco, a emissão do telão do escuro e o fundo do escuro. Luz (cores e
  intensidades), ambiente/IBL e emissão de LED, neon, softbox e holofote seguem por tema, como no Bevy.

Decisão de desenho: resetar todo item com `padrao_por_tema` (dirigido pelo contrato) em vez de nomear os dois. Hoje são
exatamente `exposicao` e `rugosidade_piso`, os mesmos do Bevy.

### Critérios de aceite
1. Em cada engine, a partir do preset (escuro): T → claro com 0,5 / 0,18; T → escuro com −1,0 / 0,08.
2. Após a troca o painel mostra Personalizado (origem do preset mantida); aplicar um preset dá os mesmos valores de antes.
3. Babylon: a imagem muda de exposição na troca (pós refeito).
4. No claro, materiais e fundo são os do escuro nas três engines.
5. Gates do projeto passam.

### Riscos
- Ordem em `--efeitos` (Godot, Babylon): `exposicao:x,tema:claro` perde o `x`. Nenhum script ou documento usa tema em
  `--efeitos`; o Unity aplica `--tema` antes de `--efeitos`.
- Babylon: trocar o tema refaz o pós, o mesmo custo de um +/− de exposição.

### Alternativas consideradas
- Nomear só `exposicao` e `rugosidade_piso`: pegaria o caso, mas diverge do contrato se ele crescer.
- Reaplicar o preset de origem com o tema novo: apagaria as outras escolhas do usuário.

## Decisoes tomadas
- Reset dirigido pelo contrato (todo item com `padrao_por_tema`), com o ajuste de calibração da engine no tema novo.
- A busca do padrão foi extraída do preset para um helper por engine, sem mudar o resultado do preset.
- Materiais: o mesmo recorte do Bevy na TASK-BG-020. A emissão do telão no Unity tinha também intensidade por tema
  (1,8/1,2); ficou a do escuro, como a cor.
- O fundo escuro do Unity (0,03; 0,045; 0,08) não é o do Bevy (0,015; 0,022; 0,042); mantido o valor da engine, fora do escopo.

## O que nao foi feito, e por que
- Unreal (TASK-SPIKE-028) fica no worktree dele.
- Achado fora do escopo, anterior a esta tarefa (o pacote da pasta principal faz igual): no Babylon em WebGPU, ligar
  o SSR com o jogo rodando (preset Média → Alta pela tecla 3, ou só "Reflexos SSR" no painel) deixa a tela preta.
  O Chrome acusa `GPUValidationError: Color target has no corresponding fragment stage output ... targets[3]` no passe
  `sceneprePassRT`: o PrePass refeito pelo `montarPos` passa de 3 para 4 alvos (entra o de refletividade) e um pipeline
  segue com 3 saídas. Marcar todos os materiais como sujos não resolve, então não é material; suspeita no clear do
  WebGPU. Abrir já em Alta (`?preset=alta`) funciona. Fica para tarefa própria.
- Ajuste fino de luz do claro por engine: o claro agora é mais escuro que antes em todas; calibração pela imagem é da TASK-SPIKE-023.

## Testes de descoberta
Nenhuma. As engines do benchmark não têm suíte de testes; a conferência rodou cada engine de verdade.

## Aprendizados
- No Babylon, a lista `apenasLuzes` decide se o pós é refeito: qualquer chave que mexa em exposição precisa sair dela.
- A captura do Unity só dispara com o sorteio rodando (`--iniciar`); sem ele o player fica aberto até o timeout.
- O player Unity pode lançar, de forma intermitente, `TypeInitializationException` em `UIDocument..cctor`
  (`Dictionary.Resize` dentro do engine); na segunda rodada não ocorreu.
- Rodar uma engine com música ligada no navegador do app deixa o som tocando; conferir com `--sem-audio`/`?sem-audio` e
  fechar a aba ao terminar.

## Roteiro Sugerido de Validacao Manual (Usuario)
- Godot: `godot --path benchmark/engines/godot/projeto` (depois de `node benchmark/engines/godot/preparar.mjs`), G para o
  painel, T três vezes: Exposição 0,50 / Rugosidade 0,18 no claro, −1,00 / 0,08 no escuro, preset Personalizado; chão e
  pódio azul-marinho no claro.
- Babylon: `node benchmark/engines/babylon/preparar.mjs`, `node benchmark/servidor/servir.mjs`, abrir
  `http://localhost:8093/babylon/index.html`, mesmo roteiro (T e o seletor Modo Estúdio).
- Unity: `node benchmark/engines/unity/preparar.mjs --exportar` e
  `benchmark/engines/unity/exportado/linux/e11-unity.x86_64 --preset=alta`, mesmo roteiro.

## Desfecho e Validacao Real
- Godot (script SceneTree temporário que carrega `principal.tscn` e chama `mudar_chave("tema")`, o caminho da tecla T e do
  painel): preset escuro −1,0/0,08 → T claro 0,5/0,18 Personalizado (Alta) → T escuro −1,0/0,08 → T claro 0,5/0,18;
  preset Média volta ao preset puro. Capturas: escuro × claro→escuro 0,87% (igual). Depois da ampliação, captura do claro
  com piso e pódio azul-marinho, como a captura do Bevy da TASK-BG-020.
- Babylon (pacote do worktree no navegador do app): T×3 e seletor do painel dão 0,50/0,18 e −1,00/0,08, Personalizado
  (Média). Brilho da região 3D: após T 181,54; exposição 0,40 à mão 177,93; 0,50 à mão 181,53, ou seja, o pós recebeu a
  exposição do tema. Depois da ampliação, claro com piso e pódio escuros.
- Unity (player Linux exportado do worktree, `--sem-audio --iniciar --captura`): `--tema claro` × `--tema claro` com
  `exposicao:0.5,rugosidade_piso:0.18` explícitos 0% (igual); × exposição −1,0 −47,6%; escuro × claro→escuro 2,02%
  (igual); escuro × claro +87,7%. Captura do claro com piso e pódio azul-marinho.
- Web de Godot e Unity (gerados deste ramo, a pedido, e abertos com `?sem-audio&preset=alta` no navegador do app):
  Godot Web (`preparar.mjs --web --exportar`) e Unity Web WebGL2 (`preparar.mjs --web`) dão, pela tecla T, claro 0,50/0,18
  Personalizado com piso e pódio azul-marinho, e de volta ao escuro −1,00/0,08. O `preparar.mjs` do Godot (e o do
  Babylon) procura a cena do E2 em `.mentor-saidas/` do próprio worktree, onde ela não está; rodei uma cópia com o
  caminho da pasta principal. O do Unity já procura a cena na pasta principal sozinho.
- Armadilhas: a primeira rodada de captura do Unity ficou sem `--iniciar` e esperou o timeout; uma aba do Babylon com
  música ficou aberta no navegador do app (fechada). Nenhum player ficou aberto ao fim.
- Gates (`task gates TASK-BG-021`): tipos, lint, testes, build e determinismo APROVADOS. A primeira bateria falhou em
  testes por timeout de 300 s (compilação do zero concorrendo com a exportação do Unity); repetida com o cache quente, passou.
