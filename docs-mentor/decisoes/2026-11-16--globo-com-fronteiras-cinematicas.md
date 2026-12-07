# Decisão — globo com fronteiras cinemáticas 3D no passo de cena

## Contexto e restrições

O modo de sorteio (F6a do épico TASK-RF-023) põe 60 bolas dentro do globo da Stresa. A estrutura foi confirmada pelo mantenedor em 16/11/2026:
- uma esfera de 0,69 m por dentro;
- a faixa da frente fixa;
- a calota de trás girando, com 4 pás transparentes;
- um cubo no eixo, vindo de trás, com 3 hastes inclinadas girando no sentido oposto.

As bolas precisam encostar em paredes côncavas e em peças que giram num eixo horizontal. O motor só tinha planos infinitos e corpos que andam no plano do piso (DIR-ADR-003-01).

Restrições:
- **Física calibrada:** a bola mantém o contato calibrado (DIR-ADR-005-01 para os pares).
- **Determinismo:** a D5 do épico.
- **Tempo real:** a P2 pede tempo real no passo dos modos (240 Hz × 4 subpassos).

## Alternativas

1. **Fronteiras analíticas com velocidade prescrita.** Interior de esfera com zonas, plano fixo e rotor 3D com formas de caixa arredondada (cápsulas e placas), no mesmo contato contínuo do solver.
   - A favor: toque exato, sem frestas, barato, e reaproveita o toque da caixa arredondada do modo carrinho.
   - Contra: só formas que a caixa arredondada e a esfera descrevem.
2. **Malha de triângulos móvel**, como no LIGGGHTS e no EDEM.
   - A favor: geometria fiel.
   - Contra: frestas entre triângulos, custo maior por bola e uma estrutura de dados nova.
3. **Rapier ou Avian para o globo.**
   - A favor: corpos cinemáticos prontos.
   - Contra: põe duas autoridades sobre a bola e contraria a DIR-ADR-003-01.

## Decisão

Opção 1.
- **Fronteiras:** o passo de cena ganha fronteiras (`crates/nucleo_bolas/src/kinematic.rs`):
  - `CascaEsferica`, com a zona atrás da emenda girando;
  - `JanelaPlana`;
  - `Rotor`, com pose em quatérnion e formas de caixa arredondada.
- **Movimento prescrito:** as fronteiras não recebem reação e não cedem ao impacto, como os atuadores do carrinho (DIR-ADR-004-01). A pose de um rotor dentro do subpasso é função do tempo, para todas as ilhas verem o mesmo instante.
- **Lei de contato:** a bola encosta com a mesma mola de duas fases do contato com plano, com o suporte do peso, o atrito com histórico e o freio de rolamento da cena. Tudo usa a velocidade da superfície no ponto de contato, e o freio usa o giro relativo à superfície.
- **Ilhas:** a bola perto de uma fronteira entra numa ilha, nem que seja de uma bola só. A bola longe de tudo segue o passo de sempre.
- **Micro-passo:** sai do tempo de contato típico do perfil, com pelo menos 50 por contato (contrato do épico desde o Portão 1 da F6a), no lugar dos ~20 µs fixos. O teste da queda de 2 m prende o rebote calibrado na F2, com diferença de até 2%.

## Consequências

- **Primeiro modo da cena:** o modo `--sorteio` é o primeiro a usar a cena. A bola sozinha e o modo carrinho não mudam, e a suíte inteira prova isso.
- **Formas na física:** as pás curvas viram placas planas (no modelo 3D continuam curvas); o cubo e as hastes viram cápsulas.
- **Benchmark da F4:** com o micro-passo novo, o passo de cena da F4 passa a usar cerca de 60 micro-passos por subpasso de 1/240 s, no lugar de 64. Os testes da F4 seguem valendo.
- **Parâmetros:** a geometria vem de `assets/sorteio/globo_stresa.json`, que o script do Blender também lê. Ficam como parâmetros, a calibrar na F5:
  - se a parede de trás gira ou só as pás (as duas leituras do arquivo 02 da pesquisa do modo);
  - a rotação da calota;
  - o material acrílico, que é provisório.

## Diretrizes operacionais

```json mentor:diretrizes
[
  {
    "id": "DIR-ADR-006-01",
    "adr": "2026-11-16--globo-com-fronteiras-cinematicas",
    "titulo": "Fronteiras cinemáticas 3D no passo de cena",
    "estado": "aceita",
    "regra": "Paredes e peças com movimento prescrito entram na cena como fronteiras analíticas (interior de esfera com zonas, plano fixo, rotor 3D com formas de caixa arredondada). A bola encosta nelas pelo contato contínuo do solver, com a velocidade da superfície no ponto de contato, sem reação na fronteira e sem engine externa. O micro-passo das ilhas sai do tempo de contato do perfil. Estende a DIR-ADR-003-01 (contato bola–corpo) e a DIR-ADR-005-01 (passo de cena).",
    "alcance": "src/physics (kinematic.rs, scene.rs, globe.rs) e o modo src/sorteio",
    "excecoes": [],
    "substitui": []
  }
]
```
