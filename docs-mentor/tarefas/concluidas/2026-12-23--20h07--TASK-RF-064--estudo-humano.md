# TASK-RF-064 · Modo carrinho: a bola começa parada e solta no chão, e R devolve o carrinho e a bola ao início

## Resumo da correcao
Pedido: "não está lançando o espaço. deixe a bola no chão então." O modo herdava do simulador principal a bola armada (`paused: true`) a 2 m de altura, à espera do `Espaço`. No modo carrinho o `Espaço` é o freio de mão, e nada na tela avisava que a bola estava congelada. A causa exata de o `Espaço` não lançar na sessão do usuário não foi reproduzida; a leitura do código não mostrou defeito no modo lançador.

## Plano aprovado
Tudo em `src/carrinho/mod.rs`, só no modo `--carrinho`:

1. Bola no chão: parada no centro da quadra, 4 m à frente do carrinho e já solta.
2. `R` no modo carrinho devolve o carrinho e a bola ao início.
3. Lançador: `Enter` e depois `Espaço` lançam do chão, mirando o gol leste.
4. Rodapé mostra os comandos de lançar e reiniciar, e avisa quando a bola está armada e parada.

Risco baixo: física e outros modos sem mudança, sem dependência nova.

## Aprendizados ou armadilhas
- A bola em repouso adormece no solver; o teste espera 2 s antes de o carrinho bater, para cobrir a bola adormecida.
- `R` do lançador arma e congela a bola. Ao voltar ao carrinho, ela continua congelada e o carrinho passa sem tocá-la; o rodapé agora avisa e `R` a solta.
- No Windows, worktree em caminho longo falha ("Could not reset index file") por causa do limite de 260 caracteres; pasta de nome curto resolve.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Rodar `cargo run --release -- --carrinho` no worktree: a bola aparece no chão, à frente do carrinho.
2. Segurar `W`: o carrinho bate na bola, ela anda, e o rodapé mostra o impacto.
3. `R`: carrinho e bola voltam ao início.
4. `Enter` e `Espaço`: a bola sai do chão na direção do gol leste.

## Desfecho e Validacao Real
- Testes do modo carrinho: 18 aprovados. Com mutação (bola 2 m acima do chão e mira na lateral), os dois testes novos falham.
- `cargo build --release` e `cargo clippy --bin sala_bolas -- -D warnings`: sem erro.
- A janela abriu e ficou 12 s aberta sem erro, com a bola em y = 0,11 m no registro. As teclas foram conferidas depois, pelo usuário.
- `cargo test --workspace`: 306 aprovados, 0 falhas, 8 ignorados. `cargo check --workspace`, `cargo clippy --workspace -- -D warnings` e `cargo build --workspace`: sem erro.
- Não executados: determinismo e a checagem de tipos em wasm32, porque o alvo não está instalado nesta máquina Windows. A mudança não toca `crates/nucleo_bolas`.
- Validação manual do usuário em 23/12/2026: perguntado se a bola anda ao bater com `W` e se `Enter` seguido de `Espaço` lança, respondeu "Funcionou tudo".
