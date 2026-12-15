# Reserva

<!-- Gerado por `node mentor.mjs gerar`. Nao edite a mao: a proxima geracao sobrescreve. -->

> Lembretes sem compromisso. Nao entram no contexto: puxe com `mentor task puxar <ID>`.
> Requisito pendente nao precisa de tarefa aqui: `requisitos/pendentes.md` ja e o lembrete dele.

| ID | Titulo | Fatia | Tipo | Valor | Esforco H/IA | Origem |
|---|---|---|---|---|---|---|
| `TASK-CHORE-001` | Controle focado de chute de futebol com corpo físico e contato real | - | CHORE | importante | M/G | titulo-autossuficiente |
| `TASK-RF-001` | Bancada de impacto com carrinho RC em quadra com gols | - | RF | importante | G/G | titulo-autossuficiente |
| `TASK-RF-005` | Modo cobrança de falta com chuteira anatômica e impacto em câmera lenta | epico, 2 fatias | RF | importante | G/XG | titulo-autossuficiente |
| `TASK-RF-008` | Arena de falta em campo aberto com barreira e gol oficial | 3/6 de TASK-RF-005 | RF | importante | M/G | titulo-autossuficiente |
| `TASK-RF-009` | Super câmera lenta dinâmica, deformação na GPU e telemetria | 4/6 de TASK-RF-005 | RF | importante | M/G | titulo-autossuficiente |
| `TASK-RF-023` | Simulador de sorteio de alta fidelidade com globo giratório e bolas de borracha maciça | epico, 2 fatias | RF | importante | G/G | RF-7 |
| `TASK-RF-028` | Calibração do contato da bola de sorteio com outras bolas e com o globo | 5/8 de TASK-RF-023 | RF | importante | M/M | RF-7 |
| `TASK-RF-030` | Demonstrações do sorteio: efeito borboleta, repetição por semente e bola alterada | 7/8 de TASK-RF-023 | RF | importante | M/M | RF-7 |
| `TASK-RF-057` | E6 · Painel de efeitos com FPS ao vivo no produto web (Babylon.js), a partir do ?painel do E2 | - | RF | importante | M/M | ADR-010 |
| `TASK-RF-059` | Chão do estúdio num nível só (Y = 0, sem os degraus e sem relevo), com os LEDs do palco no mesmo contorno, embutidos rente ao chão, pelo gerador ferramentas/blender/gerar_estudio_tv.py; o estúdio mantém o tamanho | 2/16 de TASK-SPIKE-010 | RF | importante | M/M | titulo-autossuficiente |
| `TASK-RF-061` | Futuro: estúdio dinâmico no modo de simulação de sorteio, com chão, telão e pilares acompanhando a quantidade de globos (aumenta e diminui), para passar de 7 globos e de 10 (benchmark e produto final); até ele existir, acima de 7 globos roda sem estúdio, em anel ou arco à escolha do usuário | - | RF | importante | G/G | titulo-autossuficiente |
| `TASK-SPIKE-003` | E2 · Teste da plataforma web: física no navegador e escolha entre Bevy web, Babylon.js e Three.js | - | SPIKE | importante | G/G | titulo-autossuficiente |
| `TASK-SPIKE-010` | E11 · Teste de engines nativas: Godot, Unity e Unreal no desktop, no Android e na web, com painel de efeitos e microteste de linguagem | epico, 10 fatias | SPIKE | importante | G/XG | titulo-autossuficiente |
| `TASK-SPIKE-013` | E11 F3 · Unity 6.7 URP: cena, painel com presets, Espaço/R, física por P/Invoke e a carga do produto no desktop, no Android e na web | 6/16 de TASK-SPIKE-010 | SPIKE | importante | G/XG | titulo-autossuficiente |
| `TASK-SPIKE-014` | E11 F4 · Unreal 5: cena, painel com presets, Espaço/R, física em C++ e a carga do produto no desktop e no Android | 7/16 de TASK-SPIKE-010 | SPIKE | importante | G/XG | titulo-autossuficiente |
| `TASK-SPIKE-015` | E11 F5 · Comparação e decisão da plataforma nativa (ADR-011) | 8/16 de TASK-SPIKE-010 | SPIKE | importante | M/M | titulo-autossuficiente |
| `TASK-SPIKE-016` | E11 F2b · Godot 4.8 na web: exportação Compatibility com a GDExtension em wasm32-unknown-emscripten, painel e medida | 9/16 de TASK-SPIKE-010 | SPIKE | importante | M/G | titulo-autossuficiente |
| `TASK-SPIKE-017` | E11 F2c parte A · Godot igual ao app Bevy no visual e nos controles: painel completo com os nomes do Bevy e ajustes de valor, cenário, tema claro e escuro, câmeras F1 a F4 e livre, barra e painéis animados, painel de Desempenho e calibração dos valores padrão | 10/16 de TASK-SPIKE-010 | SPIKE | importante | G/G | titulo-autossuficiente |
| `TASK-SPIKE-018` | E11 · Babylon.js na web e Babylon Native no Android, com o painel, a carga do produto e o esquema de resultados | 11/16 de TASK-SPIKE-010 | SPIKE | importante | G/XG | titulo-autossuficiente |
| `TASK-SPIKE-021` | E11 F2c parte B · Godot com a carga do produto: globos de 1 a 7 em linha (limite do modo de simulação, TASK-RF-060) com a ABI de vários globos, TVs e CAM 2 ao vivo, placar animado, música e efeitos | 14/16 de TASK-SPIKE-010 | SPIKE | importante | G/G | titulo-autossuficiente |
| `TASK-SPIKE-022` | E11 Bevy A2 · modo de benchmark do app (--benchmark-engines): Medir e R, roteiro de câmeras de 70 s, registro no esquema enviado ao servir.mjs (sem servidor, arquivo local) e o globo k rodando o sorteio de referência k com o digest conferido | 15/16 de TASK-SPIKE-010 | SPIKE | importante | M/G | titulo-autossuficiente |
| `TASK-SPIKE-023` | E11 calibração por imagem: a mesma câmera, o mesmo instante do sorteio e o mesmo preset capturados no Bevy e na engine; script em benchmark/calibracao/ que compara o brilho por região e sugere o valor; um valor só quando a aparência fica igual, ajuste fino por engine só onde diverge | 16/16 de TASK-SPIKE-010 | SPIKE | importante | P/M | titulo-autossuficiente |
