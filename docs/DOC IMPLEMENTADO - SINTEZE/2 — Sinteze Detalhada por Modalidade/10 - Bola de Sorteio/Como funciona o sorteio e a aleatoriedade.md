# Como Funciona o Sorteio e a Aleatoriedade no Modo Stresa

> **Resumo em uma frase:** neste projeto **não existe nenhum `rand()` escolhendo números sorteados**. O resultado de cada sorteio emerge 100% da **simulação física 3D contínua** (caos determinístico), onde uma diferença inicial de ~1 mm dentro dos tubos de carga produz trajetórias completamente distintas após centenas de colisões.

---

## 1. Princípio Fundamental: Física Real (Caos Determinístico)

Ao contrário de jogos tradicionais que sorteiam 6 números com um gerador aleatório e depois apenas animam bolas falsas até o resultado pré-escolhido, o modo `--sorteio` simula fisicamente todas as **60 bolas** em um globo Stresa real:

- **Integração contínua em `f64`:** passo fixo de **`240 Hz` com `4` subpassos** (`960 Hz` efetivos, com micro-passos adaptativos nas ilhas de contato conforme `DIR-ADR-005-01` e `DIR-ADR-006-01`). O subpasso é exatamente 1/960 s (`GlobeConfig::passo_s`), o mesmo no app, no núcleo e na web; o intervalo do relógio do Bevy só marca quando cada tick roda (`TASK-BG-010`).
- **Fronteiras analíticas reais (`crates/nucleo_bolas/src/globe.rs`):** câmara esférica/cilíndrica, 10 tubos de carga, travas, roda traseira de 4 pás, agitador frontal de 3 hastes em sentido oposto, furo inferior, catraca rotativa, calha frontal em V, pino-trava retrátil (`Ø 4,34 mm × 25,24 mm`, topo 22,5 mm acima da base da bola, `TASK-BG-004`) e caixa coletora zig-zag.
- **Zero escolha artificial:** a bola sorteada é literalmente **a bola física que conseguiu entrar pelo furo inferior e assentar no bolso da catraca** durante a janela de captura.

---

## 2. Máquina de Estados do Ciclo (`crates/nucleo_bolas/src/sorteio.rs`)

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

### Sensores físicos lidos em `Globe::entradas()` (`crates/nucleo_bolas/src/globe.rs`)
- **`bola_no_bolso`**: detecta qual bola (`0..59`) está fisicamente dentro do bolso da catraca rotativa (`≤ 32 mm` do centro do bolso e abaixo do fundo da câmara).
- **`bola_no_suporte`**: detecta a bola apoiada contra o pino-trava na ponta da calha frontal (onde fica em exposição na `CAM 2` / TV frontal).
- **`comporta_livre`**: garante que o pino-trava só suba novamente depois que a bola atravessou completamente para a caixa zig-zag.
- **`bolas_paradas_na_bandeja`**: conta quantas bolas já repousam na bandeja coletora ao fim do ciclo.

> A comporta do pino-trava corre em paralelo ao ciclo principal: enquanto a bola recém-sorteada é exibida na calha e desce para a caixa zig-zag, o globo já pode retomar a mistura para a próxima bola.

---

## 3. Como Nasce a Aleatoriedade (Efeito Borboleta)

Se todos os globos têm exatamente a mesma geometria, o mesmo peso das bolas e a mesma velocidade dos rotores, **por que os resultados mudam?**

A resposta está em `posicoes_nos_tubos()` (`crates/nucleo_bolas/src/globe.rs`):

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

No modo multi-globo (`1` a `6` globos rodando em paralelo via `ComputeTaskPool`), cada instância `InstanciaGlobo` em `src/sorteio/mod.rs` recebe uma **semente exclusiva** gerada por `EstadoSorteio::alocar_semente(globo_idx)` sempre que um globo é criado, reiniciado (`[R]`), disparado de novo após `6/6` ou renovado enquanto ainda está em `Loading` (chegada do clima real da cidade).

Desde a `TASK-RF-045`, a semente vem de `gerar_semente_criptografica()` (`src/sorteio/entropia.rs`), que coleta da plataforma os bytes do sistema e o horário e chama `semente::misturar` (`crates/nucleo_bolas/src/semente.rs`, desde a `TASK-REF-005`), que mistura com **`BLAKE3`**:

| Insumo | Origem | Por que entra |
|---|---|---|
| 256 bits do CSPRNG do sistema operacional | `getrandom` | Imprevisibilidade real, inclusive 100% offline |
| Instante atual em nanossegundos + índice do globo + contador da sessão | relógio do SO e `EstadoSorteio` | Garante sementes distintas entre globos e entre sorteios seguidos |
| País, UF e cidade do estúdio | `assets/sorteio/localidades_base.json` | Liga o sorteio à localidade escolhida |
| Latitude, longitude, altitude, temperatura, pressão de superfície, umidade, `PM2.5`, `PM10` e poeira | Open-Meteo ao vivo (ou o clima salvo da cidade) | Dados reais do ambiente da cidade |

Os 8 primeiros bytes do digest viram a `semente: u64` (nunca zero) e os 12 primeiros caracteres hexadecimais aparecem no cartão `[I]` para auditoria. A mistura é a função pura `semente::misturar`, igual em todo alvo e testada no núcleo (`mistura_igual_a_de_antes_para_insumos_fixos`, `misturar_e_deterministica_e_sensivel_aos_insumos`); `derivar_semente_de_insumos()` (`entropia.rs`) só passa a `Localidade` do app para os insumos.

**Sementes fixas para depuração:** `--semente <u64>` desliga o misturador e volta ao esquema antigo (`S`, `S + 1009`, ...): cada globo montado pega a próxima da sequência. Não é replay: a cidade é sorteada, o clima vem ao vivo e cada chegada do clima com o globo nos tubos o remonta com a próxima semente, então o 1º sorteio usa `S + 1009·k`, com `k` igual ao número de remontagens antes da largada. Para refazer um sorteio, use o registro e o `--reproduzir` (seção 6).

### Auditoria cumulativa de aleatoriedade (`src/sorteio/multi_globo.rs`)
A estrutura `AuditoriaAleatoriedade` acompanha os sorteios em andamento e concluídos na sessão, calculando em tempo real:
- **`divergencia_pct`**: percentual de dezenas distintas entre os globos ativos;
- **`pares_identicos`**: contagem de pares de sorteios concluídos com exatamente as mesmas 6 dezenas (esperado `0`);
- **`cobertura_universo`**: quantas dezenas distintas de `01..60` já apareceram ao longo dos sorteios da sessão.

---

## 5. Localidade do Estúdio e Física Ambiental (`TASK-RF-045`)

### Abertura e troca de cidade
- Ao abrir o `--sorteio`, o app **sorteia uma cidade brasileira** do catálogo embutido (27 UFs) usando `getrandom`, sem esperar a internet.
- Uma thread separada consulta o Open-Meteo (timeout de 3 s, cache de 10 min). Até a resposta chegar, ou se não houver rede, vale o **clima salvo** da cidade (`TASK-RF-048`): médias reais de 2024 gravadas no catálogo `assets/sorteio/localidades_base.json` por `ferramentas/clima/gerar_clima_salvo.py` (temperatura, umidade e pressão da reanálise ERA5; PM2.5, PM10 e poeira do modelo CAMS, ambos via Open-Meteo).
- Cidade achada pela busca e fora do catálogo não tem clima salvo: vale o **padrão do motor** (21 °C, 55% de umidade, ar limpo e pressão pela altitude na fórmula ISA).
- A pílula do topo mostra temperatura, umidade e pressão; o painel `[L]` mostra o bloco **Local atual** com clima, ar, posição e o efeito na física (gravidade, densidade do ar, quique e atrito).
- A pílula do topo traz um selo de origem: verde `Online (15:00 - 05/12/26)` com a hora da leitura no horário da cidade, cinza `offline (2024)` com o período do clima salvo (ou `offline (padrão)`), âmbar `consultando...`; o cartão `[I]` mostra a origem por extenso.
- Se só a consulta de qualidade do ar falhar, o clima vem ao vivo e a poeira fica com a do clima salvo; o selo fica cinza, `Online parcial (hora)`.
- **Espera pelo clima (`TASK-RF-049`):** `Espaço` (ou `1..6`) apertado enquanto a consulta corre não solta as bolas; o placar mostra "AGUARDANDO CLIMA · Consultando o clima de <cidade>". As bolas saem quando o clima chega ou depois de 5 s; nesse caso, com o clima salvo e o selo cinza.
- **Nada muda durante o sorteio:** do início até a última bola, cidade e clima ficam como estavam. Resposta de clima que chega no meio do sorteio espera o fim e vale para o próximo. Escolher outro local no painel `[L]` ou apertar `Shift+L` durante o sorteio mostra o aviso "Sorteio em andamento" com o botão **Encerrar sorteio e trocar**, que reinicia os globos e aplica a cidade.
- A pílula `Local [L]` na barra superior mostra a cidade e a temperatura. Clicar nela ou apertar `[L]` abre o painel **Local do estúdio** (`src/sorteio/painel_local.rs`, `TASK-RF-046`):
  - **Busca pelo nome** na geocodificação do Open-Meteo (a mesma base que fornece o clima), em **Brasil** (padrão) ou **Mundo**. Só entram lugares habitados (`feature_code` `PPL*`), os mais populosos primeiro, no máximo 8; distritos mostram o município (ex.: Monte Verde · Camanducaia · MG). A busca dispara com 2 letras ou mais, depois de 0,4 s sem digitar.
  - **Lista offline** País → Estado → Cidade com o catálogo embutido, para quando não há internet.
  - **Sortear cidade brasileira**, também por `[Shift+L]`.
  - Enquanto o campo de busca tem o foco, os atalhos do jogo e a câmera por teclado ficam desligados; `Esc` fecha o painel.

### O que muda na física da bola (`crates/nucleo_bolas/src/ambiente.rs`)
No modo padrão `Ambiente Real`, o globo recebe:

| Variável | Efeito no solver |
|---|---|
| Latitude + altitude | Gravidade `g(φ, h)` (WGS84 Somigliana + ar livre) |
| Pressão, temperatura, umidade | Densidade do ar úmido (Magnus-Tetens) e viscosidade (Sutherland) |
| Temperatura | Multiplicador do coeficiente de restituição da borracha, limitado a `0,92..1,06` |
| Umidade + poeira (`PM10`/`dust`) | Multiplicador do atrito bola–acrílico e bola–bola, limitado a `±5%` |

Ficaram de fora por decisão do mantenedor: vento externo, vento solar e sismos. Os modos `Estúdio Climatizado` (só gravidade e ar a 21 °C) e `Padrão ISA` existem no código; a escolha pela interface é a Fatia 3 do épico.

### Efeito prático
- **Dentro da mesma execução:** cada globo e cada novo sorteio recebem semente inédita.
- **Entre execuções:** o 1º sorteio **não se repete mais** ao reabrir o app, porque a semente nasce do CSPRNG do SO.
- **Reprodutibilidade para testes:** os testes (`cargo test`) continuam usando `Globe::novo_sorteio` com semente fixa, bit a bit idêntico ao comportamento anterior.
- **Refazer um sorteio:** só pelo modo Reproduzir (seção 6). Fora dele nada fica fixo, de propósito.

---

## 6. Registro de cada sorteio e modo Reproduzir (`TASK-BG-008`, `TASK-BG-009`)

### A regra da largada (`congelar_carga_ate_o_inicio`)
As bolas nos tubos nunca ficam paradas bit a bit, e no globo caótico um subpasso de diferença muda o sorteio. Por isso, depois da espera inicial de 1 s, o globo **espera parado nos tubos até o Espaço**: física, ciclo e relógios param, e a largada sai do mesmo estado em qualquer instante. O instante do Espaço deixa de mudar o resultado. A regra fica no bloco `ciclo` de `assets/sorteio/globo_stresa.json`, ligada (`true`). Com `false`, as bolas continuam se mexendo nos tubos e o resultado depende do subpasso em que o Espaço chega. O JSON vai embutido no binário, então trocar o valor exige recompilar.

### O registro
A cada sorteio fora do modo Reproduzir, o app grava um JSON pequeno (alguns KB por rodada) em `telemetry/sorteios/`, fora do git, em `src/sorteio/registro.rs`:
- **na largada**, quando o globo sai dos tubos e as entradas já não mudam, para o registro sobreviver a um fechamento no meio do sorteio;
- **no fim**, com os números.

Cada rodada vira um arquivo `sorteio-<unix ms>-<processo>-<n>.json`, e o mais recente é copiado para `telemetry/sorteios/ultimo.json`. Um globo que sai dos tubos entra na rodada aberta se ela ainda não tem esse globo e tem a mesma física (passo, regra, ambiente e modo); senão abre outra. Com o Espaço, todos os globos caem na mesma rodada; um globo disparado de novo com `1..6` abre outra. A pasta não tem limpeza automática.

| Campo | Conteúdo |
|---|---|
| `formato` | `1`; registro de formato desconhecido é recusado |
| `config_id` | FNV-1a 64 do `globo_stresa.json` embutido; registro de outra configuração é avisado |
| `app_versao` | versão do app (informativo) |
| `passo` | subpasso usado e subpassos por tick (1/960 s desde a `TASK-BG-010`; registros anteriores guardam o passo antigo e reproduzem com ele) |
| `congelar_carga_ate_o_inicio` | a regra da largada naquela execução |
| `localidade`, `leitura` | cidade e de onde veio o clima (origem e hora da leitura), para o selo |
| `ambiente` | os 9 valores do `AmbienteLocal` que entram na física |
| `modo_fisica` | modo de acoplamento ambiental |
| `globos[]` | por globo: índice, semente, hash curto da semente (o do `[I]`), tick do início e resultado (nulo se o sorteio foi interrompido) |

**Bits, não decimal.** Cada `f64` vai como `{"bits": "<16 dígitos hex>", "valor": <decimal>}`. Os bits são o valor canônico, que qualquer linguagem reconstrói exatamente; o decimal é só para leitura, porque o `serde_json` do projeto pode errar o último bit ao ler decimal e um bit muda o sorteio. A semente vai em texto decimal, para um verificador em JavaScript não perder precisão.

**Tick do início.** É o tick do passo fixo, contado desde a montagem do globo, em que o início foi pedido. A reprodução só o usa com a regra da largada desligada: aí o globo nunca fica parado nos tubos, e o tick marca o mesmo ponto da física.

**Rpm padrão.** A rpm não muda, nem antes nem durante o sorteio: os rotores giram sempre na rpm do `globo_stresa.json` (57 rpm nos dois, e os 27 rpm da fase lenta), e não há tecla para mudá-la. O registro não grava rpm, porque o `config_id` já confere o arquivo. Mudar a rpm durante o sorteio, para ver a física mudar o resultado, fica para o modo sandbox, que ainda não existe; mesmo lá, reproduzir não deixa mudar nada.

### O modo Reproduzir
```bash
cargo run --release -- --sorteio --reproduzir                     # o último registro
cargo run --release -- --sorteio --reproduzir telemetry/sorteios/<arquivo>.json
```
- Monta o estúdio com o registro: cidade, ambiente pelos bits, modo de física, passo, regra da largada, os globos gravados com as suas sementes, na rpm padrão. Não consulta o Open-Meteo, não sorteia cidade nem semente. `--semente` e `--globos` não valem aqui.
- Trava as entradas: `[Q]`/`[E]` e os botões de globo, `[L]`, `Shift+L` e a pílula do local não fazem nada.
- O selo do topo, roxo, mostra `Reproduzindo · <selo do sorteio original>` (ex.: `Reproduzindo · Online (15:00 - 05/12/26)`).
- **Largada:** com a regra ligada, o Espaço vale a qualquer momento; com a regra desligada, o app solta as bolas sozinho no tick gravado e ignora o Espaço.
- **Conferência:** quando cada globo termina, o app compara os números com o registro. O terminal escreve "Reprodução confere" ou "Reprodução diverge (esperado …, saiu …)", e a seção REPRODUÇÃO do cartão `[I]` mostra o arquivo e a situação, uma informação por linha.
- `[R]`, ou o Espaço depois do fim, refaz a mesma reprodução, com as mesmas sementes. A reprodução não grava registro novo.
- Registro ilegível ou de formato desconhecido encerra o app com a mensagem; `config_id` diferente só avisa.

**Limite honesto.** Uma mudança no código da física (como a troca para a `libm` na `TASK-REF-004`) muda o sorteio sem mudar a configuração, e nada barato detecta isso antes de rodar. Por isso a reprodução confere o resultado no fim: se os números baterem, está provada; se divergirem, o registro é de outra versão da física ou da configuração. Registros gravados antes da `TASK-BG-010` guardam o passo antigo do app (`1/240 s ÷ 4`, arredondado pelo `Duration`) e reproduzem com ele, só no app; os gravados depois usam o subpasso do núcleo (`1/960 s`), o mesmo que o gate `determinismo` prova igual no x86_64 e no wasm32.
