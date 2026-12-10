# TASK-TEST-002 · F5 do E1: prova de determinismo entre x86_64 e wasm32 e gate determinismo

Origem: F5 do plano do E1 (`docs-mentor/rascunhos/planejamentos/2026-12-06--e1-nucleo-independente.md`) e ADR-008. Aprovado pelo mantenedor em 10/12/2026 ("Aprovado"). Registrada como TEST, e não REF como dito no plano apresentado, porque a fatia é de verificação.

<!-- mentor:plano:inicio -->

## Plano da F5 · Prova entre alvos (Standard, M)

**O problema.** A promessa da ADR-008, o mesmo sorteio no desktop e na web, só vale se houver uma prova automática; sem ela, vale até a próxima mudança no núcleo.

**O que os experimentos já mostraram** (projeto temporário fora do repositório, núcleo atual compilado para `wasm32-unknown-unknown` e rodado no Node 26):

| Sorteio | Nativo | wasm32 no Node |
|---|---|---|
| semente 1, sem clima | `34fd7be2d5a90bd0` | igual |
| semente 2, sem clima | `0a9d8f624d56574c` | igual |
| semente 7, clima de La Paz (3.640 m), modo `AmbienteRealCompleto` | `b6c7f0472c9a2676` | igual |

O risco principal da fatia (o wasm divergir) não apareceu. O custo é de cerca de 28 s por sorteio no wasm.

**O que muda, arquivo por arquivo:**

- **`crates/nucleo_bolas/src/referencia.rs` (novo)**
  - `digest(&Globe)`: o mesmo FNV-1a de hoje, que sai do teste e passa a ser público.
  - `CASOS`: os 8 sorteios de referência de hoje mais 2 com clima.
    - La Paz, no modo `AmbienteRealCompleto`.
    - Manaus, no modo `EstudioClimatizado`.
  - `rodar(caso)`: roda o sorteio do caso até o fim.
  - Fica no núcleo porque a web do E9 poderá usá-lo como autoteste antes de confiar na matemática do navegador.
- **`crates/nucleo_bolas/src/lib.rs`:** `pub mod referencia;`.
- **`crates/nucleo_bolas/src/globe.rs`:** o teste `digest_de_referencia_de_8_sorteios` passa a percorrer `CASOS`.
  - Os 8 valores atuais não mudam; o histórico deles vai junto para o módulo.
  - Os 2 casos com clima entram como caracterização nova.
- **`crates/determinismo/` (novo, membro do workspace)**
  - `Cargo.toml`.
  - `src/lib.rs`: `cdylib` com exportações C simples, sem `wasm-bindgen` e sem dependência nova. Expõe quantos casos há, o digest esperado e o digest calculado de cada um.
  - `src/main.rs`: calcula os mesmos digests no nativo, em paralelo.
- **`ferramentas/determinismo/comparar_alvos.mjs` (novo)**
  - Compila o crate para nativo e para wasm32 e roda os 10 casos no Node, em workers paralelos.
  - Imprime uma tabela com referência, nativo e wasm.
  - Sai com erro se alguma coluna divergir.
- **`docs-mentor/contexto.json`:** gate `determinismo` com `node ferramentas/determinismo/comparar_alvos.mjs`.
  - No perfil enxuto do projeto ele é aconselhado, não obrigatório.
  - Não existe hook de pre-push neste repositório, então o gate não pesa em todo push.
- **Documentação:**
  - ADR-008: a linha da F5 e uma consequência nova sobre o gate.
  - Plano do E1: F5 concluída.
  - `rust.md`: tarefa que mexe no núcleo roda o gate `determinismo`; pré-requisitos são o alvo wasm32 e o Node.

**Critérios de aceite:**

- Os 10 casos ficam iguais nas três colunas.
- Os 8 valores atuais não mudam.
- Os gates `tipos`, `lint`, `testes` e `build` passam verdes.
- O gate `determinismo` é visto **vermelho por uma falha real** antes do verde.
  - Para isso, troco por um momento uma função de `math::det` pela da `std`, que usa a glibc. É exatamente a regressão que a F3 corrigiu.
  - O nativo tem de divergir e o wasm não.
  - Depois desfaço a troca e registro tudo.

**Proporcionalidade:** pediram uma prova entre alvos. Proponho um crate pequeno (cerca de 40 linhas) e um script de cerca de 80 linhas, sem dependência nova. O binário nativo está aí para o gate comparar os dois alvos por conta própria, sem depender de outro gate.

**Alternativas consideradas:**

| Alternativa | Por que não |
|---|---|
| `wasm-bindgen-test` com o runner (já instalado) | Põe uma dependência nova no núcleo. A versão do runner tem de casar exatamente com a do lock. O teste roda sem threads, cerca de 5 min. |
| Alvo `wasm32-wasip1` com `wasmtime` | Exige instalar alvo e runtime novos. E não usa o motor V8, que é o da web do E9. |
| Comparar só os 6 números sorteados | Prova fraca: os alvos podem divergir no estado e coincidir nos números por acaso. |

**Riscos:**

- O gate leva cerca de 1,5 a 2 min.
- O E9 provavelmente vai querer `wasm-bindgen` para a API da web. Isso fica para lá; o contrato `referencia::CASOS` continua valendo.

**Decisões aplicáveis:**

- DIR-ADR-008-01: o código novo do núcleo não usa thread nem arquivo. As threads ficam no binário do crate `determinismo`.
- DIR-ADR-008-02: o código novo não usa nenhuma transcendental.

**Avaliação:**

- Tamanho M: 7 arquivos de código pequenos e 4 de documentação.
- Complexidade alta, com a validação discriminatória como dimensão dominante, como previa o plano do E1.
- Perfil avançado, effort alto.

**Validação manual (consultiva):** rodar `node ferramentas/determinismo/comparar_alvos.mjs` e ver a tabela.

<!-- mentor:plano:fim -->


## Decisoes tomadas

- **Tipo TEST, não REF:** o plano apresentado chamava a tarefa de TASK-REF-006; a fatia é de verificação, e o mentor tem o tipo TEST.
- **O teste dos digests foi para `referencia.rs`**, e não ficou em `globe.rs` como dizia o plano: os valores, o histórico deles e o teste ficam juntos, e o `globe.rs` (mais de 2.600 linhas) encolhe. O nome passou a `digests_dos_sorteios_de_referencia`, porque agora são 10.
- **`.cargo/config.toml` (fora do plano, sem mudar comportamento):** o `rpath` do MuJoCo estava em `[build] rustflags`, que vale para todo alvo, e o `rust-lld` do wasm32 recusou `-Wl,-rpath`. O experimento do planejamento não pegou isso porque rodou fora do repositório. A flag passou para `[target.'cfg(target_os = "linux")']`: no nativo, as flags são as mesmas (o `RUNPATH` do `sala_bolas` foi conferido com `readelf`), e no wasm32 não entra nenhuma.
- **`test = false` no crate `determinismo`:** ele não tem testes de unidade (quem o verifica é o gate). Os harnesses vazios imprimiam "running 0 tests", e o executor de gates do mentor marcava o gate `testes` como inválido mesmo com 276 testes verdes nos outros crates.
- **Binário `determinismo_nativo`:** com o mesmo nome da `cdylib`, os dois gerariam `determinismo.wasm` num build do workspace inteiro para wasm32.
- **Paralelismo do script:** metade dos núcleos da máquina (6 aqui), para o gate não tomar a máquina inteira.

## O que nao foi feito, e por que

- **`wasm-bindgen` e API da web:** ficam para o E9; o contrato `referencia::CASOS` continua valendo.
- **Gate obrigatório:** no perfil enxuto, o gate `determinismo` é aconselhado, como o plano aprovou. A regra de rodá-lo em mudança no núcleo está em `rust.md`.
- **Defeito do executor de gates do mentor** (padrão `\b0 tests\b`): contornado no produto e registrado na revisão como observação, para relatório de campo do mentor.

## Testes de descoberta

- **O vermelho real escolheu os casos:** com a `exp` da glibc no lugar da `libm`, só 3 dos 10 casos divergiram no nativo (sementes 4 e 8 e Manaus). As sementes 1 e 2, as únicas do experimento do planejamento, não pegariam essa regressão. É a evidência de que o número de casos importa.
- **Link do wasm32 dentro do repositório:** a falha do `rpath` só aparece no link, e o `cargo check` do gate `tipos` não liga.

## Aprendizados

- No `wasm32-unknown-unknown`, a `exp` da `std` já cai na `libm` do `compiler_builtins`: o wasm32 não divergiu com a troca, só o nativo (glibc). O risco de determinismo está no nativo, e é por isso que o `math::det` existe.
- Flag de linker nativo no `.cargo/config.toml` vai em `[target.'cfg(...)']`, nunca em `[build]`, num projeto que também compila para wasm32.
- Um gate de determinismo precisa de vários casos: uma diferença de último bit numa função só aparece em parte dos sorteios.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Na raiz do projeto: `node ferramentas/determinismo/comparar_alvos.mjs`. Leva cerca de 1,5 min, e a primeira vez compila o núcleo em release para os dois alvos.
2. A tabela deve mostrar os 10 casos com `ok`, e a última linha deve dizer "10 casos iguais na referência, no nativo e no wasm32".
3. Opcional: `cargo run --release -- --sorteio` para conferir que o app continua abrindo (a mudança no `.cargo/config.toml` mantém o `rpath` do MuJoCo).

## Desfecho e Validacao Real

- **Vermelho antes do verde (`testes`):** com os dois casos com clima ainda em 0, `task gate TASK-TEST-002 testes --esperando-vermelho` falhou só em `digests_dos_sorteios_de_referencia`. Os 8 valores antigos vieram iguais, e os novos foram gravados: La Paz `0xe5a1_18d2_ee2d_51d5` e Manaus `0x8999_1b8b_6dcf_f6c6`.
- **Vermelho real (`determinismo`):** com `det::exp` trocada por um momento pela `exp` da `std` (glibc no nativo), o gate falhou: o nativo divergiu nos casos 3, 7 e 9, e o wasm32 ficou igual à referência nos 10. A troca foi desfeita (`git checkout` do `math.rs`, sem diff), e o gate voltou ao verde.
- **Gates na árvore final** (dentro de `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`): `tipos`, `lint`, `testes`, `build` e `determinismo` aprovados. Testes: 111 no núcleo (6 ignorados) e 165 no app (1 ignorado). `determinismo`: 10 casos iguais nas três colunas, em 93 s.
- **App nativo:** o `sala_bolas` continua com `RUNPATH` para `vendor/mujoco-3.17.0/lib` depois da mudança no `.cargo/config.toml`.
- **Validação manual:** consultiva (roteiro acima); a tarefa não muda UI nem física.

### Varredura obrigatória (núcleo §6)

1. Segurança: nada encontrado. O crate e o script não têm dependência nova; o script só roda o `cargo` e o wasm compilado do próprio repositório.
2. Dado pessoal exposto: nada encontrado. Os ambientes dos casos são valores fixos, não leituras de usuário.
3. Performance com impacto de usuário: nada; o gate leva cerca de 1,5 min e não roda no app.
4. Requisito contradito pelo código: nada; a promessa da ADR-008 passa a ser verificada.
5. Gate que existe e não checa nada: o gate `determinismo` foi visto vermelho numa regressão real. Achado inverso no mentor: o executor marcava como inválido um gate `testes` que checava 276 testes (registrado na revisão).

```json mentor:memoria
{
  "resultado": "F5 do E1 feita: referencia::CASOS (8 sorteios sem clima e 2 com clima) com digest do estado final; crate determinismo exporta os casos para o wasm32 e os calcula no nativo; ferramentas/determinismo/comparar_alvos.mjs compara referencia, nativo e wasm32 no Node e e o gate determinismo. Os 10 casos batem; o gate fica vermelho com a exp da glibc no nativo.",
  "aprendizados": [
    "No wasm32-unknown-unknown a exp da std ja cai na libm do compiler_builtins; o risco de determinismo esta no nativo (glibc).",
    "Flag de linker nativo no .cargo/config.toml vai em [target.'cfg(target_os = \"linux\")'], nunca em [build], num projeto que compila para wasm32; o cargo check nao pega, so o link.",
    "Uma diferenca de ultimo bit numa funcao so aparece em parte dos sorteios: com a exp da glibc, 3 de 10 casos divergiram, e as sementes 1 e 2 nao."
  ],
  "limites_conhecidos": [
    "O gate e aconselhado no perfil enxuto; uma tarefa no nucleo pode fechar sem roda-lo.",
    "Prova o V8 do Node; outros motores de navegador (SpiderMonkey, JavaScriptCore) nao foram rodados.",
    "O executor de gates do mentor le 'running 0 tests' como suite vazia; contornado com test = false."
  ]
}
```
