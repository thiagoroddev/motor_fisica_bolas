# physics-test-validator

Papel no projeto: Validação automatizada de física, conservação de energia e calibração por IA · Versao: 1.0

## Decidido

- Mantenha testes automatizados determinísticos rodando em modo headless puro sem abrir janela gráfica
- Valide conservação de energia em regime elástico ($e=1.0$) garantindo erro $< 0.1\%$ em 60 segundos
- Teste detecção contínua de colisão (CCD) contra tunelamento em altas velocidades
- Valide o decaimento de restituição $e(v)$ contra tabelas experimentais e normas FIFA/CBFS
- Exporte relatórios estruturados em JSON para consumo de agentes de IA e pipelines de calibração

## Por quê

- Mudanças sutis em fórmulas de amortecimento ou atrito podem gerar ganho espúrio de energia ou tunelamento; a suíte garante estabilidade física incondicional.

## Não usamos

- Testes que dependam de renderização gráfica ou medição de tempo de relógio de parede instável.
- Asserções de igualdade exata de ponto flutuante (`assert_eq!`) em variáveis físicas contínuas; use tolerâncias discriminatórias.

## Exemplo curto

```rust
let report = run_ai_calibration_suite(profile);
assert!(report.overall_score_pct >= 90.0);
```

## Revisar quando

- Ao adicionar novas modalidades esportivas com tolerâncias regulamentares distintas.
