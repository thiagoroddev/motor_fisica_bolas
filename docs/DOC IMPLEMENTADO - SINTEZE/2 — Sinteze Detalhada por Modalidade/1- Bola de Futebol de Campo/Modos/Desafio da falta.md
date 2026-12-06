# Modo desafio da falta (`--desafio`)

> **Bola de origem:** futebol de campo (`CANONICAL_FOOTBALL`) · **Código:** `src/desafio/` ·
> **Tarefas:** TASK-RF-022

```bash
cargo run -- --desafio
```

Um desafio só: cobrar a falta **por fora da barreira e acertar o ângulo**, com a bola de futebol de campo e a física do solver. A bola fica a 20 m do gol oficial (7,32 × 2,44 m), encostada na meia-lua; a barreira são quatro bonecos de treino a 9,15 m, cobrindo a trave de perto; o alvo é o quadro aceso de 1,0 × 0,9 m no ângulo dessa trave. Sem efeito não há solução: quem passa pela ponta da barreira sem curva sai longe do ângulo. O modo fica em `src/desafio/`.

| Tecla | Ação |
| :--- | :--- |
| **`←` / `→`** | Direção da cobrança (até 25° para cada lado) |
| **`↑` / `↓`** | Altura (2° a 35°) |
| **`W` / `S`** | Força (65 a 115 km/h) |
| **`A` / `D`** | Efeito: curva para a esquerda / direita (até 800 rpm) |
| **`Shift`** | Ajuste fino; o toque curto já anda devagar e a tecla segurada acelera |
| **`ESPAÇO`** | Chutar; depois do chute, voltar à mira |
| **`R`** | Repetir a cobrança sem esperar o resultado |
| **`C`** | Trocar a câmera: atrás da bola / atrás do gol |
| **`P`** | Pausar / continuar o voo |

**Como se joga.** A linha amarela mostra só os primeiros 6 m do voo e some antes da barreira; o resto se aprende chutando. Cada cobrança deixa um rastro (as três últimas ficam na tela, com a marca de onde a bola cruzou a barreira e a linha do gol) e a faixa de resultado diz o desfecho, o erro em metros em relação ao ângulo e os números do chute: saída, giro, curva lateral, folga na barreira e velocidade na linha. Desfechos: no ângulo por fora (o objetivo), no ângulo por cima da barreira, gol fora do ângulo, trave, barreira e fora. Estrelas pelo número de cobranças até cumprir o objetivo: 3 até a terceira, 2 até a sexta, 1 depois. Nada é gravado em disco.

**Física.** A cobrança é um lançamento direto (`BallLaunchConfig` em `DirectLaunch`): direção, altura, velocidade e giro lateral iniciais; daí em diante o voo é o do solver, com arrasto, Magnus e esteira. Traves, travessão e bonecos são corpos fixos no contato contínuo (`step_ball_with_bodies`). A rede é um corpo leve que a bola arrasta, segurado por mola e amortecedor, com um bolso que fecha em volta da bola: num painel fixo a bola devolveria cerca de 30% da velocidade por conta própria. Massa, rigidez e amortecimento da rede e o material dela **não têm medição publicada** e são hipóteses a calibrar (`src/desafio/campo.rs`). A regra, a prévia e os testes usam o mesmo passo fixo de 1/240 s (`src/desafio/regras.rs`), por isso a prévia coincide com o voo.
