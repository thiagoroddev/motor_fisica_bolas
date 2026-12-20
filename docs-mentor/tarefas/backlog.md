# Backlog

<!-- Gerado por `node mentor.mjs gerar`. Nao edite a mao: a proxima geracao sobrescreve. -->

## Fila

> A ordem da tabela e a ordem de execucao. Ela e calculada, nunca digitada.
> Criterios, nesta ordem: ordem fixada a mao · XG por ultimo · urgencia · dependencia resolvida · valor · menor esforco.

| # | ID | Titulo | Fatia | Valor | Urgencia | Esforco H/IA | Bloqueada por | Origem |
|--:|---|---|---|---|---|---|---|---|
| 1 | `TASK-BG-022` | Babylon (E11): ligar o SSR em execução deixa a cena preta no WebGPU, porque as malhas-fonte do globo, que ficam no AssetContainer fora de scene.meshes, não recompilam quando o PrePass ganha alvos; montarPos passa a dar resetDrawCache nelas (Bug #11 da skill babylon-9-webgpu-benchmark) | - | importante | normal | P/P | - | titulo-autossuficiente |
