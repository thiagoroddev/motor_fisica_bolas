# TASK-RF-052 · Acabamento do globo: correia, braços, câmera em gimbal, cubo traseiro, travas com pinos, cores, mesa arredondada com LEDs e cópia .blend da cena final

## Origem

A tarefa começou com dois pedidos: "uma correia melhorzinha consegue fazer no código? aí já faz e exporta tudo em blend pra salvar". Na mesma sessão de acabamento, o mantenedor foi apontando defeitos e validando cada rodada:

1. **Braços do suporte do motor:** entravam na carcaça; deveriam prender na carcaça externa.
2. **Câmera da mesa:** estava low-poly e quadrada; o pedido era "uma câmera moderna pequena com gimbal".
3. **Base das pás:** encostava na parte fixa. No original, as pás ficam presas no que gira com elas e as hastes num tampo que gira ao contrário. Depois, a correção: a pá não pode sair de perto do fundo ("passar por baixo como uma pá") e o suporte criado por cima da raiz era desnecessário.
4. **Trava dos tubos:** era uma placa flutuante. O real é uma estrutura de alumínio fixa, com cabeças retangulares, bico preto e pino que entra no furo lateral do tubo. Depois, a correção: a estrutura fica do outro lado do tubo, com o pino de alumínio voltado para a boca do globo.
5. **Cores:** cadeira da catraca em alumínio ou plástico cinza, e estrutura do globo em cinza pintado (estava muito branca).
6. **Mesa:** "deixe mais chique, algo com LED, pode até mudar a forma ou arredondar as quinas".

## Plano aprovado (Portão 1)

O plano foi aprovado pelos pedidos diretos do mantenedor, rodada a rodada. Cada rodada foi registrada no `plano` do JSON da tarefa (`muda`, `criterios_aceite`, `riscos`) antes de ser executada:

- Tudo no gerador `ferramentas/blender/preparar_globo_th.py`, sem tocar no `.blend` de origem do mantenedor. Cada função é idempotente:
  - `trocar_correias`;
  - `assentar_bracos_na_carcaca`;
  - `adicionar_mini_camera_mesa` (refeita);
  - `refazer_montagem_do_cubo`;
  - `trocar_travas`;
  - `refazer_mesa`.
- Opção `--salvar-blend caminho.blend`: salva a cena pronta como `.blend` logo depois de exportar o GLB e nunca sobrescreve uma versão existente.
- No Rust:
  - giro só horizontal do garfo do gimbal (`placar_tv.rs`, com teste);
  - curso e sentido dos pinos das travas (`mod.rs`);
  - papéis de cor dos LEDs novos da mesa (`graficos_ui.rs`).
- A física não muda: nada disso tem colisor, e as placas e cubos de física continuam como estavam.

**Proporcionalidade:** pediram acabamento visual peça a peça e o `.blend` para backup. Cada pedido virou uma função no gerador que já existe, mais o mínimo de Rust para a animação acompanhar.

## Decisoes tomadas

- **Correia em V:**
  - laço fechado pelas tangentes externas das duas polias, com seção trapezoidal assentada 1,5 mm no canal;
  - as tiras retas do modelo saem só da saída gerada (faces de material `pedestal` em `motor_externo`).
- **Braços:**
  - corte booleano dos tubos na face de uma cinta parafusada em volta da carcaça;
  - as faces cortadas herdam o material do braço (`material_mode = TRANSFER`), senão a auditoria acusava slot vazio;
  - as nervuras longitudinais saíram porque cruzavam os tubos.
- **Câmera:**
  - base fixa, mais `cam_mesa_garfo` (o Rust gira só na vertical), mais `cam_mesa_cabeca` (aponta para o alvo, como antes);
  - o chanfro de vários segmentos saía em degrau: o `bmesh.ops.bevel` precisa de `profile=0.5`. Corrigido no auxiliar comum.
- **Cubo traseiro:**
  - o tronco do cone passou do agitador para a roda de pás. Visualmente não importa (é de revolução), e mecanicamente faz sentido;
  - as pás voltaram a ficar rentes ao fundo, e só a ponta da raiz anda 1,5 cm para entrar num prato de alumínio atrás do cone, na frente da flange fixa;
  - as hastes ficam num tampo com frisa escura, girando ao contrário.
  - Duas tentativas descartadas: cinta na metade do cone com raiz curvada 4 cm (tirava a pá do fundo) e suportes por cima da raiz (não seguravam nada).
- **Travas:**
  - perfil fixo atrás dos tubos, com cabeça, bico e anel no furo;
  - o nó `travas` passou a ser os 10 pinos de alumínio, com topo em 1,700 m, a altura da placa de física;
  - ao abrir, recolhem 38 mm para trás (`-CURSO_PINOS_TRAVA_M` em Z no glTF).
- **Cores:**
  - `estrutura` em tinta cinza média com leve verniz. O 0,50 linear de antes virava quase branco na tela;
  - cadeira da catraca em `plastico_cinza` opaco, inclusive nas bordas.
- **Mesa:**
  - cantos arredondados, corpo azul-marinho laqueado sobre rodapé grafite recuado, tampo grafite com aro cromado;
  - LEDs `globo_neon_mesa_contorno` e `globo_neon_mesa_rodape` (cor primária) e `globo_neon_mesa_quinas` (secundária);
  - mesma altura do tampo e mesma face da frente (vitrine e TV).

## O que nao foi feito, e por que

- **Polias e correia:** não giram com o globo; fica como sugestão.
- **Pinos das travas:** recolhem de uma vez, sem animação de curso, como a placa antiga.
- **Textura de tinta granulada na estrutura:** pediria UV e mapa assado; por enquanto é fosco com verniz.
- **Coluna quadrada que entra na carcaça superior por baixo:** fica escondida e parece soldada na cinta.
- **Pontas das pás perto do anel da emenda:** passam a cerca de 1 mm; não foram apontadas.

## Testes de descoberta

- `garfo_do_gimbal_segue_a_cabeca_so_na_horizontal` (`src/sorteio/placar_tv.rs`). O vermelho foi registrado antes, contra uma versão que inclinava o garfo.
- Auditoria do script:
  - garfo `cam_mesa_garfo` presente;
  - limites de triângulos do motor (7.896 de 10 mil) e do pistão (3.724 de 5 mil);
  - pedestal sem face coplanar em z=0,678.

## Aprendizados

- `bmesh.ops.bevel` com mais de um segmento precisa de `profile=0.5`; sem isso, a curva vira degrau.
- O booleano EXACT adiciona o slot de material do cortador; dar ao cortador o material do alvo e usar `TRANSFER` evita slot vazio.
- Cor no Principled é linear: 0,50 aparece como cinza muito claro (sRGB ≈ 0,73).
- Dividir peças mecânicas entre os nós animados (`roda_de_pas` e `agitador`) pede atenção ao que gira com o quê. O mantenedor corrigiu duas vezes pela lógica da máquina real.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. `cargo run --release -- --sorteio`.
2. Motor: correia em V nas polias e braços terminando na cinta.
3. Câmera da mesa: a cabeça inclina e o garfo só gira na horizontal.
4. Globo girando: cone e prato com as pás, tampo com as hastes ao contrário, nada encostando na parte cinza fixa.
5. Início do sorteio: os pinos das travas recolhem para trás das cabeças.
6. Cores da estrutura e da cadeira, mesa nova e LEDs trocando de cor no painel [G].
7. Abrir no Blender o `.blend` gerado com `--salvar-blend`.

## Desfecho e Validacao Real

- O mantenedor validou cada rodada no Blender e no jogo:
  - correia, braços e câmera;
  - cubo traseiro (depois da correção do prato);
  - travas e cores ("maravilha");
  - mesa.
- Gates (tipos, lint, testes e build) aprovados na última rodada.
- Auditoria do script OK: 72 objetos, 125.029 faces, folga do agitador +5,49 mm inalterada. GLB de 9,51 para 9,80 MB.
- `.blend` gerados nesta tarefa (fora do git, como os backups do mantenedor): `globo_stresa_th-final-2026-12-06.blend` e `-2` a `-8` em `assets/sorteio/`. O mais recente é o `-8`.
- Os `.blend` e `.glb` locais do mantenedor não foram alterados nem commitados.
