# Decisão — ADR-011 · Pose do globo só no desenho

**Estado:** aceita pelo mantenedor em 14/12/2026, no Portão 1 da TASK-RF-060.

## Contexto e restrições

**O que se decide:** como pôr de 7 a 10 globos em anel ou em arco. Até a TASK-RF-060 eles só ficavam
em linha, e cada globo tinha um `deslocamento_x`: o desenho somava `Vec3::X * deslocamento_x` às bolas,
à cena do globo, aos colisores e à câmera da mesa. Anel e arco pedem também o giro de cada globo.

**Restrição:** a física e o digest de referência não podem mudar (ADR-008). O mesmo sorteio tem de dar
o mesmo resultado em qualquer posição do estúdio e em qualquer engine.

## Alternativas

1. **Mover a física para o mundo:** cada globo simula já na posição e no giro do estúdio.
   - **contra:** a física dependeria do arranjo; as somas em ponto flutuante mudam com a posição e o
     digest deixaria de ser o mesmo entre o globo 1 e o 10, e entre engines.
2. **Pose só no desenho (escolhida):** a física roda nas coordenadas do globo, como sempre; cada globo
   tem uma pose (posição e giro), e o desenho leva cada ponto da física ao mundo com ela.
   - **a favor:** física, registro e digest intactos; trocar o arranjo é só trocar as poses.

## Decisão

**Opção 2.** Em `src/sorteio/`, `InstanciaGlobo::pose` é um `Transform`. Todo o desenho de um globo
(raiz da cena, bolas, colisores, câmera da mesa) passa pela pose: `pose.transform_point(ponto_local)` e
`pose.rotation * giro_local`. Nada da física lê a pose, e o registro do sorteio não a guarda.

## Consequências

- O arranjo (linha até 6; anel ou arco de 7 a 10) é calculado em `multi_globo.rs` e só produz poses.
- As engines que copiam o Bevy (Godot na TASK-SPIKE-021, depois as outras) seguem a mesma regra: o
  núcleo de física é chamado nas coordenadas do globo, e a engine aplica a pose ao desenhar.
- Peça nova desenhada por globo (TV, câmera, efeito) também passa pela pose; esquecer a pose deixa a
  peça torta no anel e no arco, o que os testes da pose e as capturas mostram.
