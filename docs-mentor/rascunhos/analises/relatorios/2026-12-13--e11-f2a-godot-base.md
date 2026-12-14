# Relatório SPIKE · E11 F2a · Godot 4.8 base no desktop e no Android

- **Data:** 2026-12-13
- **Tarefa:** `TASK-SPIKE-012` (F2a do épico `TASK-SPIKE-010`, plano
  `docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md`, seções 12 e 13)
- **Código do experimento:** `.mentor-saidas/spikes/e11-engines-nativas/codigo/godot/` (laboratório; o
  núcleo, o app e os assets do produto não mudaram nesta fatia)
- **Resultados versionados:** `benchmark/` (esquema, registrador, índice, legado do E2 e a primeira rodada
  da Godot no Android)
- **Saídas brutas fora do git:** `.mentor-saidas/spikes/e11-engines-nativas/saida/microteste-*.json`
- **Máquinas:** desktop i5-10400F, Radeon RX 6600, 14 GB, Linux; celular Samsung SM-M356B (M35), Exynos
  s5e8835, Mali-G68, Android 16 (API 36), tela 1080 × 2340

---

## 1. Pergunta

A Godot 4.8, só com GDScript, roda a cena do sorteio com a física do núcleo Rust por GDExtension no desktop
e no Android, e grava a rodada num formato único que valha para todas as engines?

## 2. Resposta curta

1. **Sim, nos dois.** A Godot desenha o globo, o estúdio e as 60 bolas com o shader portado, e a física vem
   do núcleo pela GDExtension.
2. **Determinismo no ARM:** a semente 1 terminou no celular com o digest `34fd7be2d5a90bd0`, o mesmo da
   referência no desktop, e os números 20, 7, 23, 4, 14, 2.
3. **O formato único funciona:** o servidor valida cada rodada contra
   `benchmark/esquema/registro.schema.json` e grava em `benchmark/resultados/<engine>/<plataforma>/`. Duas
   recusas reais o comprovaram (seção 5).
4. **O celular fica em 23 FPS na Mínima, preso na GPU** (seção 4). Não é medida oficial: a comparação só
   começa depois do contrato v2 e da Godot igualada ao app Bevy (segundo replanejamento).

## 3. Desktop (Linux, Forward+)

Rodada de conferência do caminho, gravada fora do git (`BENCHMARK_RESULTADOS`), preset Média:
119,1 FPS médios, 1% baixo 65, pior quadro 281 ms (no carregamento das câmeras), GPU 6,1 ms, 220 draw
calls, 220 mil triângulos, pico do processo 680,7 MB, vídeo 786,7 MB. Digest igual ao da referência.

O mantenedor conferiu a imagem contra o Bevy. Com as luzes de área (AreaLight3D) a Godot clareava o tampo
quase preto e apagava a calha de acrílico; a decisão foi tirá-las dos presets de todas as engines.

## 4. Android (M35, renderizador Mobile, preset Mínima)

Rodada `benchmark/resultados/godot/android/2026-12-14T02-35-46Z--minima.json`:

| Medida | Valor |
|---|---|
| FPS médio / mediana do quadro | 23,1 / 49,5 ms |
| 1% e 0,1% baixos | 17,8 / 13,5 |
| Pior quadro | 81,8 ms |
| Mínimo em 5 s | 19,9 |
| Por câmera (FPS médio) | frontal 25,0 · catraca 24,7 · plano aberto 20,8 |
| GPU por quadro | 31,6 ms (pico 54,1) |
| CPU do desenho | 1,3 ms (pico 8,3) |
| Draw calls / triângulos | 130 / 207 mil |
| Física | r 0,437, sem esperas, 1,82 ms por passo, 41,6 passos por quadro |
| Ponte FFI | 34 µs médios, 318 µs no pior |
| Carregamento | engine 1,6 s, modelos 1,9 s, primeiro quadro 2,1 s, física pronta 2,3 s |
| Memória de vídeo | 100,7 MB |

**Leitura:**
- **O gargalo é a GPU:** 31,6 ms de GPU contra 1,3 ms de CPU de desenho, na resolução nativa inteira
  (1080 × 2340, escala 1). A escala de resolução e o escalonador do celular entram no contrato v2.
- **A física não pesa no quadro:** roda na thread dela, sem esperas, e a ponte custa 34 µs por quadro.
- **O APK tem 38 MiB** (a biblioteca da Godot ocupa 67 MiB descompactada) e exporta em 8 s.

## 5. O que o formato único pegou

- **Recusa 1:** `aparelho.ram_gb é null sem motivo em "ausentes"`. No Android, `OS.get_memory_info()` da
  Godot 4.8 devolve -1. A medida passou a tentar o `/proc/meminfo` e, sem ele, grava o motivo.
- **Lacuna aberta no Android:** a RAM, o pico de memória do processo (`/proc/self/status`) e a temperatura
  (`/sys/class/thermal`) não foram lidos no celular, embora o pico funcione no Linux. Hipótese, não
  conferida: o acesso a arquivos da Godot no Android não abre esses caminhos. Sem o pico de memória, a
  comparação de memória no celular fica com a memória de vídeo. Resolver no contrato v2 (TASK-SPIKE-019),
  com um plugin Java pequeno ou outra API da engine.
- **`atualizacao_hz` = 20 no celular:** a tela do M35 é de 120 Hz; a Godot devolve a taxa adaptativa do
  momento. O campo não serve no Android como está.
- **VSync:** no Android a Godot o mantém ligado; a 23 FPS não interfere.

## 6. Microteste do passo de contato

`node microteste/comparar.mjs`, somas iguais bit a bit em todas as linguagens:

| Linguagem | Passos | Tempo (s) | ns por par | × Rust |
|---|---|---|---|---|
| Rust | 100 mil | 0,502 | 2,8 | 1,00 |
| C++ (g++ -O2) | 100 mil | 0,493 | 2,8 | 0,98 |
| C# (.NET 10) | 100 mil | 0,786 | 4,4 | 1,57 |
| GDScript (Godot 4.8) | 5 mil | 1,600 | 180,8 | 112,5 (contra o Rust nos mesmos 5 mil passos) |

O GDScript é cerca de 110 vezes mais lento que o Rust no laço de contato: confirma a decisão de manter a
física no núcleo por ABI C e não portá-la para a linguagem da engine.

## 7. Ambiente do Android

- **NDK r30** (o mais novo da máquina) compilou a extensão para `aarch64-linux-android` (API 26) sem ajuste.
- **JDK:** o plano previa o JDK 25 do Android Studio primeiro, mas o Android Studio não está instalado; usou
  o JDK 17 (Temurin 17.0.21) que veio com a Unity 6.7, posto em `export/android/java_sdk_path` da Godot.
- **SDK:** a Godot 4.8 exige o `build-tools` 36.1.0 (baixado com autorização, 150 MB), a plataforma
  `android-36` e as `cmdline-tools/latest` (copiadas do SDK da Unity, sem download).
- **APK de laboratório:** em modo depuração, assinado com uma chave local (`godot/chave/`, fora do git), com
  permissão de internet. `node godot/preparar.mjs --android --exportar` refaz tudo em cerca de 17 s.

## 8. O que muda para as próximas fatias

- O painel da F2a (só liga e desliga, chaves indisponíveis à mostra) é substituído pelo contrato v2:
  nomes do Bevy, tudo ajustável, só o que a engine tem, presets no conjunto comum.
- Pendências para o contrato v2: memória e temperatura no Android, escala de resolução no celular,
  `atualizacao_hz` confiável, ícone do projeto.
