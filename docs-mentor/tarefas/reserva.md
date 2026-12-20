# Reserva

<!-- Gerado por `node mentor.mjs gerar`. Nao edite a mao: a proxima geracao sobrescreve. -->

> Lembretes sem compromisso. Nao entram no contexto: puxe com `mentor task puxar <ID>`.
> Requisito pendente nao precisa de tarefa aqui: `requisitos/pendentes.md` ja e o lembrete dele.

| ID | Titulo | Fatia | Tipo | Valor | Esforco H/IA | Origem |
|---|---|---|---|---|---|---|
| `TASK-BG-021` | Godot, Unity e Babylon: alternar o tema volta exposição e rugosidade do piso ao padrão do tema (padrao_por_tema do contrato) e marca Personalizado, como o Bevy | - | BG | importante | P/P | titulo-autossuficiente |
| `TASK-BG-022` | Babylon (E11): ligar o SSR em execução deixa a cena preta no WebGPU, porque as malhas-fonte do globo, que ficam no AssetContainer fora de scene.meshes, não recompilam quando o PrePass ganha alvos; montarPos passa a dar resetDrawCache nelas (Bug #11 da skill babylon-9-webgpu-benchmark) | - | BG | importante | P/P | titulo-autossuficiente |
| `TASK-CHORE-001` | Controle focado de chute de futebol com corpo físico e contato real | - | CHORE | importante | M/G | titulo-autossuficiente |
| `TASK-RF-001` | Bancada de impacto com carrinho RC em quadra com gols | - | RF | importante | G/G | titulo-autossuficiente |
| `TASK-RF-005` | Modo cobrança de falta com chuteira anatômica e impacto em câmera lenta | epico, 2 fatias | RF | importante | G/XG | titulo-autossuficiente |
| `TASK-RF-008` | Arena de falta em campo aberto com barreira e gol oficial | 3/6 de TASK-RF-005 | RF | importante | M/G | titulo-autossuficiente |
| `TASK-RF-009` | Super câmera lenta dinâmica, deformação na GPU e telemetria | 4/6 de TASK-RF-005 | RF | importante | M/G | titulo-autossuficiente |
| `TASK-RF-023` | Simulador de sorteio de alta fidelidade com globo giratório e bolas de borracha maciça | epico, 2 fatias | RF | importante | G/G | RF-7 |
| `TASK-RF-028` | Calibração do contato da bola de sorteio com outras bolas e com o globo | 5/8 de TASK-RF-023 | RF | importante | M/M | RF-7 |
| `TASK-RF-030` | Demonstrações do sorteio: efeito borboleta, repetição por semente e bola alterada | 7/8 de TASK-RF-023 | RF | importante | M/M | RF-7 |
| `TASK-RF-057` | E6 · Painel de efeitos com FPS ao vivo no produto web (Babylon.js), a partir do ?painel do E2 | - | RF | importante | M/M | ADR-010 |
| `TASK-RF-061` | Futuro: estúdio dinâmico no modo de simulação de sorteio, com chão, telão e pilares acompanhando a quantidade de globos (aumenta e diminui), para passar de 7 globos e de 10 (benchmark e produto final); até ele existir, acima de 7 globos roda sem estúdio, em anel ou arco à escolha do usuário | - | RF | importante | G/G | titulo-autossuficiente |
| `TASK-SPIKE-003` | E2 · Teste da plataforma web: física no navegador e escolha entre Bevy web, Babylon.js e Three.js | - | SPIKE | importante | G/G | titulo-autossuficiente |
| `TASK-SPIKE-010` | E11 · Teste de engines nativas: Godot, Unity e Unreal no desktop, no Android e na web, com painel de efeitos e microteste de linguagem | epico, 4 fatias | SPIKE | importante | G/XG | titulo-autossuficiente |
| `TASK-SPIKE-013` | E11 F3 · Unity 6.7 URP: cena, painel com presets, Espaço/R, física por P/Invoke e a carga do produto no desktop, no Android e na web | 6/17 de TASK-SPIKE-010 | SPIKE | importante | G/XG | titulo-autossuficiente |
| `TASK-SPIKE-014` | E11 F4 · Unreal 5: cena, painel com presets, Espaço/R, física em C++ e a carga do produto no desktop e no Android | epico, 2 fatias | SPIKE | importante | G/XG | titulo-autossuficiente |
| `TASK-SPIKE-015` | E11 F5 · Comparação e decisão da plataforma nativa (ADR-011) | 8/17 de TASK-SPIKE-010 | SPIKE | importante | M/M | titulo-autossuficiente |
| `TASK-SPIKE-024` | E11 · Babylon Native no Android com o painel, a carga do produto e o esquema de resultados | 17/17 de TASK-SPIKE-010 | SPIKE | importante | G/XG | titulo-autossuficiente |
| `TASK-SPIKE-028` | E11 F4a · Unreal 5.9 Desktop: física em C++ pela ABI C, cena, BolaSDF instanciada, painel com presets e Personalizado, carga do produto e medida 70 s | 1/2 de TASK-SPIKE-014 | SPIKE | importante | M/G | titulo-autossuficiente |
| `TASK-SPIKE-029` | E11 F4b · Unreal 5.9 Android: Mobile Forward arm64, UI mobile e medição no aparelho | 2/2 de TASK-SPIKE-014 | SPIKE | importante | M/G | titulo-autossuficiente |
