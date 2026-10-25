# Roteiro de validação manual · TASK-SPIKE-001

## O que este teste representa

O corpo cinza e a perna esquerda verde ficam em uma pose fixa de referência. Somente a **perna direita** é simulada pela engine candidata: coxa laranja, canela azul e pé creme, ligados por juntas e movidos por atuação física enquanto as teclas são pressionadas. O tornozelo tem uma junta passiva em três eixos, com limites e sem comando próprio. Há rigidez/amortecimento passivos para conter torção e retorno lateral, sem preparar o chute. A pose fixa não é animação final do personagem nem prova equilíbrio humano. Na proposta do jogo, corpo e apoio receberão animação natural, enquanto a perna direita e a bola continuarão sob física; modelo, rig e clipes serão definidos na fatia do personagem.

A bola usa o solver próprio do projeto. O contato usa a caixa orientada do pé, a velocidade no ponto de impacto (incluindo rotação) e transfere a reação ao pé. Não existe chute disparado por clipe nem impulso automático na bola.

O tornozelo/junta do pé é passivo: nesta rodada não há comandos para orientar o pé (por exemplo, trivela/chapado ou peito/cavadinha). Essa ausência foi observada e registrada; não foram acrescentados movimentos nesta revisão.

## Executar no VS Code

Abra o terminal integrado na raiz `sala_bolas`, numa sessão gráfica, e execute um candidato por vez. Não há temporizador ou encerramento automático. A velocidade inicial é normal, 1x.

Desde a reconstrução de 25/10/2026, os comandos seguem o padrão do protótipo normal: sem `CARGO_TARGET_DIR`, o build usa a pasta `../bevy/target` declarada em `.cargo/config.toml` (no SSD) e reaproveita o Bevy já compilado pelo produto. A janela abre em 1480×920, como o protótipo, com vsync padrão. Desde a TASK-CHORE-005 o debug otimiza as dependências e roda como o release (~120 FPS); use o comando sem `--release` no dia a dia, porque recompila mais rápido. O comando com `--release` continua disponível; o cabeçalho do JSONL registra o perfil.

### Avian (debug e release)

```bash
cargo run --locked --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- contact
```

```bash
cargo run --locked --release --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- contact
```

### Rapier (debug e release)

```bash
cargo run --locked --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- contact
```

```bash
cargo run --locked --release --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- contact
```

O diagnóstico sem janela troca `contact` por `--diagnostico`. Ele roteiriza as teclas, confere os comportamentos abaixo e imprime o custo de cada passo fixo; não substitui a avaliação visual.

`contact`, `--contact` e `--interactive` abrem agora a mesma cena: a bola começa à frente do pé direito, com espaço entre as superfícies. Esses argumentos continuam aceitos; não geram entrada automática.

Cada execução interativa abre automaticamente um arquivo JSONL exclusivo em `.mentor-saidas/spikes/futebol-controle-focado/saida/telemetria-performance/`. O terminal mostra a linha `[PERF_TELEMETRY] arquivo=...`. Deixe cada candidato rodar por pelo menos 10 segundos para gerar amostras suficientes. O arquivo recebe uma linha por segundo de tempo real e é atualizado durante a execução; fechar a janela não apaga as amostras já gravadas. Isso não sobrescreve os arquivos de física da bola em `telemetry/`.

O cabeçalho registra o perfil `debug`/`release`, versão da engine, cadência/subpassos, sistema, número de threads, resolução e adaptador gráfico. As amostras comparam FPS/tempo de quadro com tempo do bloco física+contato e incluem estado de pausa/câmera lenta, atualizações físicas, contatos e número de entidades. O tempo restante estimado por quadro inclui renderização, driver, compositor e espera de apresentação; não é uma medição exclusiva da GPU.

## Controles

| Tecla | Ação enquanto pressionada |
|---|---|
| `Q` / `E` | Recuar / avançar a coxa direita |
| `W` / `S` | Dobrar / estender o joelho direito |
| `A` / `D` | Abrir lateralmente / retornar a perna |
| `C` | Alternar velocidade normal 1x e câmera lenta ¼, para perna e bola juntas |
| `P` | Pausar / continuar |
| `R` | Restaurar perna e bola, zerar contatos e continuar; mantém a velocidade escolhida |

As setas não controlam mais o tronco. Sem entrada, não há motor preparando o chute. Soltar uma tecla retira sua atuação; a perna continua respondendo à gravidade, inércia, juntas e piso.

## Rodada sugerida

1. Deixe a cena aberta por quanto tempo precisar. O corpo de referência deve permanecer em pé e o teste deve continuar após cinco segundos.
2. Pressione `C` para observar devagar. Pressione `Q` sozinho e veja a coxa laranja recuar; reinicie com `R`. Pressione `W` sozinho e veja a canela azul dobrar em relação à coxa. O HUD mostra qual movimento recebe entrada.
3. Teste `A`/`D`; a abertura deve acontecer para o lado direito do personagem, sem transformar o corpo de referência em um ragdoll.
4. Com `R`, restaure a pose. Experimente `E` e `S` para levar o pé à bola. Observe o contato e o contador; nenhum botão deve lançar a bola antes de o pé alcançá-la.
5. Reinicie, prepare com `Q` e `W`, e depois avance/estecanda com `E` e `S`. Compare o resultado enquanto ajusta a duração de cada entrada. Um chute não é garantido por sequência gravada: a direção deve resultar do estado do pé no encontro com a bola.
6. Alterne `C` novamente para 1x. Pause com `P`, troque a velocidade enquanto pausado e continue. Use `R` em modo lento e confirme que a escolha de velocidade permanece.

Registre se o movimento ficou legível e se o contato aconteceu em cada candidato. O diagnóstico sem janela usa a mesma montagem para verificar invariantes e contato, mas não substitui essa avaliação visual. Capturas/gravações aqui significam registrar a tela do experimento; não são clipes de animação feitos no Blender.

Após a execução, compartilhe os quatro caminhos JSONL mostrados no terminal (Avian e Rapier, debug e release). Para comparar com o protótipo normal, mantenha a janela no tamanho em que abre e deixe cada execução pelo menos 10 segundos rodando em 1x. Não acrescente comandos para o tornozelo ao comparar esta rodada.
