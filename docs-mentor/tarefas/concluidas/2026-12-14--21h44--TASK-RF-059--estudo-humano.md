# TASK-RF-059 · Chão do estúdio num nível só (Y = 0, sem os degraus e sem relevo), com os LEDs do palco no mesmo contorno, embutidos rente ao chão, pelo gerador ferramentas/blender/gerar_estudio_tv.py; o estúdio mantém o tamanho

## Plano aprovado (Portão 1, 14/12/2026)

**Pedido, nas palavras do mantenedor:** "chão sem degraus, mantendo as luzes do chão onde já estão
como um palco com leds no chão pq isso existe de fato (sem relevos)"; "apenas aumente pra 7 em linha
reta, e o chão nivelado". O estúdio mantém o tamanho; o estúdio maior foi para a TASK-RF-061.

### Como é hoje

- Piso da sala em Y = −0,20, 20 cm abaixo das mesas.
- Palco "estádio" de 2 degraus: o de cima com topo em Y = 0 sob as mesas, o de baixo até −0,09.
- 6 laços em tubo em volta deles: 4 de LED (quente e ciano) e 2 de metal champanhe.

### O que muda

`ferramentas/blender/gerar_estudio_tv.py` (o gerador único do estúdio):

1. **Piso:** sobe para Y = 0, rente às mesas.
2. **Fim dos degraus:** os dois degraus viram áreas lisas no nível do chão, sem altura, com as cores
   do palco de hoje (o miolo claro e a faixa em volta). Os nomes `podio_superior` e `podio_base`
   ficam, para o painel [G] continuar aplicando os materiais do palco sem mudar o código do jogo.
3. **Laços viram fitas planas:** os 6 laços deixam de ser tubos e viram fitas lisas no chão, no mesmo
   contorno, com o mesmo material e os mesmos nomes (função nova `fita_estadio`). Ficam 1 a 2 mm
   acima do piso, só para não piscarem contra ele.
4. **Sobem 20 cm com o piso:** a parede, o rodapé de LED, as colunas e as 6 luminárias de chão, que
   usam a altura do piso.
5. **Ficam onde estão:** os 3 arcos (a base continua em −0,20, debaixo do chão, para o topo não subir
   e encostar no forro), o telão e o teto.
6. **Regerar o `.glb`:** Blender sem interface gera de novo `assets/sorteio/estudio_tv.glb`. O HDR de
   iluminação não usa as medidas da sala e não é regerado.

**Teste em `src/sorteio/multi_globo.rs`:** o `palco_do_estudio_comporta_7_mesas` continua conferindo
a largura do palco e passa a conferir que ele é plano (menos de 5 mm de altura) e que o topo do piso
está em Y = 0.

**Documentação:** a descrição no topo do gerador e a linha "Palco" na ficha `Globo de sorteio.md`.

### Critérios de aceite

- Palco com no máximo 5 mm de altura, piso em Y = 0 e as 7 mesas cabendo na largura (teste).
- Na imagem, as mesas apoiadas no chão, sem degrau, e as fitas de LED acesas no mesmo contorno
  (validação manual).
- Todos os gates passam.

### Avaliação

- **Tamanho:** P para o humano, P/M para a IA. **Complexidade:** baixa a moderada; a parte mais
  difícil é a validação, porque o reflexo das fitas no piso só se confere à vista.
- **Riscos:** fitas piscando contra o piso (resolvido com 1 a 2 mm); sala 20 cm mais baixa por dentro,
  com o forro em 4,10 m, que não deve aparecer na imagem.
- **Decisões aplicáveis:** gerador único (mudança visual no script e regerar o `.glb`); ADR-011 não é
  afetada.
- **Proporcionalidade:** pediram tirar os degraus; muda só o gerador e uma checagem no teste que já
  existe. A única peça nova é a função de fita plana, do tamanho do pedido.

## Decisoes tomadas
- **Piso em Y = 0 e camadas por milímetro:** frisos do piso (anéis e raios metálicos) a +1 mm, a faixa
  do palco a +2 mm, o miolo a +3 mm e as fitas do palco a +4 mm. Antes, os anéis e os raios ficavam
  escondidos sob os degraus; no plano, apareceriam por cima do palco, então ficam por baixo dele.
- **Anéis concêntricos do piso também viraram fitas planas** (eram tubos de 8 mm): o pedido era chão
  sem relevo.
- **Fitas no lugar dos laços:** as que ficavam na parede do degrau (`podio_led_quente`,
  `podio_base_led_ciano`) foram 2 cm para fora, para não se sobrepor à fita de metal do mesmo contorno.
- **Arcos com a base em −0,20** (`Y_BASE_ARCOS`): a parte de baixo fica sob o chão e o topo não sobe.
- **Funções novas no gerador:** `area_estadio` e `fita_estadio` (com `_objeto_plano` para as normais
  para cima); `degrau_estadio` e `laco_estadio` saíram, sem uso. `contorno_estadio` ganhou o centro,
  para servir aos anéis do piso.

## O que nao foi feito, e por que
- Estúdio maior e limites da câmera pelo tamanho do estúdio: TASK-RF-061.
- O HDR de iluminação (`estudio_tv_ibl.hdr`) não foi regerado: não usa as medidas da sala.

## Testes de descoberta
- O teste `palco_do_estudio_comporta_7_mesas` passou a conferir o palco plano (no máximo 5 mm, nas
  áreas e nas fitas de fora) e o topo do piso em Y = 0; com o `.glb` antigo, o degrau de cima ia de
  −0,09 a 0 e o teste falharia.

## Aprendizados
- Decoração que antes ficava escondida sob um volume aparece quando o volume vira plano: conferir
  todo objeto no nível do chão ao mexer no palco.
- A captura do `--sorteio` precisa de uns 20 s para a câmera chegar ao enquadramento final; com 12 s
  ela ainda está no caminho.

## Roteiro Sugerido de Validacao Manual (Usuario)
Pronto para testar: o chão nivelado com o palco e as fitas embutidos.

1. `cargo run --release --manifest-path <worktree>/Cargo.toml -- --sorteio --globos 7`: as mesas
   apoiadas no chão, sem degrau; as fitas dourada e ciano em volta do palco, rentes ao piso.
2. No painel [G], trocar o Modo Estúdio entre escuro e claro: o palco (miolo e faixa) se distingue do
   piso, sem piscar.
3. Girar a câmera (botão direito) bem rente ao chão: as fitas não piscam nem atravessam o piso.
4. Com 1 globo (`--globos 1`): a mesa no centro do palco plano.

## Desfecho e Validacao Real
- **Gerador:** Blender sem interface, 156 objetos, 12142 faces, 1,1 MB.
- **Capturas** em `.mentor-saidas/rf-059/`: `palco-plano-7-globos.png` (20 s, com o sorteio rodando) e
  `palco-plano-1-globo.png`. As 7 mesas no chão plano, no mesmo enquadramento da TASK-RF-060; as fitas
  de LED acesas no contorno do palco, sem relevo; nenhum friso do piso por cima do palco.
- **Gates (14/12/2026, `node mentor.mjs task gates TASK-RF-059`):** tipos, lint, testes, build e
  determinismo, todos aprovados; logs em `docs-mentor/.evidencias/logs/TASK-RF-059-*`.
- **Validação manual pelo mantenedor:** pendente; roteiro acima.
