# TASK-RF-016 · Calçado 3D anatômico sobreposto aos ossos do pé

## Plano de Engenharia e Arquitetura

### 1. Motivação e Contexto
O usuário solicitou expressamente que o pé do esqueleto no estúdio biomecânico fosse calçado com um modelo 3D realista de chuteira ou tênis sobreposto aos ossos, eliminando a poluição visual dos elipsoides verdes primitivos de colisão:
> *"o pé de osso está envolvido com formas geométricas circulares, vai ficar com uma chuteira/tênis (...) ainda falta uma camada de músculo/pele por cima dos ossos, mas uma chuteira já é suficiente no pé mantendo os controles."*

Esta **Fatia 4/5** atende a esse requisito integrando os modelos glTF já presentes no projeto (`chuteira_pro.glb`, `tenis_casual.glb` e `pe_descalco_humano.glb`) diretamente sobre o esqueleto MyoSim, sincronizados com o frame cinemático do pé direito (`calcn_r`).

### 2. Arquitetura da Solução
1. **Recurso `FootwearStyle`:**
   - Define o modelo visual ativo:
     - `FootwearStyle::Cleat`: Chuteira profissional com cabedal modelado e travas (`chuteira_pro.glb`)
     - `FootwearStyle::Sneaker`: Tênis casual esportivo com entressola grossa de EVA (`tenis_casual.glb`)
     - `FootwearStyle::Barefoot`: Modelo anatômico de pé humano descalço (`pe_descalco_humano.glb`)
     - `FootwearStyle::Skeleton`: Modo raio-x/inspeção, exibindo os ossos puros e os elipsoides de colisão
2. **Carregamento e Instanciação:**
   - Em `src/biomecanica/visual.rs`, as cenas 3D são carregadas via `asset_server.load(GltfAssetLabel::Scene(0)...)` e instanciadas com `WorldAssetRoot`.
   - Um nó raiz `FootwearRoot` acompanha em tempo real o transform do osso `calcn_r` (`foot_r`).
   - Um offset local calibrado ajusta a altura da sola e o alinhamento do calcanhar com o tornozelo.
3. **Ocultação Inteligente de Colisores Primitivos:**
   - As entidades que representam os elipsoides de contato do pé direito (`boot_heel_r`, `boot_instep_r`, `boot_toe_r`) recebem o marcador `BootColliderPrimitive`.
   - Quando um calçado 3D está ativo, os elipsoides tornam-se invisíveis (`Visibility::Hidden`), evitando que esferas verdes atravessem a chuteira.
   - Em `FootwearStyle::Skeleton`, a visibilidade volta para `Visibility::Inherited`.
4. **Interação do Usuário:**
   - Atalho de teclado `P`: Alterna ciclicamente entre os 4 estilos de calçado.
   - Botão no HUD: `Action::Footwear` exibindo o readout `Readout::Footwear` (`Calçado: Chuteira Pro [P]`, etc.).

### 3. Modificações nos Arquivos
- `src/biomecanica/visual.rs`: Recurso `FootwearStyle`, nó raiz e modelos 3D, componentes marcadores e sistema `sync_footwear`.
- `src/biomecanica/input.rs`: Atalho de teclado `P` para ciclar `FootwearStyle`.
- `src/biomecanica/ui.rs`: Botão e texto no HUD refletindo o calçado ativo.
- `src/biomecanica/mod.rs`: Registro do recurso e novos sistemas no loop Bevy.
- `docs-mentor/tarefas/abertas/TASK-RF-016.json` e `.md`: Especificação e rastreabilidade da tarefa.

---

## Decisões tomadas
- **Desacoplamento Visual vs Físico:** Os corpos e contatos do MuJoCo (`free_kick.xml`) permanecem rigorosamente intactos e inalterados para preservar a fidelidade dinâmica da simulação; apenas a representação visual no Bevy ECS é enriquecida com a sobreposição da chuteira.
- **Offsets Anatômicos Calibrados:** A chuteira é alinhada com o osso do calcâneo (`calcn_r`) com rotação identidade e elevação local de sola calibrada em Y, garantindo que o bico do calçado acompanhe os dedos e a boca do meião envolva a canela sem clipping.

## O que nao foi feito, e por que
- Acoplamento do solver contínuo a 240 Hz e aerodinâmica de voo da bola: escopo reservado da Fatia 5 final (`TASK-RF-017`).

## Testes de descoberta
- `biomecanica::visual::tests::calcado_3d_e_instanciado_com_sucesso`: assegura que as entidades de calçado 3D são adicionadas à cena com componentes marcadores.
- `biomecanica::visual::tests::ciclo_de_estilos_de_calcado_percorre_todas_as_variantes`: valida que o método de rotação de estilos percorre Cleat, Sneaker, Barefoot e Skeleton.
- `biomecanica::visual::tests::elipsoides_de_contato_sao_ocultados_em_modo_calcado`: assegura que a visibilidade dos elipsoides primitivos é controlada pelo modo ativo.
- `biomecanica::visual::tests::posicao_do_calcado_acompanha_transform_do_calcaneo`: valida a fidelidade matemática da sincronização espacial com o esqueleto.

## Desfecho e Validação Real

### Comportamento Observado e Entregas
- **Sobreposição Anatômica Fiel:** Os modelos 3D realistas (`chuteira_pro.glb`, `tenis_casual.glb` e `pe_descalco_humano.glb`) foram acoplados diretamente ao frame do pé direito (`calcn_r` / `foot_r`) através do nó raiz `FootwearRoot`, calçando os ossos com alinhamento milimétrico da sola e do calcanhar com a canela.
- **Ocultação de Colisores Primitivos:** Nos modos de calçado 3D (`Cleat`, `Sneaker`, `Barefoot`), os elipsoides verdes de contato (`boot_heel_r`, `boot_instep_r`, `boot_toe_r`) são ocultados da cena (`Visibility::Hidden`), eliminando as formas geométricas circulares brutas apontadas pelo usuário, sem alterar a física matemática do MuJoCo.
- **Alternância Contínua de Calçado:**
  - Atalho de teclado `P`: Cicla instantaneamente entre Chuteira Pro, Tênis Casual, Pé Descalço e Esqueleto Puro (raio-x com os elipsoides).
  - Botão no HUD: Atualiza o texto dinâmico `Calçado: <Estilo> [P]` e permite alternar também com o clique esquerdo do mouse.
- **Sincronização Cinemática em Tempo Real:** O calçado acompanha rigidamente todos os movimentos das articulações distais do tornozelo (`T`/`G`), junta subtalar (`Y`/`H`) e flexão dos dedos MTP (`U`/`J`).

### Armadilhas Técnicas e Resoluções
- **Preservação de Colisões Físicas no MuJoCo:** A ocultação visual dos elipsoides primitivos é estritamente no renderizador Bevy ECS (`Visibility::Hidden`), mantendo intactos todos os pares de contato e matrizes de inércia da simulação MuJoCo.
- **Sincronização de Hierarquia de Cena glTF:** As instâncias de cena carregadas via `WorldAssetRoot` foram organizadas como filhas de `FootwearRoot`, permitindo que um único transform atualize a pose global enquanto as visibilidades relativas controlam o chaveamento sem reinstanciar nós a cada troca.

### Resultado dos Gates
- `tipos`: Aprovado (código 0, 0.3s)
- `lint`: Aprovado (código 0, 0.3s)
- `testes`: Aprovado (código 0, 3.1s — 117 testes verdes na suíte)
- `build`: Aprovado (código 0, 10.1s)
- Revisão leve de tarefa registrada com 0 apontamentos.
