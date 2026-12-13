# TASK-RF-056 · Correcoes de material e geometria do globo antes das F3 do E2 (mesa perolada sobre rodizios, cadeira em acrilico, LEDs assentados, cabo do pistao fora do motor, boca dos tubos sem tampa)

<!-- mentor:plano:inicio -->

## Plano (aprovado no Portão 1, 12/12/2026)

**Contexto:** a TASK-RF-056 foi cadastrada na F2 do E2 para depois da F4. O mantenedor viu o globo no visualizador glTF da Khronos e listou quatro defeitos: a mesa e a cadeira da catraca com a mesma cor do suporte de ferro pintado, o LED frontal flutuando, o LED anterior atravessando peças e os fios do pistão atravessando o "rotor". A recomendação foi fazer agora, antes das F3, porque decidir o que a peça é e tirar interpenetração vale em qualquer engine. Só a afinação fina dos parâmetros fica para depois da F4. O mantenedor aprovou e escolheu o branco perolado.

**Onde mexer:** o `.glb` sai do `.blend` do mantenedor (`globo3-catraca-completo-editato-th-2.8.1-atual.blend`, em `Documentos-ubuntu`) passando por `ferramentas/blender/preparar_globo_th.py`. Tudo entra no script; o `.blend` fica intacto.

**Passos:**
0. **Conferência inicial:** regerar o `.glb` sem mudar nada e comparar com o atual.
1. **Mesa:** sai o `tampo_mesa` (grafite metálico, da TASK-RF-040) e entra plástico branco perolado.
2. **Cadeira da catraca:** sai o `plastico_cinza` e entra acrílico, como o da calha, com borda polida. No Bevy ela volta a ficar difícil de ver; o mantenedor já ponderou.
3. **LEDs:** o anel frontal (`globo_neon_boca`) assentado na peça, sem folga visível; o traseiro (`globo_neon_emenda`) encostado sem atravessar.
4. **Fios do pistão:** contornar o rotor.
5. **Auditoria:** nenhum LED atravessando outra peça nem a mais de 1 mm de uma superfície; nenhum fio cruzando peça.
6. **Regerar** o `.glb` e a cena do laboratório (`npm run cena`).

**Impacto:** a física não muda (colisores em `globe.rs`; nomes e origens dos nós animados mantidos). Muda o `assets/sorteio/globo_stresa_th.glb`.

**Verificação:** gates pelo `task gates`; validação manual no visualizador da Khronos e no app (`cargo run -- --sorteio`).

**Ramo:** `task/TASK-RF-056`.

### Ampliação aprovada (12/12/2026, antes da validação)

Pedido: rodinhas na mesa, já preparando o modo sandbox que vai mudar o resultado durante o sorteio pela inércia, e a boca dos tubos sem a placa de cima.

1. **Tampa dos tubos sai.** É uma placa maciça de acrílico de 6 mm sobre os 10 tubos. A física (`TuboVertical`) já não tem tampa em cima, então o visual passa a bater com ela.
   - **Correção do mantenedor, na mesma ampliação:** a placa fica, como borda final superior que pode receber uma extensão, mas furada: um furo sobre cada tubo, com o polígono da parede interna (28,5 mm de raio, 28 lados), para a boca continuar livre.
2. **Filete dourado do topo sai.** Ele ficava colado sob a tampa e já atravessava a parede dos tubos.
3. **Rodízios.** Quatro rodízios giratórios com trava, um por canto, no vão de 55 mm sob o corpo, onde estava o rodapé. Mesa, globo e física ficam na mesma altura. O rodapé sai.
4. **LED do rodapé** vira luz por baixo do corpo, colada na face de baixo.
5. **Nós para o sandbox:** `rodizio_<canto>_garfo` (gira no eixo vertical) com o filho `rodizio_<canto>_roda` (gira no eixo da roda), cada um com pivô próprio.
6. **Auditoria:** boca dos tubos livre, rodízios no chão e sob o corpo sem cruzar nada, LED de baixo colado.

**Ponderação:** as rodinhas são só visuais. Mover a mesa com inércia exige que a física trate o globo como referencial acelerado; isso é tarefa do sandbox e, pela regra do sorteio oficial, nunca entra no modo oficial nem nas reproduções.

<!-- mentor:plano:fim -->

## Decisoes tomadas
- **O "rotor" era o motor.** Medindo os cruzamentos, o cabo `pistao_catraca_cabo_mesa` subia por dentro da base do motor (`motor_externo` e `motor_det_inferior`) e afundava 1 mm no tampo. Ele agora fica reto sobre o tampo (alças da curva de Bézier horizontais no trecho deitado) e termina encostado na face frontal da base do motor, achada por um raio no próprio modelo.
- **LEDs na borda externa da peça que os segura.** Na face frontal do aro e do flange há parafusos no caminho; a borda externa só cruza a presilha da mini câmera (boca) e o `Bolt.004` (emenda). A posição vem da peça (`_borda_externa`), não de número digitado. O anel tem 256 segmentos, e a folga em volta do obstáculo é cortada e tampada em `abrir_folgas_neon`, depois de todas as peças existirem.
- **Branco perolado sem iridescência:** branco quente com verniz (`Coat Weight` 0,6). A extensão de iridescência do glTF não é lida pelo Bevy; ficou de fora para o asset render igual em todas as engines.
- **Placa furada:** a placa antiga sai e outra é montada com as mesmas medidas, com furos que repetem o polígono da boca de cada tubo (raio, lados e ângulo do primeiro vértice medidos no modelo). O topo é preenchido por `triangle_fill` com os furos, e a área é conferida contra retângulo menos furos.
- **Tampa e filete:** a placa antiga é achada pela geometria (faces de `bordas_do_acrilico` acima de z=2,0598 com mais de 8 cm de lado), não por índice; as bordas lapidadas da boca de cada tubo ficam.
- **Rodízios de 36 mm:** a roda de 40 mm encostava na chapa do garfo dentro do vão de 55 mm; com 36 mm sobra 2,8 mm.
- **Ramo a partir de `task/TASK-SPIKE-005`, não da `main`:** o registro da tarefa e o contador de IDs vivem nesse ramo. A `main` recebe a F1, a F2 e esta tarefa juntas.

## O que nao foi feito, e por que
- Afinação fina de rugosidade, verniz e cor: fica para depois da F4, na engine escolhida.
- Mover a mesa durante o sorteio (inércia agindo nas bolas): é o modo sandbox, tarefa própria com física nova. Aqui só os rodízios e os pivôs.
- O cabo do próprio motor (`motor_det_cabo_motor`) cruza 3 faces de `motor_det_inferior` na ponta. Não foi pedido; a auditoria nova cobre só os cabos do pistão.

## Testes de descoberta
- A tampa da ponta do anel cortado podia ficar dentro do obstáculo: a margem de corte passou a somar um passo do anel, e o corte se repete até não sobrar cruzamento.
- O trecho deitado do cabo afundava pela alça automática da curva de Bézier: virou regra da auditoria (cabo sem cruzar a mesa).

## Aprendizados
- **O Blender sai com código 0 mesmo quando o script falha**, a auditoria inclusive. Rode com `--python-exit-code 1`; o uso no topo do script agora diz isso.
- `ENTRADA_PADRAO` aponta para `assets/sorteio/`, mas o `.blend` mora em `Documentos-ubuntu`: passe `--entrada`.
- Com o Blender 5.3, duas execuções do script saem com a mesma geometria mas a ordem dos triângulos muda em 5 peças que esta tarefa não tocou (vértices e área iguais). O `.glb` não é reproduzível byte a byte.
- `BVHTree.FromBMesh` devolve o índice da face, inclusive de n-gono; a árvore feita pelo depsgraph não vê uma malha editada no mesmo passo.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Arrastar `assets/sorteio/globo_stresa_th.glb` para o glTF Sample Viewer da Khronos e olhar mesa, cadeira, os dois LEDs (a folga em volta da presilha da câmera e de um parafuso embaixo da emenda é proposital) e o cabo do pistão até o motor.
2. `cargo run --release -- --sorteio` e conferir no Bevy: o tampo branco sob as luzes do tema escuro e a cadeira em acrílico.

## Desfecho e Validacao Real
**Validação manual:** aprovada pelo mantenedor em 12/12/2026, cobrindo o conjunto: mesa perolada sobre rodízios, cadeira em acrílico, LEDs colados, cabo do pistão até o motor e placa do topo furada.

**Comportamento observado (renders EEVEE de conferência, com a luz ambiente do estúdio):**
- o tampo branco perolado se separa do suporte cinza;
- a cadeira em acrílico mostra o berço e os discos;
- o LED da boca abraça a borda do aro, com folga justa e simétrica em volta da presilha da câmera;
- o LED da emenda abraça o flange;
- o cabo do pistão corre reto sobre o tampo e termina na face da base do motor;
- a placa do topo continua, com um furo sobre cada tubo, e a boca dos 10 tubos está livre;
- os rodízios ficam sob o corpo, com o garfo recuado e o pedal da trava atrás da roda.

**Auditoria do script:**
- LED da boca a 0,40 mm do aro e LED da emenda a 0,48 mm do flange, nenhum dos dois cruzando peças;
- cabos do pistão sem cruzar nada;
- placa do topo presente entre os tubos e boca dos 10 tubos livre (raios de cima);
- 4 rodízios no chão e sob o corpo, sem cruzar peças;
- LED de baixo colado no corpo.

O `.glb` tem 80 objetos: 8 nós novos de rodízio, a base estática dos rodízios, e o filete dourado a menos.

**Conferência inicial:** o script sem mudanças reproduz o `.glb` anterior. Diferem só a ordem dos triângulos de 7 peças, com os mesmos vértices e a mesma área (Blender 5.2 → 5.3).

**Laboratório do E2:** a cena foi regerada; o globo compacto passou de 551,5 para 571,4 KiB em brotli, por causa dos anéis mais finos, dos rodízios e dos furos da placa (228.166 triângulos). O validador da Khronos dá 0/0 nas duas versões.

**Gates** (`task gates`, rodados de novo depois da ampliação): tipos, lint, testes, build e determinismo, todos aprovados.

**Armadilhas:**
- o Blender sai com código 0 quando o script falha;
- o laço de folga reaproveitava a variável `_` do laço interno;
- a margem de corte menor que meio segmento recriava a tampa no mesmo lugar;
- ao anexar a roda ao garfo, a `matrix_world` do pai ainda era a antiga e a roda subia junto (`view_layer.update()` antes de anexar).

**Revisão leve (`task revisar`):** feita antes do fechamento, com dois achados de nível observação.
1. A importação de `BVHTree` ficava dentro das funções e se repetia a cada rodada. Foi corrigida na tarefa, e o script foi rodado de novo com resultado equivalente.
2. As alturas da placa e das bocas dos tubos são medidas do `.blend` atual. Foi descartado: se o modelo mudar, as asserções falham com mensagem clara.

O registro em `docs-mentor/.evidencias/` não entrou: o primeiro envio foi recusado por formato, e o `finalizar` fechou a tarefa só com um aviso; depois de fechada, a revisão não se registra mais.

```json mentor:memoria
{
  "resultado": "Globo regerado pelo script: tampo em plastico_perolado, mesa sobre 4 rodizios (garfo e roda com pivo proprio para o sandbox), LED do rodape colado sob o corpo, cadeira da catraca em acrilico, aneis neon da boca e da emenda assentados na borda externa com folga em volta de obstaculos, cabo do pistao reto ate a face da base do motor, placa do topo dos tubos com 10 furos e filete dourado removido; auditoria nova barra LED solto ou atravessando, cabo cruzando peca, boca de tubo tampada e rodizio fora do chao.",
  "aprendizados": [
    "Blender sai com codigo 0 quando o script falha: rode com --python-exit-code 1.",
    "O .blend de entrada mora em Documentos-ubuntu, nao em assets/sorteio: passe --entrada.",
    "BVHTree do depsgraph nao ve a malha editada no mesmo passo; monte a arvore do bmesh editado.",
    "Antes de anexar filho a pai recem-posicionado, chame view_layer.update(): a matrix_world fica velha.",
    "Alca AUTO de Bezier faz barriga ao descer para um trecho plano; alcas horizontais deixam o trecho reto."
  ],
  "limites_conhecidos": [
    "O .glb nao e reproduzivel byte a byte no Blender 5.3: 5 pecas trocam a ordem dos triangulos entre execucoes.",
    "O cabo do proprio motor ainda cruza 3 faces da base na ponta; fora do pedido.",
    "Rodizios sao so visuais; mover a mesa com inercia e o modo sandbox, tarefa propria."
  ]
}
```
