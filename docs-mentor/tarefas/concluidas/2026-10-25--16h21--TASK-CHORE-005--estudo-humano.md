# TASK-CHORE-005 · Otimizar dependências no perfil dev para o debug rodar sem lag

<!-- mentor:plano:inicio -->
## Plano aprovado (Portão 1 · 25/10/2026)

**Pedido original:** “Planeje otimizar as dependências no perfil dev (opt-level 3 para dependências, 1 para o nosso código), no produto e nos spikes, para o debug ficar rápido sem perder a compilação rápida.” Aprovação: “Aprovo o plano do perfil dev via .cargo/config.toml e autorizo o commit WIP da TASK-SPIKE-001 (com git add -f do controle_comum.rs, sem push) para liberar a vaga.”

**Problema:** em debug, Avian e Rapier gastam 3–4,5 ms por passo de física (orçamento de 4,17 ms a 240 Hz) e travam a tela; o release resolve, mas recompila o nosso código com otimização máxima a cada mudança. O meio-termo recomendado pelo Bevy é otimizar só as dependências (`opt-level = 3`) e deixar o nosso código em `opt-level = 1`.

**O que muda:**
1. `.cargo/config.toml` (já existe e guarda o `target-dir`) ganha `[profile.dev] opt-level = 1` e `[profile.dev.package."*"] opt-level = 3`. Vale para o produto e para os spikes de uma vez. Conferido num projeto de teste com `--manifest-path` a partir da raiz: dependência com `opt-level=3`, crate com `opt-level=1`.
2. `docs-mentor/padroes-de-stack/bevy.md`: registrar a decisão em “Decidido”, “Por que” e “Revisar quando”.
3. Registros da tarefa no mentor.

Não muda nenhum `Cargo.toml`, `Cargo.lock` nem código.

**Por que no `config.toml` e não em cada `Cargo.toml`:** um lugar só cobre produto e spikes; segue o padrão do projeto, que já põe configuração de build ali (ADR do Bevy); e não toca arquivos do laboratório, que pertencem à TASK-SPIKE-001 aberta. Desvantagem: só vale com o cargo rodando de dentro do repositório, igual ao `target-dir`. Alternativa: `[profile]` em cada `Cargo.toml` (produto, Avian, Rapier), forma da documentação do Bevy, independente da pasta, mas em três cópias. Outra: usar só `--release`.

**Critérios de aceite:**
0. Gates do produto passam (`check`, `clippy -D warnings`, `test`, `build`) pelo `task gates`.
1. `cargo build -v` mostra `opt-level=3` nas dependências e `opt-level=1` no `sala_bolas` e nos spikes.
2. A física não muda: `cargo test` passa e o benchmark headless (`-- --benchmark`) dá os mesmos resultados antes e depois.
3. O debug fica rápido: diagnóstico dos spikes em debug antes (≈2,96 e 4,48 ms por passo) e depois, perto do release; tempo do benchmark do produto em debug antes e depois.
4. A compilação continua rápida: tempo de recompilar depois de mexer em `src/main.rs`, antes e depois; o primeiro build completo, que só acontece uma vez, fica registrado.
5. Validação manual: o mantenedor roda `cargo run` (produto) e um spike em debug e confere se não há lag.

**Riscos:** recompilação completa das dependências em debug uma vez (~4–5 min por lockfile; produto e spikes têm lockfiles diferentes); depurador menos preciso dentro de Bevy, Avian e Rapier, com o nosso código ainda depurável; resultados numéricos não devem mudar, porque o Rust não liga matemática “rápida” com `opt-level`, e os testes e o benchmark conferem; depois disso o “debug lento” do relatório do spike deixa de se repetir, e os números de 25/10 ficam como histórico.

**Fora do escopo:** link dinâmico do Bevy, linker mais rápido (mold) e tirar o debuginfo das dependências.

**Proporcionalidade:** pediram otimizar as dependências no dev para produto e spikes; proponho 5 linhas num arquivo que já existe, mais o registro no padrão de stack. A tarefa nova só existe porque mexe no produto e precisa da vaga.

**Decisões aplicáveis:** ADR do Bevy 0.20 (configuração de build no `.cargo/config.toml`), `bevy.md`, `rust.md` (determinismo em f64, que não muda), `laboratorio.md` (não toca o laboratório).

**Reuso:** gates declarados, diagnóstico dos spikes e benchmark headless do produto como medição antes e depois.

**Habilidades:** `planejamento`, `consistencia-do-projeto`, `physics-test-validator`.

**Avaliação:** tamanho P; complexidade baixa, dominada por medir antes e depois; perfil econômico, esforço baixo; cerimônia Standard.

**Varredura obrigatória:** nada novo.

**Ordem com o spike:** commit WIP da TASK-SPIKE-001 com `git add -f` do `controle_comum.rs`, sem push, para liberar a vaga (feito: `e42a3df`).
<!-- mentor:plano:fim -->

## Revisão 2 aprovada · memória do linker · 25/10/2026

Nova evidência: durante as recompilações incrementais depois da mudança, a máquina (14 GiB) travou duas vezes. A medição por processo mostrou o linker `rust-lld` com pico de 6,0 GB no perfil antigo e 6,7 GB no novo (produto) e 7,7 GB no spike Avian antes de ser morto; o `rustc` ficou em ~0,5 GB. A causa principal é a informação de depuração completa das dependências processada no link. Opções apresentadas: `debug = false` nas dependências (recomendada), `split-debuginfo = "unpacked"` no perfil dev, e o meio-termo `debug = "line-tables-only"` nas dependências, que mantém arquivo e linha nos backtraces. O mantenedor escolheu o meio-termo (“meio termo”). Muda: `[profile.dev.package."*"]` ganha `debug = "line-tables-only"`. Novo critério: o pico do linker numa recompilação incremental do produto e do spike Avian cai abaixo do medido com depuração completa e nenhuma recompilação é morta. O restante do plano segue válido.

## Decisoes tomadas
- Perfil no `.cargo/config.toml`, não nos `Cargo.toml`: um lugar só para produto e spikes, no arquivo que já guarda o `target-dir`, sem tocar arquivos do laboratório da TASK-SPIKE-001. Conferido num projeto de teste que o perfil do config vale com `--manifest-path` a partir da raiz.
- Revisão 2, escolhida pelo mantenedor: `debug = "line-tables-only"` nas dependências, para cortar a memória do linker sem perder arquivo e linha nos backtraces. Opções descartadas: `debug = false` (menor ainda, mas sem linhas nas dependências) e `split-debuginfo = "unpacked"` (não medido).
- O benchmark do produto foi rodado de dentro de uma pasta temporária, porque grava relatórios versionados em `telemetry/`; a igualdade foi conferida contra os relatórios commitados.

## O que nao foi feito, e por que
- Link dinâmico do Bevy e linker alternativo (mold): fora do pedido; o ganho já atende.
- Relatório e roteiro da TASK-SPIKE-001: os números de “debug lento” passam a ser histórico; a atualização cabe ao spike quando for retomado, para não misturar arquivos do laboratório nesta tarefa.
- A comparação de recompilação do Avian antes × depois da revisão 1 ficou inconclusiva por causa da pressão de memória; a revisão 2 foi medida sem ela.

## Testes de descoberta
### Medições de 25/10/2026 (antes → depois do perfil)

- Opt-level efetivo (`cargo build -v`): `bevy_ecs`, `bevy_render`, `glam`, `avian3d`, `parry3d`, `rapier3d`, `bevy_rapier3d` com `opt-level=3`; `sala_bolas`, `futebol_spike_avian` e `futebol_spike_rapier` com `opt-level=1`.
- Benchmark headless do produto em debug (`sala_bolas --benchmark`, rodado numa pasta temporária porque grava em `telemetry/`): 72 → 31 ms. Os dez relatórios JSON e a saída de texto são idênticos byte a byte antes e depois, e iguais aos commitados.
- Custo por passo fixo em debug (`--diagnostico`, mediana de 3): Avian 2,90 → 0,27 ms; Rapier 4,28 → 0,35 ms (release: 0,24 e 0,31 ms). Diagnóstico aprovado em todas as execuções.
- Build completo único depois da mudança: produto 549 s, Avian 465 s, Rapier 428 s.
- Recompilação incremental depois de `touch src/main.rs`: antes 6,5 e 8,6 s; depois 14,3 (primeira) e 5,7, 7,6, 5,7, 6,4 s. Avian depois de `touch controle_comum.rs`: antes 30,7 e 20,1 s; depois 20,8, 10,5 e 51,3 s (sob pressão de memória), e a seguinte foi morta.
- Revisão 2 (`line-tables-only` nas dependências): build completo produto 432 s, Avian 324 s, Rapier 277 s, com linker em 2,53, 3,03 e 2,94 GB. Recompilação incremental: produto 7, 2 e 3 s (linker 2,65–2,82 GB); Avian 13, 4 e 2 s (linker 2,56–3,12 GB). Custo por passo em debug: Avian ~0,29 ms, Rapier ~0,38 ms. Benchmark do produto em debug ~30 ms, com os dez relatórios idênticos aos commitados. Flags efetivas: dependências `-C opt-level=3 -C debuginfo=line-tables-only`; `sala_bolas` e spikes `-C opt-level=1 -C debuginfo=2`.
- Janelas em debug, 1480×920, ~13 s cada: produto 119,7 FPS (antes 35,7), Avian 119,8 (antes 43,7), Rapier 119,7 (antes 27,5, mínimo 3,7). O produto rodou numa pasta temporária; `telemetry/` ficou intacto.
- **Achado:** a máquina (14 GiB) travou duas vezes por falta de memória durante recompilações incrementais do spike Avian. Medição por processo na recompilação do produto: o pico é do linker `rust-lld`, 6,0 GB no perfil antigo e 6,7 GB no novo (rustc ~0,5 GB). O Avian chegou a 7,7 GB antes de ser morto. A causa principal já existia (informação de depuração das dependências no link); o perfil novo somou ~0,7 GB. Execução parada para decidir a mitigação com o mantenedor.

## Aprendizados
- Num projeto Bevy, quem limita a recompilação em máquina de 14 GiB é o linker com a depuração completa das dependências, não o compilador.
- `/tmp` (onde fica o scratchpad) é apagado no reboot; medições de “antes” que precisam sobreviver devem ir para dentro do projeto ou ser comparadas com artefatos versionados.
- O `cargo` desta máquina está em `~/.cargo/bin` e não está no `PATH` dos shells não interativos.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Na raiz do projeto, `cargo run` (debug). Pressione Espaço, mexa na bola e veja se não há lag; o JSONL em `telemetry/performance/` registra o FPS.
2. `cargo run --locked --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- contact` (debug), mexa a perna e chute; repita trocando `avian` por `rapier`.
3. Opcional: mude uma linha do `src/main.rs` e rode `cargo run` de novo; a recompilação deve levar poucos segundos.

## Desfecho e Validacao Real
O perfil dev otimiza as dependências (`opt-level = 3`, `debug = "line-tables-only"`) e mantém o código do projeto leve (`opt-level = 1`, depuração completa), via `.cargo/config.toml`. Em debug, a física dos spikes caiu de 2,9–4,3 ms para ~0,3–0,4 ms por passo e as janelas do produto e dos dois spikes chegam a ~120 FPS (limite do vsync), contra 28–44 FPS antes. O benchmark físico do produto gera relatórios idênticos aos commitados. A recompilação incremental ficou igual ou mais rápida (produto 2–7 s, spike Avian 2–13 s).

Armadilha de ambiente: com a depuração completa nas dependências, o linker passou de 6,7 GB e a máquina de 14 GiB travou duas vezes; a revisão 2 (`line-tables-only`) baixou o pico para ~2,5–3,1 GB, e nenhuma compilação foi morta depois disso. O primeiro build completo depois de mudar o perfil leva de 5 a 7 minutos por projeto, uma vez só.

Gates: tipos, lint, testes (20) e build aprovados por `node mentor.mjs task gates TASK-CHORE-005`. Critérios 0–4 e 6 evidenciados. Validação manual (critério 5): as janelas automáticas em debug registraram ~120 FPS com o mantenedor interagindo, e o mantenedor confirmou: “Confirmei em debug sem lag (produto e spikes).”

Varredura obrigatória: segurança, nada novo (`RUSTSEC-2026-0344` no `ruzstd` do lockfile segue sem decisão); dados pessoais, nada; performance, o consumo de memória do link foi o achado desta tarefa e está mitigado; requisitos, nada contradito; gates, todos executaram de fato (20 testes rodaram).

```json mentor:memoria
{
  "resultado": "Perfil dev com dependências em opt-level 3 e line-tables-only e código do projeto em opt-level 1, via .cargo/config.toml; debug do produto e dos spikes a ~120 FPS, física idêntica e recompilação rápida.",
  "aprendizados": [
    "O linker rust-lld com depuração completa das dependências do Bevy passa de 6,7 GB e trava máquina de 14 GiB; line-tables-only nas dependências baixa para ~3 GB.",
    "O benchmark headless do produto grava em telemetry/ relativo à pasta atual; rodar de uma pasta temporária para não sujar arquivos versionados.",
    "/tmp é apagado no reboot; evidência de antes deve ser comparada com artefatos versionados."
  ],
  "limites_conhecidos": [
    "O perfil só vale com o cargo rodando dentro do repositório.",
    "O depurador não mostra variáveis dentro das dependências; só arquivo e linha."
  ]
}
```
