# TASK-RF-004 · Objetos selecionáveis com controles próprios à frente do carrinho

<!-- mentor:plano:inicio -->
## Plano aprovado (Portão 1 · 26/10/2026)

**Pedido:** fatia 3 do épico `TASK-RF-001`. Objetos escolhidos na hora do teste à frente do carrinho, com controles próprios, massa e material. Pedido de origem: um carrinho com objeto de escavadeira de eixos controláveis e um movimento de soco, para ver como o ângulo, o tempo de contato e a velocidade influenciam a direção da bola.

**Decisões aprovadas.**
1. **Atuador cinemático (servo ideal) com trabalho registrado.** Cada junta segue o comando com limite de curso e velocidade máxima e não cede ao impacto; a reação vai para o carrinho, cuja massa (M) é a massa efetiva; o trabalho do atuador (força na bola vezes a velocidade da peça em relação ao carrinho) é integrado e registrado. Alternativa recusada: juntas dinâmicas com motor de força limitada (fica para a fatia da perna).
2. **Os quatro implementos numa tarefa só.** Placa fixa (a da fatia 2, padrão, com o mesmo comportamento), pistão de soco, lâmina com inclinação e ângulo (inclinada vira rampa) e braço de escavadeira (giro, lança, braço e caçamba).
3. **Teclas no modo dirigir.** `Tab` troca o implemento; pistão: `F` soca e `G` troca a velocidade (2, 4, 6, 8 m/s); lâmina: `I/K` inclinação e `J/L` ângulo; escavadeira: `J/L` giro, `I/K` lança, `U/O` braço e `Y/H` caçamba. `M` e `N` seguem trocando massa e material; cada implemento soma a sua massa à do carrinho.
4. **Placa da fatia 2 como implemento padrão.**

**Como funciona.** As peças são formas do corpo do carrinho no contato da fatia 2 (ADR do contato com corpos). As formas ganham rotação e movimento próprio em relação ao carrinho (velocidade linear e angular no referencial dele), que entram na velocidade do ponto de contato e avançam a cada micro-passo. O módulo `src/physics/implements.rs` (sem Bevy) cuida das juntas (rotação ou deslizamento, limites, velocidade máxima), da cinemática direta e do movimento de cada forma. A entrada é capturada no `Update` e consumida no passo fixo: um toque em `F` dispara um soco só (pesquisa 6.2). Ordem do passo fixo: carrinho → implemento → sincroniza o corpo (pose do início do passo, juntas do início e velocidades do passo) → bola → adoção da reação → gols.

**O que muda, arquivo por arquivo.**
- `src/physics/math.rs`: `DQuat::conjugate`.
- `src/physics/body_contact.rs`: rotação da caixa arredondada; movimento próprio das formas na velocidade do ponto; avanço das formas no tempo; trabalho do atuador no contato e no impacto.
- `src/physics/solver.rs`: formas móveis avançando nos micro-passos e no movimento livre; velocidade relativa com a velocidade da forma; trabalho do atuador integrado; alcance considerando a velocidade das formas.
- `src/physics/implements.rs` (novo): juntas, cinemática direta, os quatro implementos com massa e material.
- `src/carrinho/mod.rs`: escolha com `Tab`, entrada capturada, passo do implemento, corpo vindo do implemento, HUD.
- `src/carrinho/implementos.rs` (novo): malhas dos implementos como filhas do carrinho, juntas interpoladas entre passos.
- `README.md`; `docs-mentor/decisoes/2026-10-26--implementos-com-atuadores-cinematicos.md` (ADR nova); `docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md` (decisão atualizada).

**Critérios de aceite.**
1. Gates declarados passam.
2. Regressão: suíte, caminho no ar, varreduras da TASK-BG-003 e da TASK-RF-003 e benchmark com os 10 relatórios iguais; placa como na fatia 2.
3. Forma girada dá a normal certa; juntas respeitam limite e velocidade; formas avançadas pelo solver terminam na pose da cinemática direta do fim do passo (erro abaixo de 1e-5 m).
4. Com peça em movimento, a energia da bola mais a do carrinho menos o trabalho do atuador nunca sobe (varredura aleatória); momento horizontal bola + carrinho livre conservado abaixo de 1e-9.
5. Soco mais rápido lança a bola mais rápido e encurta o contato; trabalho do atuador positivo.
6. Lâmina girada desvia a bola no mesmo sentido; inclinada para trás, com o carrinho andando, levanta a bola.
7. Um toque em `F` dispara um soco só, com zero, um ou dois passos fixos no quadro.
8. Validação manual com FPS em torno de 120.

**Riscos.** Atuador ideal não amortece como um membro; peças móveis podem entrar em paredes e traves (o choque do carrinho usa a carroceria e a frente em repouso); muitas teclas (o HUD mostra só as do implemento); caçamba com várias formas tocando a bola ao mesmo tempo; se a escavadeira atrasar, vira fatia própria.

**Proporcionalidade.** Pediram a fatia 3; proponho um módulo de implementos sem Bevy, um módulo visual e a extensão das formas para girar e se mover, do tamanho da fatia porque contato, reação e telemetria já existem.

**Decisões aplicáveis:** ADR do contato com corpos, `bevy-articulated-mechanics.md` (atualizado), `bevy-ball-physics.md`, `rust.md`, `bevy.md`, `physics-test-validator.md`, ADRs de organização das pesquisas e do Bevy 0.20. **Habilidades:** `bevy-articulated-mechanics`, `bevy-ball-physics`, `physics-test-validator`, `port-oop-to-bevy-ecs`, `test-design`, `ui-design`. **Avaliação:** complexidade alta (acoplamento no planejamento, validação discriminatória na execução); perfil avançado, esforço alto; esforço G/G; sem dependências novas.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Formas que giram e se movem.** As peças são formas do corpo do carrinho com rotação no referencial dele e movimento próprio (velocidade linear e angular). Esse movimento entra na velocidade do ponto de contato, e as formas avançam a cada micro-passo e no movimento livre. O solver não mudou para as formas paradas: benchmark byte a byte e todas as varreduras anteriores iguais.
- **Trabalho do atuador.** É a força na bola vezes a velocidade que o atuador dá à peça, integrada nos dois meios micro-passos. Fica no contato, no impacto e no acumulado da cena, e com isso o balanço de energia fecha.
- **Ordem do passo fixo.** Carrinho → implemento → corpo (pose do início do passo, juntas do início, velocidades do passo) → bola → adoção → gols. As formas que o solver avança chegam na pose da cinemática direta do fim do passo, com erro abaixo de 1e-5 m.
- **Entrada.** Capturada no `Update` (eixos e o toque de F) e consumida no passo fixo: o toque é entregue uma vez só.
- **Placa.** É o implemento padrão, com massa zero (ela já estava nos 1,5 kg do carrinho) e a mesma geometria e alcance da fatia 2.
- **Massa e inércia.** Cada implemento soma a sua massa; a inércia do corpo de contato soma a massa do implemento no centro das peças.
- **Pose de repouso da escavadeira.** Lança 0,45, braço −1,35 e caçamba 0,6 rad, com 2,1 cm de folga do piso; a primeira pose encostava 1,4 cm no piso.
- **Tab protegido (corrigido na revisão).** O Tab recusa o implemento que nasceria com a bola dentro (por exemplo, a caçamba onde a bola está parada contra a placa) e avisa no rodapé por 2 s. É o mesmo defeito de contato começando enterrado da TASK-BG-003.

## O que nao foi feito, e por que
- **Juntas dinâmicas.** Não há motor de força limitada: o atuador é ideal por decisão (ADR), e a fatia da perna revisa isso.
- **Peças nas paredes, traves e piso.** As peças não colidem com eles; o choque do carrinho usa o alcance em repouso.
- **Inércia nos pneus.** A dinâmica dos pneus do carrinho não recebe a inércia do implemento, só o corpo de contato.
- **Coeficientes bola–objeto.** Seguem como hipóteses.

## Testes de descoberta
- `testes_implementos::soco_e_bola_contra_punho_parado_dao_o_mesmo_rebote`: a prova por mutação mostrou que, sem o movimento da forma na velocidade relativa, nenhum teste falhava. A invariância de Galileu passou a pegar.
- `carrinho::tests::tab_recusa_implemento_que_nasceria_dentro_da_bola`: veio da revisão do diff.
- `carrinho::tests::trocar_implemento_troca_formas_massa_e_alcance`: a sincronização troca as formas no Tab e não perde o contato em andamento quando o implemento é o mesmo.
- **Ajustes de teste, não do código.** A primeira conta da extensão das peças subtraía duas vezes. A varredura sorteava a bola em cima das peças, e isso dava "ganho" de 1 para 49 J no passo zero.

## Aprendizados
- A invariância de Galileu é um teste barato e discriminante para contato com peça em movimento.
- Toda troca instantânea de geometria perto da bola (Tab, reinício, relançamento) precisa de proteção contra contato começando enterrado.
- O balanço de energia com atuador fecha descontando o trabalho do atuador, e a varredura só é útil se o sorteio não puser a bola dentro das peças.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. `cargo run -- --carrinho`, com a bola parada à frente do carrinho.
2. **Tab:** passa por placa, pistão, lâmina e escavadeira. Com a bola encostada, o Tab avisa e recusa quando a peça nova nasceria dentro dela.
3. **Pistão:**
   - F soca. Repita com G em 2, 4, 6 e 8 m/s: a bola sai mais rápida, o contato fica mais curto e o carrinho recua.
   - O rodapé mostra o trabalho do atuador.
   - Soque também a bola rolando.
4. **Lâmina:** J/L gira; com o carrinho andando contra a bola, ela sai desviada para o lado do giro. I/K inclina para trás; andando contra a bola parada, ela sobe pela rampa.
5. **Escavadeira:** J/L, I/K, U/O e Y/H mexem giro, lança, braço e caçamba. Empurre a bola, raspe-a no chão e tente levantá-la com a caçamba.
6. **Teclas M e N:** M muda a massa (o carrinho recua mais leve) e N muda o material e a cor das faces de impacto.
7. **FPS:** fica em torno de 120.
8. **Modo principal (`cargo run`):** os lançamentos de sempre se comportam como antes.

## Desfecho e Validacao Real
**Automatizado:**
- Gates de tipos, lint, testes e build aprovados; 87 testes, com todas as varreduras completas.
- Sem corpos nada muda: benchmark com os 10 relatórios iguais aos commitados, caminho no ar e as varreduras das TASK-BG-003 e TASK-RF-003.
- **Momento:** com a peça em movimento, conservado abaixo de 1e-9.
- **Energia:** varredura de 600 cenas com implementos mexendo ao acaso (562 com impacto), sem ganho além do trabalho do atuador.
- **Soco:** mais rápido lança mais rápido e encurta o contato.
- **Galileu:** o rebote relativo do soco contra a bola parada é igual ao da bola contra o punho parado (1%).
- **Lâmina:** girada desvia no sentido do giro; inclinada levanta a bola.
- **Entrada:** um toque em F dá um soco só.
- **Abertura:** os dois modos abriram e rodaram 12 s sem pânico.

Validação manual (mantenedor, 26/10/2026), no modo carrinho:
- **Tab:** passou pelos quatro implementos e recusou com aviso quando a bola estava no lugar.
- **Pistão:** lançou mais rápido nas velocidades maiores e o carrinho recuou, também com a bola rolando.
- **Lâmina:** girada, desviou a bola para o lado do giro; inclinada, virou rampa.
- **Escavadeira:** respondeu nos quatro eixos, e empurrou, raspou e levantou a bola.
- **M e N:** mudaram a massa e o material das faces.
- **Desempenho e principal:** FPS em torno de 120, e o modo principal ficou igual.

Revisão de task: 4 observações, descartadas com motivo (peças atravessando a arena, alocação pequena fora do laço de micro-passos, atuador ideal, inércia do implemento só no corpo de contato).

```json mentor:memoria
{
  "resultado": "Tab troca entre placa fixa, pistão de soco, lâmina (ângulo e rampa) e braço de escavadeira à frente do carrinho, com juntas por atuador cinemático, trabalho do atuador registrado e Tab protegido contra peça nascendo dentro da bola; simulador principal e fatia 2 intactos; validado pelo mantenedor.",
  "aprendizados": [
    "Invariância de Galileu (peça a v contra bola parada igual a bola a v contra peça parada) é um teste barato e discriminante para contato com peça em movimento.",
    "Toda troca instantânea de geometria perto da bola (Tab, reinício, relançamento) precisa de proteção contra contato começando enterrado.",
    "Com atuador, o balanço de energia fecha descontando o trabalho dele; a varredura só testa se o sorteio não puser a bola dentro das peças."
  ],
  "limites_conhecidos": [
    "Atuador ideal: a peça não cede ao impacto; juntas dinâmicas ficam para a fatia da perna.",
    "Peças em movimento atravessam paredes, traves e piso; o choque do carrinho usa o alcance em repouso.",
    "Coeficientes bola–objeto seguem como hipóteses; os pneus do carrinho não recebem a inércia do implemento."
  ]
}
```
