# TASK-RF-020 · Persistência de postura customizada e arsenal de poses de chute pessoais

<!-- mentor:plano:inicio -->
## Plano Técnico Integral (Portão 1)

### 1. Diagnóstico do Problema e Motivação
Atualmente, no modo biomecânica (`cargo run -- --biomecanica`), qualquer ajuste fino feito pelo usuário na postura do boneco (avanço longitudinal Y, passada lateral X, altura Z, inclinações Roll/Pitch) e nos 7 ângulos da perna direita existe apenas na memória volátil da sessão.
- Ao fechar o executável ou reiniciar a aplicação, todas as calibrações personalizadas são perdidas, forçando o usuário a reconfigurar tudo do zero a cada execução.
- Ao alternar entre os presets nativos com `[V]`, a pose customizada atual é sobrescrita sem possibilidade de recuperação.
- O usuário necessita de um fluxo fluido onde:
  1. A postura atual seja persistente por padrão (a pose configurada permanece mesmo após fechar e reabrir o estúdio);
  2. Haja uma funcionalidade formal de **Arsenal de Poses Pessoais** (salvar a pose atual em slots nomeados/indexados e carregá-la quando quiser);
  3. O reset comum (`[Backspace]`) apenas reinicie a bola e recoloque o boneco na pose preparada ativa, mantendo a customização intacta;
  4. O "reset do zero" (restauração aos parâmetros de fábrica) seja uma ação explícita e controlada (`[Shift+Backspace]` ou botão dedicado no HUD).

### 2. Arquitetura da Solução e Estrutura de Dados
Adotaremos o padrão de **User Preset Bank / Arsenal Serializado em JSON** com `serde` e `serde_json`, localizado canonicamente em `assets/data/biomecanica_arsenal.json`:

1. **Estrutura `PoseProfile`:**
   - `nome: String` (ex.: "Slot 1: Minha Trivela Aberta", "Slot 2: Chapa Curta", etc.)
   - `preset_base: String` (nome do preset de origem para referência)
   - `body_offset: [f64; 3]` (X, Y, Z da raiz corporal)
   - `body_lean: [f64; 2]` (Roll, Pitch do tronco)
   - `ready_pose: [f64; 7]` (ângulos dos 7 eixos na preparação)
   - `follow_pose: [f64; 7]` (ângulos dos 7 eixos no follow-through)
   - `adjustments: [f64; 7]` (ajustes manuais aplicados)
   - `criado_em: String` (timestamp ISO para auditoria)

2. **Estrutura `ArsenalStorage`:**
   - `versao: u32` (para compatibilidade e migrações futuras)
   - `slot_ativo: usize`
   - `ultima_sessao: Option<PoseProfile>` (pose ativa ao fechar o jogo)
   - `slots: Vec<PoseProfile>` (banco de poses pessoais salvas)

3. **Operações em `KickRig` (`src/biomecanica/rig.rs`):**
   - `load_arsenal()`: Carrega o arquivo JSON do disco; se não existir ou estiver corrompido, realiza fallback defensivo sem panic.
   - `save_arsenal()`: Salva atomicamente o estado em disco.
   - `save_to_slot(slot: usize, nome: Option<String>)`: Grava a pose atual no slot selecionado.
   - `load_from_slot(slot: usize)`: Carrega e aplica imediatamente a pose do slot na cadeia cinemática do MuJoCo.
   - `cycle_slot()`: Alterna sequencialmente entre os slots salvos no arsenal.
   - `reset_to_factory_defaults()`: Restaura os parâmetros originais de fábrica do preset atual.
   - `reset()`: Preserva a customização da pose ativa e apenas reseta o cronômetro, a bola e as forças físicas para nova tentativa de chute.

4. **Interface Gráfica e Feedback (`src/biomecanica/ui.rs`):**
   - Seção no painel esquerdo (`00 POSIÇÃO & POSTURA`) com:
     - Botão `Arsenal: [Slot 1] Carregar   [F6]`
     - Botão `Salvar no Slot   [F5]`
     - Botão `Restaurar Padrão de Fábrica   [Shift+Bksp]`
     - Mensagem de status visual com timer ("Pose salva no Slot 1!", "Padrões de fábrica restaurados!").

5. **Mapeamento de Atalhos Ergonômicos (`src/biomecanica/input.rs`):**
   - `[F5]` ou `[Ctrl+S]`: Salva a pose corrente no slot ativo do arsenal.
   - `[F6]` ou `[B]`: Cicla e carrega as poses do arsenal pessoal.
   - `[Shift+Backspace]`: Restaura para os padrões de fábrica.
   - `[Backspace]`: Mantém a pose preparada e reseta o chute para tentar novamente.

### 3. Critérios de Aceite e Verificação
1. **Persistência de Sessão:** A postura e os 7 ângulos customizados persistem ao fechar e reabrir o executável (`cargo run -- --biomecanica`).
2. **Arsenal Pessoal:** O usuário pode salvar e carregar múltiplos slots de poses, com recomposição cinemática fiel de todos os eixos e da posição relativa à bola.
3. **Reset Proporcional:** `[Backspace]` reinicia o chute preservando a pose atual; `[Shift+Backspace]` ou o botão do HUD restaura os valores de fábrica do preset.
4. **Resiliência:** Ausência de arquivo ou JSON inválido cai graciosamente nos valores padrão de fábrica sem quebrar a simulação.
<!-- mentor:plano:fim -->


## Desfecho e Validacao Real

### 1. Implementação Concluída
- **Persistência Contínua de Postura e Articulações (`src/biomecanica/rig.rs`):** Implementadas as estruturas serializáveis `PoseProfile` e `ArsenalStorage` com `serde` e `serde_json`. Ao modificar eixos ou postura com sliders ou atalhos, o estado é preservado automaticamente em `assets/data/biomecanica_arsenal.json` no campo `last_session`, e restaurado fielmente na inicialização de `KickRig::load()`.
- **Arsenal Pessoal de Poses (`src/biomecanica/rig.rs`):** Implementados métodos `save_to_current_slot()`, `cycle_slot()`, `apply_profile()` e `save_arsenal()`, permitindo salvar configurações em múltiplos slots nomeados (`Slot 1` a `Slot 5`) e alternar entre eles a qualquer momento com recomposição cinemática exata.
- **Diferenciação Estrita de Reset de Chute vs Reset de Fábrica:**
  - O reinício de simulação (`reset()` com `[Backspace]`) foi modificado para **não apagar** os ajustes articulares (`adjustments`) nem a postura, mantendo intacta a pose preparada pelo operador.
  - A restauração para os parâmetros limpos de fábrica foi desacoplada em `reset_to_factory()` (`[Shift+Backspace]` ou botão dedicado no HUD).
- **Interface e Atalhos Ergonômicos (`src/biomecanica/ui.rs` e `src/biomecanica/input.rs`):**
  - Adicionada linha de botões `Salvar [F5]`, `Arsenal: Slot X [F6]` e `Restaurar Fábrica [Shift+Bksp]` no painel esquerdo com notificação transitória de status (`status_notification`) e atualização do rodapé de atalhos.

### 2. Validação Automatizada e Gates
- Suíte completa de 29 testes do módulo `biomecanica` aprovada (`cargo test --bin sala_bolas biomecanica`), incluindo 4 novos testes específicos:
  - `persistencia_de_sessao_salva_e_restaura_postura_e_articulacoes`
  - `arsenal_salva_carrega_e_cicla_slots_pessoais`
  - `reset_normal_preserva_customizacao_e_reset_fabrica_restaura_padrao`
  - `fallback_seguro_para_json_ausente_ou_invalido`
- Bateria formal de gates do mentor executada via `node mentor.mjs task gates TASK-RF-020`.
