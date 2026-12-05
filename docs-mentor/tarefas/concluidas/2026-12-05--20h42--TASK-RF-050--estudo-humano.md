# TASK-RF-050 · Motor do globo detalhado: caixa de rolamentos superior e motor eletrico inferior com cara de motor (so visual)

## Origem

Pedido do mantenedor: "melhore a aparencia do motor, está muito simplorio sem cara de motor, precisa de mais detalhes. na pare superior fora do globo, e na ponta da parte inferior. com mcp blender". Ajuste no Portão 1: "15 mil não deve ser meta, é limite, limite a 10 mil".

## Plano aprovado (Portão 1)

O que existia (coordenadas Z-up do Blender, eixos paralelos a Y, para trás do globo):

| Parte | Onde | Como estava |
|---|---|---|
| Caixa de rolamentos superior | carcaça r=58 mm de y=0,330 a 0,465, flange r=78 mm, colar `parte_motor` r=54 mm de y=0,482 a 0,556, polia r=42 mm, eixo em z=1,295 | cilindros lisos, tampa chata, polia simples |
| Motor elétrico inferior | carcaça r=47 mm de y=0,330 a 0,550, anéis r=53 mm nas pontas, polia r=32 mm, eixo em z=0,773 | cilindro com 6 aletas rasas, tampa lisa, base retangular |

Plano:

- Nova função `detalhar_motor()` em `ferramentas/blender/preparar_globo_th.py`, gerando peças novas (prefixo `motor_det_`) com os materiais do modelo (aço, alumínio, estrutura), sem tocar na malha original do mantenedor.
- Superior: nervuras, tampa traseira com círculo de parafusos, bico de graxa, polia com flanges, sensor de rotação com cabo.
- Inferior: aletas de refrigeração, tampa do ventilador com grade na ponta da frente, caixa de ligação com tampa, parafusos e prensa-cabo, pés parafusados, plaqueta, olhal, flanges da polia.
- Só visual: o motor não tem colisor; o app em Rust não muda (nomes novos não casam com prefixos de tema em `graficos_ui.rs`).
- Limite de 10 mil triângulos, checado na auditoria do script (o modelo se repete a cada globo).
- Conferência: regenerar o GLB com o script sem mudanças e comparar com o atual antes de detalhar; depois GLB detalhado, renders, auditoria, gates e validação no app.
- MCP do Blender para iterar ao vivo; o resultado fica no script para sobreviver à regeneração do GLB.

**Proporcionalidade:** pediram mais detalhe nas duas partes do motor; proponho uma função no gerador que já existe, do mesmo jeito que entraram os LEDs, a mini câmera e a TV da mesa.

## Decisoes tomadas

- **Peças procedurais no script, iteradas pelo MCP.** O `globo_stresa_th.glb` é gerado do `.blend` do mantenedor pelo `preparar_globo_th.py`; edição só na janela do Blender sumiria na próxima geração. O MCP rodou a própria função do script na cena aberta (`exec` do arquivo com `__name__` diferente de `__main__`), e a função é idempotente: apaga os `motor_det_*` anteriores antes de recriar.
- **Quatro objetos, não dezenas.** `_MalhaDetalhe` acumula as primitivas num bmesh por conjunto (`motor_det_superior`, `motor_det_inferior`) com um slot por material; os cabos são curvas Bézier convertidas em malha (`motor_det_cabo_motor`, `motor_det_cabo_sensor`). Menos nós no glTF, menos entidades no Bevy por globo.
- **Sensor de rotação no topo da carcaça, não na lateral.** Na primeira versão ele ficou em +X, exatamente onde chega o braço curvo do suporte (que é espelhado nos dois lados).
- **Prensa-cabo do motor em -X.** O cabo em +X passava na frente da plaqueta.
- **Aletas de cima interrompidas** entre y=0,415 e 0,465: a coluna do suporte (x ±26 mm, y 0,42 a 0,46) atravessa o topo do motor. Aletas de baixo omitidas (±50° da vertical) para os pés.
- **Dois materiais novos:** `motor_borracha` (preto fosco: cabos, prensa-cabos, fundo da grade, corpo do sensor) e `motor_plaqueta` (azul metálico da plaqueta).

## O que nao foi feito, e por que

- Polia com canais em V moldados: a correia azul já ocupa a largura da polia; ficaram flanges laterais. Encoder no fim do eixo: a parede de acrílico da proteção fica a 4 mm da polia, sem espaço.
- Peças animadas (ventilador ou polia girando): fora do pedido.

## Testes de descoberta

Nenhum teste automatizado novo: a aparência só humano confere. O limite de triângulos virou checagem da `auditar_geometria()` (falha acima de 10 mil ou com zero peças).

## Aprendizados

- O MCP precisa do addon dentro do Blender e do servidor na mesma versão de protocolo. O `.mcp.json` roda `uvx mcp-for-blender` (PyPI); o addon foi instalado pelo mantenedor a partir do clone em `repo-outros-ubuntu/mcp/blender/mcp-for-blender` (2.5.0, idêntico ao embutido no servidor).
- Regenerar o GLB com o script sem mudanças dá JSON glTF idêntico ao versionado; o binário difere só na ordem dos índices de uma malha (bufferView 75, 276 palavras). Não é regressão.
- FPS travado em 60: é o VSync (`PresentMode::AutoVsync`, padrão desde a TASK-RF-042) seguindo o monitor onde a janela está. A máquina tem 2560x1080 a 59,91 Hz e 1920x1080 a 119,93 Hz; a telemetria de 06/11 já mostrava 59 e 120 FPS com a mesma janela e o mesmo Fifo. Não tem relação com o motor.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. `cargo run --release -- --sorteio`.
2. Orbitar até a traseira do globo: caixa superior com nervuras, flange parafusada, bico de graxa e sensor preto no topo.
3. Descer até o motor: grade do ventilador na ponta da frente, caixa de ligação com cabo, plaqueta em +X, pés parafusados.
4. Com vários globos, comparar o frame time (ms) no HUD; para ver FPS acima da taxa do monitor, desligar o VSync no painel de gráficos ou usar `--sem-vsync`.

## Desfecho e Validacao Real

- Detalhe final: 6.552 triângulos (limite 10.000), 4 objetos `motor_det_*`. Auditoria do script OK (69 objetos, 120.220 faces; folga do agitador +5,49 mm inalterada). GLB de 9,14 para 9,37 MB.
- Gates: tipos, lint, testes (suíte inteira, inclusive sorteios completos e `pino_desenhado_coincide_com_o_colisor`, que lê o GLB) e build aprovados.
- Validação manual: o mantenedor conferiu no app e validou.
- Armadilha de ambiente: a cena do mantenedor no Blender (`th-2.8.1-atual.blend`) ficou com os `motor_det_*` sem salvar; se salvar, o script apaga e recria, sem duplicar.
- Os backups `.blend`/`.glb` locais em `assets/sorteio/` não foram alterados nem commitados.
