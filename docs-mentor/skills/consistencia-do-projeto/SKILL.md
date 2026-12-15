---
name: consistencia-do-projeto
description: Diretrizes operacionais e restrições arquiteturais vigentes do projeto derivadas das ADRs.
---

# Consistência do Projeto: Diretrizes Arquiteturais Vigentes

<!-- Gerado por `node mentor.mjs gerar`. Não edite manualmente: edite a ADR de origem e rode gerar. -->

Este documento consolida as diretrizes operacionais extraídas das Architecture Decision Records (ADRs) do projeto.
Toda tarefa de planejamento, implementação e revisão técnica deve consultar e respeitar as diretrizes vigentes listadas abaixo.
Em caso de dúvida ou necessidade de aprofundamento de contexto e alternativas consideradas, consulte o documento integral da respectiva ADR.

## Diretrizes Vigentes

### DIR-ADR-003-01 · Contato bola–corpo no solver próprio
- **ADR de origem**: `2026-10-26--contato-da-bola-com-corpos-rigidos`
- **Alcance**: `src/physics (solver da bola e corpos de contato)`
- **Regra**: Contato da bola com corpos rígidos usa o contato contínuo do solver próprio, com a reação oposta integrada no corpo nos mesmos micro-passos; nenhuma engine nem impulso extra aplica força à bola na mesma colisão.
- **Exceções**: O golpe articulado instantâneo do simulador principal (apply_articulated_strike) continua até ser substituído.

### DIR-ADR-004-01 · Implementos com atuador cinemático e trabalho registrado
- **ADR de origem**: `2026-10-26--implementos-com-atuadores-cinematicos`
- **Alcance**: `crates/nucleo_bolas/src/implements.rs e o contato com corpos do solver`
- **Regra**: Implementos do carrinho movem as juntas por atuador cinemático (limite de curso e velocidade máxima, sem ceder ao impacto); a reação vai para o corpo do carrinho e todo impacto registra o trabalho do atuador.
- **Exceções**: Membros que precisam amortecer o impacto (perna do épico do chute) usam juntas dinâmicas em decisão própria.

### DIR-ADR-005-01 · Contato entre bolas no passo de cena do solver próprio
- **ADR de origem**: `2026-11-15--contato-entre-bolas-no-passo-de-cena`
- **Alcance**: `src/physics (scene.rs, ball_contact.rs e o contato com planos do solver)`
- **Regra**: Contato entre bolas usa o passo de cena do solver próprio: pares por penalidade viscoelástica integrados nos mesmos micro-passos dos planos, com força igual e oposta nas duas bolas; a bola isolada segue o step_single_ball sem mudança; nenhuma engine nem impulso extra aplica força entre bolas. Estende a DIR-ADR-003-01 (contato bola–corpo) às bolas.

### DIR-ADR-006-01 · Fronteiras cinemáticas 3D no passo de cena
- **ADR de origem**: `2026-11-16--globo-com-fronteiras-cinematicas`
- **Alcance**: `src/physics (kinematic.rs, scene.rs, globe.rs) e o modo src/sorteio`
- **Regra**: Paredes e peças com movimento prescrito entram na cena como fronteiras analíticas (interior de esfera com zonas, plano fixo, rotor 3D com formas de caixa arredondada). A bola encosta nelas pelo contato contínuo do solver, com a velocidade da superfície no ponto de contato, sem reação na fronteira e sem engine externa. O micro-passo das ilhas sai do tempo de contato do perfil. Estende a DIR-ADR-003-01 (contato bola–corpo) e a DIR-ADR-005-01 (passo de cena).

### DIR-ADR-008-01 · Núcleo da física sem dependência de plataforma
- **ADR de origem**: `2026-12-06--ADR-008--nucleo-independente-e-determinismo-entre-alvos`
- **Alcance**: `crates/nucleo_bolas e src/physics`
- **Regra**: A física (solver, cenas, globo, ciclo do sorteio e semente) vive no crate crates/nucleo_bolas, que não depende de bevy, mujoco_rs, getrandom, std::fs, std::time nem de rede. O que vem da plataforma (bytes aleatórios, horário, clima, arquivos) entra como argumento. Módulos que precisam da plataforma ficam no app (src/physics/mod.rs reexporta o núcleo).

### DIR-ADR-008-02 · Transcendentais do núcleo só pela libm
- **ADR de origem**: `2026-12-06--ADR-008--nucleo-independente-e-determinismo-entre-alvos`
- **Alcance**: `crates/nucleo_bolas`
- **Regra**: Seno, cosseno, tangente, arco tangente, potência, exponencial, logaritmo, hipotenusa e raiz cúbica no núcleo passam por math::det, que usa a crate libm; as versões de f64 do sistema ficam proibidas pelo clippy.toml do núcleo (disallowed_methods). Aceita na F3 do E1 (TASK-REF-004).

### DIR-ADR-009-01 · README da raiz é visão geral
- **ADR de origem**: `2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto`
- **Alcance**: `README.md`
- **Regra**: O README.md da raiz diz o que é o projeto, quais e quantas bolas existem, quais modos existem com o comando de cada um e a ficha de cada modo, como rodar os testes, onde fica o código e onde está a documentação, com o diagrama das pastas. Mapa de teclas, controles e guia de uso de um modo não entram no README; vão para a ficha do modo.

### DIR-ADR-009-02 · Cada modo tem uma ficha com as suas teclas
- **ADR de origem**: `2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto`
- **Alcance**: `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade e README.md`
- **Regra**: Todo modo do binário (inclusive a sala principal) tem uma ficha .md com como rodar, teclas e controles, flags e regras que não podem quebrar. Modo nascido de uma bola fica em docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/<bola>/Modos/; modo de várias bolas fica em 2 — Sinteze Detalhada por Modalidade/Modos/. Quando o modo tem catálogo de atalhos com teste (src/sorteio/atalhos.rs), a ficha aponta para ele em vez de copiar a lista.

### DIR-ADR-009-03 · Diagrama da estrutura da documentação no README
- **ADR de origem**: `2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto`
- **Alcance**: `README.md, docs/ e docs-mentor/`
- **Regra**: O README.md tem um diagrama das pastas da documentação (docs/ e docs-mentor/), no nível de pasta. Criar, mover ou apagar uma pasta ou um tipo de documento atualiza o diagrama na mesma tarefa.

### DIR-ADR-009-04 · Valor copiado do código cita a constante e perde para o código
- **ADR de origem**: `2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto`
- **Alcance**: `docs/DOC IMPLEMENTADO - SINTEZE e README.md`
- **Regra**: Documento que copia valor do código (LUT, constante de perfil, tecla) diz de qual constante ou arquivo ele vem; em divergência, vale o código e o documento é corrigido. Âncoras apontam pelo nome da constante, da função ou da seção, nunca por número de linha.
- **Exceções**: Alteraçoes feitas.md por bola, que é registro histórico das mudanças

### DIR-ADR-009-05 · Desenho anterior ao código é marcado
- **ADR de origem**: `2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto`
- **Alcance**: `docs/DOC IMPLEMENTADO - SINTEZE`
- **Regra**: Documento em docs/DOC IMPLEMENTADO - SINTEZE que descreve desenho e não o que está implementado traz, logo abaixo do título, a linha de status dizendo que é desenho original e que o código é a fonte.

### DIR-ADR-010-01 · Babylon.js é a engine 3D da web
- **ADR de origem**: `2026-12-13--ADR-010--plataforma-web-babylonjs`
- **Alcance**: `código web do E6 e do E7`
- **Regra**: O produto web (E6) e o estúdio (E7) desenham com Babylon.js (@babylonjs/core em módulos ES, empacotado pelo projeto). Nenhuma outra engine 3D entra na web sem nova ADR. A física roda no núcleo em wasm num Web Worker; o desenho só lê os quadros.
- **Exceções**: laboratórios de spike em .mentor-saidas/

### DIR-ADR-010-02 · Perfis gráficos da web
- **ADR de origem**: `2026-12-13--ADR-010--plataforma-web-babylonjs`
- **Alcance**: `código web do E6 e do E7`
- **Regra**: No celular, o padrão é o perfil mínimo (web/comum/minimo.js do E2). No desktop, o padrão não liga efeitos que embaçam a imagem (neblina, bloom forte, profundidade de campo); o completo liga o máximo da engine. O ajuste fino é um painel com uma chave por efeito e o FPS ao vivo.

## Decisões Legadas em Linguagem Natural

⚠️ Os seguintes arquivos de ADR não possuem bloco estruturado `mentor:diretrizes` (extração pendente) e dependem de consulta direta ao texto original:

- `docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md`
- `docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md`
- `docs-mentor/decisoes/2026-12-05--ADR-007--build-do-cargo-na-pasta-do-projeto.md`
- `docs-mentor/decisoes/2026-12-14--ADR-011--pose-do-globo-so-no-desenho.md`
