# TASK-RF-013 · Infraestrutura MuJoCo, dependências e assets biomecânicos MyoSim

## Plano de Engenharia e Arquitetura

### 1. Motivação e Contexto
O mantenedor solicitou trazer para o repositório o projeto de biomecânica de chutes desenvolvido em `/run/media/thiagorod/HD NOVO/dev/biomecanica-bolas`, aplicando o mesmo esqueleto anatômico MyoSim, os 7 eixos articulares de controle da perna direita, a mesma interface de estúdio com painéis interativos e preparando a integração para calçar o pé com modelo 3D comercial e acoplar o solver aerodinâmico contínuo a 240 Hz do projeto.

Como acordado no planejamento do épico `TASK-RF-012`, o trabalho é executado de forma fatiada e sem atalhos. Esta **Fatia 1/5** é responsável pela base de infraestrutura:
1. Integração da dependência `mujoco-rs` (`v7.0.0`) e configuração de compilação/link dinâmico com o SDK C do MuJoCo 3.17.0.
2. Organização e cópia dos modelos anatômicos (`free_kick.xml`) e das ~60 malhas STL de ossos do MyoSim (`assets/models/meshes/`).
3. Importação da fonte `NotoSans-Regular.ttf` e sua licença (`NOTO-LICENSE.txt`) em `assets/fonts/`.
4. Implementação do carregador canônico e testes automatizados de sanidade e estabilidade numérica.

### 2. Modificações nos Arquivos
- `.cargo/config.toml`: Configuração de `[env]` com `MUJOCO_DYNAMIC_LINK_DIR` e `rustflags` de rpath para localizar `libmujoco.so` automaticamente durante a compilação e em tempo de execução.
- `Cargo.toml` & `Cargo.lock`: Inclusão da dependência `mujoco-rs = "=7.0.0"`.
- `vendor/mujoco-3.17.0/`: Headers C (`include/`) e biblioteca dinâmica (`lib/libmujoco.so.3.17.0`) totalizando apenas 13 MB.
- `assets/models/free_kick.xml`: Modelo MJCF com normalização de `meshdir="."` para carregar as malhas de forma autocontida a partir do diretório de assets do projeto.
- `assets/models/meshes/`: 68 arquivos `.stl` de ossos extraídos do MyoSim (fêmur, tíbia, fíbula, pelve, tálus, vértebras, etc.).
- `assets/fonts/`: Fonte NotoSans e licença OFL.
- `src/physics/mod.rs` & `src/physics/biomecanica.rs`: Módulo de carregamento do modelo via `Arc<MjModel>` e testes de fumaça.

---

## Decisoes tomadas
- **Adoção do SDK MuJoCo 3.17.0 local em `vendor/mujoco-3.17.0/`:** Em vez de exigir que desenvolvedores instalem o SDK manualmente no sistema operacional via variáveis globais, o SDK C minimalista (`include/` e `lib/`, 13 MB) foi alocado sob `vendor/` e apontado de forma transparente pelo Cargo no `.cargo/config.toml`.
- **RPath automático no linker:** Adicionamos flags de link `-C link-arg=-Wl,-rpath,...` ao Cargo, garantindo que os binários e testes encontrem a biblioteca `libmujoco.so` sem necessidade de rodar `source env.sh` ou declarar `LD_LIBRARY_PATH`.
- **Isolamento de malhas em `assets/models/meshes/`:** Todas as malhas STL de ossos foram colocadas sob a hierarquia padrão de `assets/` do projeto, permitindo que o Bevy e o MuJoCo acessem os mesmos arquivos de forma canônica.

## O que nao foi feito, e por que
- Integração de renderização no Bevy e criação dos sistemas de ECS: delimitado estritamente para a Fatia 2 (`TASK-RF-014`).
- Interface gráfica e sliders: delimitado para a Fatia 3 (`TASK-RF-015`).

## Testes de descoberta
- `physics::biomecanica::tests::modelo_anatomico_myosim_carrega_com_sucesso`: validou que o modelo `free_kick.xml` é carregado sem falhas pelo parser C do MuJoCo, confirmando a presença de todos os 7 eixos articulares declarados e das geometrias de colisão do calçado.
- `physics::biomecanica::tests::simulacao_mujoco_avanca_passos_com_estabilidade_numerica`: confirmou que 20 passos a $\Delta t = 1\text{ ms}$ rodam deterministicamente sem produzir `NaN` ou `Inf`.

## Desfecho e Validacao Real
A infraestrutura do MuJoCo e os recursos anatômicos do MyoSim foram integrados com sucesso absoluto:
- **Compilação e Linker:** `cargo check`, `cargo clippy -- -D warnings` e `cargo build` executam sem nenhum aviso ou falha de link.
- **Bateria de Gates:** Todos os 4 gates declarados do projeto (`tipos`, `lint`, `testes`, `build`) foram executados e aprovados com código de saída 0.
- **Suíte de Testes:** A suíte cresceu de 104 para 106 testes passando com 100% de sucesso, sem nenhuma regressão nas mecânicas existentes (carrinho, cobrança de falta, calibrador FIFA, etc.).
- **Prontidão:** O ambiente e os modelos estão totalmente preparados para a implementação dos componentes Bevy ECS e cinemática na Fatia 2 (`TASK-RF-014`).
