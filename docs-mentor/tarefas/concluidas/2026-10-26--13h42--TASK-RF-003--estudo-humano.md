# TASK-RF-003 · Contato de duas massas entre a bola e o carrinho com objeto fixo à frente

<!-- mentor:plano:inicio -->
## Plano aprovado (Portão 1 · 26/10/2026)

**Pedido:** seguir o épico `TASK-RF-001` pela fatia 2. A bola bate no carrinho (placa fixa à frente e chassi) e nas traves; o carrinho sente a reação e bate nas traves; massa e material ajustáveis no teste; HUD do último impacto. O simulador principal não muda.

**Como funciona.** O contato com o carrinho e com as traves usa o contato contínuo da bola, que desde a TASK-BG-003 soma vários planos no mesmo micro-passo. Os corpos entram nesse laço: velocidade relativa no ponto de contato, a mesma mola e o mesmo retorno com o material do corpo, atrito com a massa tangencial efetiva dos dois corpos, e a força oposta integrada no corpo (força no plano e momento de guinada). Uma única primitiva, a caixa arredondada (caixa orientada varrida por esfera), cobre placa, chassi e traves; a trave é a caixa com dois semieixos zerados (cápsula). Segue a pesquisa 5.1 (`docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Base compartilhada/5.1 - Interações da bola com o corpo humano e a trave.md`): colisores analíticos, reação bilateral e subpassos adaptativos à proximidade.

**Decisões aprovadas.**
1. **Detecção por janela de micro-passos por proximidade.** Quando um corpo está ao alcance da bola no subpasso (distância menos o deslocamento relativo possível no subpasso) ou já em contato, o subpasso inteiro roda em micro-passos de ~20 µs, com gravidade e aerodinâmica constantes no subpasso, e o contato começa com a penetração de um micro-passo. Fora da janela, `step_single_ball` roda como hoje e os corpos avançam em movimento livre. Alternativa recusada: instante exato do toque dentro do laço atual (mexeria no `step_single_ball`).
2. **Placa plana à frente** do carrinho: cerca de 30 × 12 × 1,5 cm, cobrindo a altura do centro da bola. Alternativa recusada: barra redonda.
3. **Traves redondas de 8 cm** (cilindros), com o visual igual ao colisor; a IFAB permite seção redonda. Alternativa recusada: quadradas com cantos arredondados.
4. **Teclas M e N** no modo dirigir: massa 0,75 / 1,5 / 3 / 6 kg; material da placa ABS, borracha, madeira e aço. Os coeficientes bola–objeto não têm medição publicada (pesquisa 5.1): entram como hipóteses rotuladas.

**Acoplamento com o carrinho.** No passo fixo: `step_cart` integra o carrinho (pneus, paredes, traves) → o corpo do carrinho parte da pose do início do passo com a velocidade já integrada → `step_physics_fixed` (4 subpassos com corpos) → se houve contato no passo, o carrinho adota a pose e a velocidade devolvidas (sem dupla integração); sem contato, o estado do carrinho fica o mesmo de antes da fatia → gols.

**O que muda, arquivo por arquivo.**
- `src/physics/body_contact.rs` (novo): caixa arredondada, corpo de contato (pose no plano x, z, yaw; velocidade linear e de guinada; massa e inércia inversas, zero = fixo; material; estado do contato com a bola; registro do último impacto); distância com sinal esfera–caixa, ponto e normal de contato, velocidade do ponto do corpo e teste de alcance no passo.
- `src/physics/solver.rs`: `step_ball_with_bodies` (janela de micro-passos ou `step_single_ball` + movimento livre dos corpos); contato com corpo no laço multi-contato; reação no corpo; bola em repouso acorda quando um corpo a alcança.
- `src/physics/mod.rs`: `pub mod body_contact`.
- `src/main.rs`: `step_physics_fixed` lê um recurso opcional de corpos; sem ele, o caminho é o de hoje.
- `src/carrinho/mod.rs`: recurso de corpos (chassi e placa do carrinho; traves e travessões fixos), ordem dos sistemas, adoção da reação, teclas M e N, HUD do último impacto nos dois modos; sai o aviso de que o carrinho atravessa a bola.
- `src/carrinho/arena.rs`: traves e travessões cilíndricos de 8 cm e a lista de colisores da baliza.
- `src/physics/rc_car.rs`: choque do carrinho com as traves (caixa contra círculo, mesma regra das paredes) e aplicação do estado devolvido pelo contato.
- `README.md`: modo carrinho com contato, teclas M e N e HUD do impacto.
- `docs-mentor/decisoes/2026-10-26--contato-da-bola-com-corpos-rigidos.md` (novo): ADR.

**Critérios de aceite.**
1. Gates declarados passam.
2. Sem corpos nada muda: suíte, caminho no ar (1e-12), varredura de energia da TASK-BG-003 e benchmark com os 10 relatórios iguais.
3. Momento horizontal bola + corpo livre conservado com erro relativo abaixo de 1e-9.
4. Duração do contato cai com a velocidade relativa (2, 5, 10, 20 m/s) entre 4 e 15 ms; corpo mais pesado faz a bola parada sair mais rápida, tendendo ao limite de massa infinita.
5. Placa fixa sem atrito devolve o ângulo de incidência (0 a 60°) em 1°; com atrito, a tangencial cai e a bola ganha giro no sentido certo.
6. Sem ganho de energia cinética bola + corpo em impactos aleatórios (bola parada, rolando, no ar; trave e placa); sem túnel a 35 m/s relativos; bola parada acorda com o carrinho.
7. O carrinho não atravessa as traves; sem contato, o estado do carrinho é o de antes da fatia.
8. Validação manual no modo carrinho, com FPS em torno de 120 no build de desenvolvimento.

**Riscos.** Coeficientes sem medição (hipóteses rotuladas); custo da janela com a bola encostada no carrinho parado; bola sobre o teto do carrinho em movimento (estável, sem promessa de realismo); carrinho plano (a parte vertical da reação vai para o piso, sem capotagem); redes seguem só visuais. Sinal de desvio do épico: se o momento não fechar, ficar instável a 240 Hz ou o FPS cair muito abaixo de 120, paro e apresento opções.

**Proporcionalidade.** Pediram a fatia 2 do épico; proponho um módulo de forma pequeno (uma primitiva), a janela de micro-passos no solver e as ligações no modo carrinho, do tamanho da fatia porque o caminho do simulador principal não muda e a primitiva cobre placa, chassi e traves.

**Decisões aplicáveis:** `bevy-ball-physics.md`, `rust.md`, `bevy.md`, `physics-test-validator.md`, `port-oop-to-bevy-ecs.md` e as ADRs de organização das pesquisas (sem motor geral) e do Bevy 0.20. **Habilidades:** `bevy-ball-physics`, `physics-test-validator`, `port-oop-to-bevy-ecs`, `test-design` e `ui-design`. **Avaliação:** complexidade alta (profundidade de raciocínio no planejamento, validação discriminatória na execução); perfil avançado, esforço alto; esforço G/G; sem dependências novas.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Uma primitiva, a caixa arredondada.** Cobre placa, chassi (rodas incluídas, até o piso) e traves (cápsulas de 8 cm). Os corpos andam no plano do piso (x, z, guinada) e ficam em `ContactBodies`, num `Vec` criado uma vez.
- **Janela de micro-passos com o mesmo laço do contato contínuo.** A mola saiu da closure para `ContactSpring` sem mudar a aritmética, e `integrate_contacts` ganhou a janela opcional. O ramo só de planos ficou idêntico: benchmark byte a byte, caminho no ar a 1e-12 e varreduras da TASK-BG-003.
- **Teste de alcance.** Considera o que a bola e o corpo andam no subpasso, a guinada do corpo e uma folga de 0,1 mm. A aceleração da bola é limitada a 2 g, ou a 5.000 m/s² quando ela está em contato com um plano.
- **Acoplamento com o carrinho.** O corpo parte da pose do início do passo, com a velocidade na direção da guinada do início (é como o `rc_car` integra). Com contato, o carrinho adota pose e velocidade do corpo; sem contato, segue como ele mesmo integrou, e o teste prova que o caminho é o mesmo.
- **Critério da direção × ângulo, com o enunciado corrigido.** O plano dizia "devolve o ângulo de incidência", mas com restituição menor que 1 a bola sai mais rasante. O teste compara a saída com o ângulo previsto pela restituição medida de frente, na mesma velocidade normal (tolerância de 1°). Sem atrito, a velocidade tangencial e o giro não mudam.
- **Critério do túnel, comparado com a parede.** O limite de 0,5 R que eu tinha posto ficava abaixo da compressão real a 35 m/s. O teste agora compara com a parede de concreto na mesma velocidade relativa: a trave deu 6,0 cm, a parede 6,2 cm.
- **Corrigido na revisão, com teste antes da correção.** O corpo só marcava contato no micro-passo do início, e o carrinho perdia a reação dos passos seguintes (0,76 contra 2,66 m/s esperados).
- **Contato a mais de um raio de distância.** Cai sem registrar impacto (reinício do carrinho ou novo lançamento no meio do contato).
- **Modo instantâneo.** O piso que entrou na janela não fica pendurado como contato contínuo depois que ela fecha.

## O que nao foi feito, e por que
- **Redes.** Seguem só visuais: a bola atravessa a rede e para na parede de trás da arena.
- **Coeficientes bola–objeto.** Não foram medidos; ficam como hipóteses rotuladas (pesquisa 5.1).
- **Carrinho plano.** Sem arfagem, rolagem nem capotagem; a parte vertical da reação vai para o piso.
- **Prévia de trajetória do lançador.** Não enxerga o carrinho nem as traves.
- **Bola armada no lançador.** Com o principal pausado (bola armada à espera do Espaço), a bola fica congelada e o carrinho pode passar por ela, como na fatia 1.

## Testes de descoberta
- `carrinho::tests::carrinho_sente_a_reacao_da_bola_em_todo_o_contato`: o passo fixo completo (carrinho, corpo, 4 subpassos da bola, adoção). Pegou o carrinho perdendo a reação depois do primeiro passo do contato.
- `testes_contato_com_corpos::modo_instantaneo_nao_herda_contato_da_janela`: com prova por mutação. Sem a regra, o piso fica pendurado. A primeira versão do teste não discriminava, porque, com a bola descendo, o pouso já limpava o contato.
- `carrinho::arena::tests::colisores_da_baliza_batem_com_a_boca_do_gol`: colisores e obstáculos no mesmo lugar do visual e da detecção de gol.

## Aprendizados
- Um contato de penalidade que dura mais que o passo de quem integra o outro corpo precisa marcar a reação em todo micro-passo, não só no começo.
- Teste de "não muda nada" num caso em que outro caminho já faz o mesmo efeito não discrimina; a prova por mutação mostrou isso duas vezes.
- Limites de teste chutados (0,5 R) precisam de referência física (a parede na mesma velocidade) antes de virar critério.
- Custo da janela no build de desenvolvimento: no pior caso (bola encostada no carrinho parado, janela sempre aberta), 11 ms de CPU por segundo simulado, cerca de 1% de um núcleo.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. `cargo run -- --carrinho`, com a bola de futebol de campo.
2. **Bola parada:** lance a bola com Enter → lançador e espere ela parar (ou deixe-a perto do carrinho). Volte a dirigir e bata nela de frente, de lado e de quina, devagar e rápido. Ela deve sair na direção coerente com o ângulo, o carrinho deve perder velocidade e girar quando a batida é fora do centro, e o rodapé deve mostrar o impacto.
3. **Bola rolando:** bata nela vindo de frente e de lado.
4. **Massa (M):** com 0,75 kg o carrinho perde mais velocidade e a bola sai mais devagar; com 6 kg, o contrário.
5. **Material (N):** a cor da placa muda; a borracha devolve menos e prende mais, o aço desliza mais. São coeficientes hipotéticos.
6. **Lançador:** lance a bola contra o carrinho parado, e contra as traves e o travessão. A bola deve bater e voltar, sem atravessar.
7. **Carrinho nas traves:** dirija contra uma trave; ele deve bater e voltar.
8. **FPS:** fica em torno de 120 no build de desenvolvimento.
9. **Modo principal (`cargo run`):** os lançamentos de sempre se comportam como antes.

## Desfecho e Validacao Real
**Automatizado:**
- Gates de tipos, lint, testes e build aprovados; 72 testes, com as varreduras completas.
- Sem corpos nada muda: caminho no ar, varreduras da TASK-BG-003 e benchmark com os 10 relatórios iguais aos commitados.
- **Momento horizontal:** bola e corpo livre conservados abaixo de 1e-9.
- **Duração do contato:** cai com a velocidade relativa, entre 4 e 15 ms.
- **Massa:** o corpo mais pesado faz a bola sair mais rápida, abaixo do limite de massa infinita.
- **Direção × ângulo:** dentro de 1° do previsto pela restituição de frente.
- **Energia:** varredura de 1.200 cenas aleatórias do carrinho (825 com impacto) sem ganho.
- **Túnel:** não há, a 35 m/s relativos.
- **Bola parada:** acorda quando o carrinho chega.
- **Carrinho:** não atravessa as traves e sente a reação do contato inteiro.
- **Abertura:** os dois modos abriram e rodaram 12 s sem pânico.

Validação manual (mantenedor, 26/10/2026), no modo carrinho:
- **Batidas na bola:** parada e rolando, de frente, de lado e de quina. A direção foi coerente, o carrinho perdeu velocidade e girou, e o rodapé mostrou o impacto.
- **Teclas:** M (massa) e N (material e cor da placa) funcionaram.
- **Lançador e traves:** a bola lançada contra o carrinho parado, as traves e o travessão bateu e voltou, e o carrinho bateu na trave.
- **Desempenho e principal:** FPS em torno de 120, e o modo principal ficou igual.

Revisão de task: 4 observações, descartadas com motivo (coeficientes hipotéticos, contato contínuo na janela mesmo no modo instantâneo, carrinho plano, laço único de contato).

```json mentor:memoria
{
  "resultado": "Modo carrinho com contato de duas massas: a bola bate na placa, no chassi e nas traves pelo contato contínuo do solver, o carrinho sente a reação e bate nas traves; massa e material ajustáveis (M e N) e HUD do último impacto; simulador principal intacto (benchmark byte a byte); validado pelo mantenedor.",
  "aprendizados": [
    "Contato de penalidade que dura mais que o passo de quem integra o outro corpo precisa marcar a reação em todo micro-passo, não só no começo.",
    "Teste de efeito que outro caminho já produz não discrimina; a prova por mutação mostrou isso duas vezes.",
    "Limite de teste chutado precisa de referência física (a parede na mesma velocidade) antes de virar critério.",
    "A janela de micro-passos por proximidade custa no pior caso cerca de 1% de um núcleo no build de desenvolvimento."
  ],
  "limites_conhecidos": [
    "Coeficientes bola–objeto (ABS, borracha, madeira, aço, trave) são hipóteses sem medição.",
    "Carrinho plano: sem arfagem nem capotagem; a reação vertical vai para o piso.",
    "Redes só visuais; a prévia do lançador não enxerga o carrinho; bola armada fica congelada e o carrinho passa por ela."
  ]
}
```
