---
name: physics-test-validator
description: >-
  Automated physics validation suite, energy conservation tests, calibration benchmarks,
  and physical regression checks in Rust.
---

# Physics Test Validator & Calibration

Esta habilidade orienta a criação, execução e validação da suíte de testes automatizados do motor físico em **Rust** (`cargo test`), garantindo que o simulador conserve energia, não sofra de instabilidades numéricas e reflita medições reais de laboratório.

---

## 1. Testes Automatizados Obrigatórios

Ao implementar ou alterar qualquer parte do solver de integração ou de contato, os seguintes testes devem passar:

### Teste 1: Conservação de Energia a Longo Prazo (60 segundos)
* **Condições:** $e = 1.0$, atrito $\mu = 0.0$, sem atmosfera (sem arrasto).
* **Execução:** Uma bola é solta de $h = 2.0\text{ m}$ e quica continuamente contra o chão e as paredes da sala por 60 segundos de tempo simulado.
* **Critério de Aprovação:** A energia mecânica total:
  $$E(t) = \frac{1}{2} m v^2 + \frac{1}{2} I \omega^2 + m g y$$
  deve permanecer dentro de **$\pm 0,1\%$** do valor inicial $E(0)$.
* *Se a energia explodir:* o integrador não é simplético ou o passo de contato $\Delta t$ é grande demais para a mola de contato.

### Teste 2: O Teste da Mesa da Bola-Pula (Garwin 1969)
* **Condições:** Bola com alta restituição tangencial ($e_x > 0.60$) e atrito alto ($\mu \ge 0.80$).
* **Execução:** A bola é lançada com velocidade para frente no chão sob uma mesa.
* **Critério de Aprovação:** A bola deve quicar: $\text{chão} \to \text{tampo da mesa} \to \text{chão} \to \text{retornar para a mão do lançador}$. Isso valida as fórmulas de atrito com inversão de deslizamento (*grip-slip*, F42/F43).

### Teste 3: Detecção Contínua de Colisão (Anti-Tunelamento)
* **Condições:** Bola disparada a $50\text{ m/s}$ contra uma parede fina com passo $\Delta t = 1\text{ ms}$ (a bola anda $5\text{ cm}$ por tick, maior que o raio de uma bola de pingue-pongue ou golfe).
* **Critério de Aprovação:** A colisão analítica contínua (CCD, F62) deve detectar o impacto no instante $t^* \in [0, \Delta t]$ e impedir que a bola atravesse a parede.

### Teste 4: Calibração de Restituição vs Velocidade $e(v)$
* **Condições:** Drop test a $1\text{ m/s}$ vs impacto forte a $25\text{ m/s}$.
* **Critério de Aprovação:** O coeficiente de restituição normal deve decrescer com a velocidade de impacto conforme os dados catalogados em `docs/02_sintese/03_tabela_bolas.md`.

---

## 2. Padrão de Teste Headless no Bevy

Execute os testes sem inicializar janelas, GPU ou áudio (`MinimalPlugins`), rodando em frações de segundo:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;

    #[test]
    fn test_conservacao_energia_quique_perfeito() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        // Configura schedule FixedUpdate com o solver físico
        // Executa 60_000 passos de 1 ms
        // Assert: (e_final - e_inicial).abs() / e_inicial < 0.001
    }
}
```

---

## 3. Referências do Projeto
* Plano de validação completo: `docs/01_fisica/09_validacao.md`
* Tabela de propriedades por bola: `docs/02_sintese/03_tabela_bolas.md`
* Constantes físicas: `docs/02_sintese/01_constantes.md`
