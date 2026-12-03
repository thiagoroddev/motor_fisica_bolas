# Como Funciona o Sorteio e a Aleatoriedade no Modo Stresa

> **Resumo em uma frase:** neste projeto **não existe nenhum `rand()` escolhendo números sorteados**. O resultado de cada sorteio emerge 100% da **simulação física 3D contínua** (caos determinístico), onde uma diferença inicial de ~1 mm dentro dos tubos de carga produz trajetórias completamente distintas após centenas de colisões.

---

## 1. Princípio Fundamental: Física Real (Caos Determinístico)

Ao contrário de jogos tradicionais que sorteiam 6 números com um gerador aleatório e depois apenas animam bolas falsas até o resultado pré-escolhido, o modo `--sorteio` simula fisicamente todas as **60 bolas** em um globo Stresa real:

- **Integração contínua em `f64`:** passo fixo de **`240 Hz` com `4` subpassos** (`960 Hz` efetivos, com micro-passos adaptativos nas ilhas de contato conforme `DIR-ADR-005-01` e `DIR-ADR-006-01`).
- **Fronteiras analíticas reais (`src/physics/globe.rs`):** câmara esférica/cilíndrica, 10 tubos de carga, travas, roda traseira de 4 pás, agitador frontal de 3 hastes em sentido oposto, furo inferior, catraca rotativa, calha frontal em V, pino-trava retrátil (`Ø 4,34 mm × 17,24 mm`) e caixa coletora zig-zag.
- **Zero escolha artificial:** a bola sorteada é literalmente **a bola física que conseguiu entrar pelo furo inferior e assentar no bolso da catraca** durante a janela de captura.

---

## 2. Máquina de Estados do Ciclo (`src/physics/sorteio.rs`)

O `CicloSorteio` é uma máquina de estados **100% determinística e sem aleatoriedade**. A cada subpasso, ele lê sensores físicos do globo (`Globe::entradas()`) e devolve comandos mecânicos (`Comandos`: travas, rotores, catraca e pino-trava).

```mermaid
flowchart LR
    A["Loading (bolas nos tubos)"] --> B["ReleasingBalls (travas abrem)"]
    B --> C["Mixing (rotação normal)"]
    C --> D["WaitingForAlignment (alinha haste)"]
    D --> E["SlowingForCapture (abre catraca e desacelera)"]
    E --> F["Capturing (captura 1 bola no bolso)"]
    F --> G["ReturningToNormalSpeed (fecha catraca e acelera)"]
    G -->|"menos de 6 bolas"| C
    G -->|"6 bolas sorteadas"| H["Finishing (para rotores e desce última bola)"]
    H --> I["Finished (sorteio concluído)"]
```

### Sensores físicos lidos em `Globe::entradas()` (`src/physics/globe.rs`)
- **`bola_no_bolso`**: detecta qual bola (`0..59`) está fisicamente dentro do bolso da catraca rotativa (`≤ 32 mm` do centro do bolso e abaixo do fundo da câmara).
- **`bola_no_suporte`**: detecta a bola apoiada contra o pino-trava na ponta da calha frontal (onde fica em exposição na `CAM 2` / TV frontal).
- **`comporta_livre`**: garante que o pino-trava só suba novamente depois que a bola atravessou completamente para a caixa zig-zag.
- **`bolas_paradas_na_bandeja`**: conta quantas bolas já repousam na bandeja coletora ao fim do ciclo.

> A comporta do pino-trava corre em paralelo ao ciclo principal: enquanto a bola recém-sorteada é exibida na calha e desce para a caixa zig-zag, o globo já pode retomar a mistura para a próxima bola.

---

## 3. Como Nasce a Aleatoriedade (Efeito Borboleta)

Se todos os globos têm exatamente a mesma geometria, o mesmo peso das bolas e a mesma velocidade dos rotores, **por que os resultados mudam?**

A resposta está em `posicoes_nos_tubos()` (`src/physics/globe.rs`):

1. No instante `t = 0`, as 60 bolas são carregadas nos 10 tubos superiores (6 bolas por tubo, agrupadas pelo dígito final `0..9`).
2. Cada globo recebe uma **`semente: u64`**, que alimenta um gerador determinístico **Xorshift64** (`Gerador`).
3. Esse gerador aplica apenas um **micro-deslocamento horizontal `(dx, dz)` de até ~1,05 mm** (`±0,7 × folga`, com `folga` limitada a `1,5 mm`) na posição inicial de cada bola dentro da folga do seu tubo:
   ```text
   folga = clamp(raio_interno_tubo - raio_bola - 0,5 mm, 0,0, 1,5 mm)
   dx, dz ∈ [-0,7 * folga, +0,7 * folga]
   ```
4. Ao abrir as travas (`ReleasingBalls`), as 60 bolas caem juntas na câmara e começam a colidir com as pás, hastes e entre si. Como um sistema de 60 corpos rígidos em rotação é **fortemente caótico**, uma diferença inicial de ~1 mm amplifica exponencialmente nas primeiras dezenas de colisões: em poucos segundos de mistura, o arranjo interno das bolas diverge completamente e produz uma sequência de 6 bolas totalmente diferente.

---

## 4. Como Cada Globo (G1..G6) e Cada Rodada Geram Sorteios Diferentes

No modo multi-globo (`1` a `6` globos rodando em paralelo via `ComputeTaskPool`), cada instância `InstanciaGlobo` em `src/sorteio/mod.rs` recebe uma **semente exclusiva**, incrementada pelo número primo **`+1009`** em `EstadoSorteio::novo()`, `alocar_semente()` e `reiniciar_todos_globos()`:

| Globo / Evento | Semente inicial (padrão atual) | Observação |
|---|---:|---|
| **G1** | `2026` | 1º globo criado na abertura |
| **G2** | `3035` | `2026 + 1009` |
| **G3** | `4044` | `3035 + 1009` |
| **G4** | `5053` | `4044 + 1009` |
| **G5** | `6062` | `5053 + 1009` |
| **G6** | `7071` | `6062 + 1009` |
| **Reinício (`[R]`) ou novo disparo após `6/6`** | `proxima_semente += 1009` | Cada novo sorteio recebe uma semente inédita na sessão |

### Auditoria cumulativa de aleatoriedade (`src/sorteio/multi_globo.rs`)
A estrutura `AuditoriaAleatoriedade` acompanha os sorteios em andamento e concluídos na sessão, calculando em tempo real:
- **`divergencia_pct`**: percentual de dezenas distintas entre os globos ativos;
- **`pares_identicos`**: contagem de pares de sorteios concluídos com exatamente as mesmas 6 dezenas (esperado `0`);
- **`cobertura_universo`**: quantas dezenas distintas de `01..60` já apareceram ao longo dos sorteios da sessão.

---

## 5. Estado Atual vs Uso em Produção (Semente Base Fixa)

Em `src/sorteio/mod.rs`, a inicialização atual usa uma semente base fixa:

```rust
let mut estado_inicial = EstadoSorteio::novo(2026, qtd_globos);
```

### Efeito prático disso hoje
- **Dentro da mesma execução:** `G1..G6` e cada novo sorteio iniciado com `[R]` ou `[ESPAÇO]` (após `6/6`) geram **sorteios completamente diferentes entre si**.
- **Entre execuções diferentes (fechar e abrir o app de novo):** como toda a simulação é determinística em `f64` e a semente volta para `2026`, o 1º sorteio de `G1` **repetirá exatamente as mesmas 6 bolas na mesma ordem** sempre que o aplicativo for reaberto.

### Por que foi feito assim e como evoluir quando desejar
- **Motivo atual:** reprodutibilidade exata para calibração física, comparação A/B e regressão automatizada nos testes (`cargo test`).
- **Evolução recomendada para uso livre/jogo:** gerar `semente_base` na abertura a partir da entropia/relógio do sistema operacional (`SystemTime` + mistura de bits) e expor uma flag opcional `--semente <N>` para quando for necessário reproduzir exatamente um sorteio específico.
