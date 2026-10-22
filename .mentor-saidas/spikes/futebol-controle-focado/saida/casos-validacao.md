# Casos de validação · SPIKE 001

Os casos abaixo são conferência humana das execuções headless. Não substituem a validação visual de um harness com câmera e controles.

| ID | Caso | O que conferir | Resultado observado |
|---|---|---|---|
| M0 | Nenhuma entrada | Compare posições e ângulos no fim dos 5 s. A perna deve ficar perto da pose inicial; pequenas oscilações numéricas são toleradas. | Avian e Rapier mantêm o pé perto da pose inicial quando sem entrada. |
| C1 | Entrada no quadril e joelho | Compare `control` com `no-input`; confirme que as juntas respondem sem uma animação gravada. | Avian tem deslocamento amplo; Rapier tem resposta menor com torque 30 e maior sem piso com torque 300. |
| C2 | Contato do pé com bola em Avian | Confira `avian-contact-final.log`, em especial `t=3.4` e `t=5.0`; verifique direção e permanência no piso. | Bola recebe velocidade principalmente em `+X`; o piso de dimensões finais evita sair da plataforma neste ensaio. |
| C3 | Contato do pé com bola em Rapier | Confira `rapier-contact-final.log` e `rapier-contact-tuned.log`. | A bola permanece em repouso; o perfil testado não alcança a bola com piso. Isso não prova incapacidade do Rapier. |
| S1 | Solver atual da bola | Confira as duas linhas de `solver-proprio-contact.log`. | Entrada zero gera impulso zero; entrada de pé em `+X` gera velocidade positiva na bola. O estado da perna não é simulado nem recebe reação. |
| F1 | Dependência contra o fork real | Confira `../bevy/Cargo.toml`, as versões de dependência e os logs `avian-fork-compat.log` e `rapier-fork-compat.log`. Não trate a cópia normalizada como integração aprovada. | Ambos falham em `App::add_plugins` porque o grafo contém duas identidades de `bevy_app`. |
| V1 | Movimento visível e equilíbrio | Exige cena renderizada, entrada manual, câmera lenta e perna de apoio. | **Não executado:** o harness atual não tem renderização, apoio ou entrada interativa. |

## Resultado humano a registrar

Depois da revisão, registre na tarefa se os logs sustentam a conclusão provisória e se o próximo passo deve primeiro resolver o fork/semver ou criar um harness visual. Não marcar `V1` como aprovado com base nos logs numéricos.
