# Relatório SPIKE · Controle focado em prática

**Estado:** evidência técnica reunida; validação humana pendente. Este relatório não autoriza integração no produto nem fecha `TASK-SPIKE-001`.

## Resumo

Avian 0.8.0 demonstrou resposta de juntas a comandos e contato do pé com a bola no harness. Rapier 0.37.0 também respondeu aos motores, mas o perfil testado não atingiu a bola durante o intervalo de 5 s, mesmo após uma calibração mais forte. O solver próprio existente calculou o impacto da bola para uma velocidade de pé fornecida, mas não simula a perna.

Avian é a alternativa mais promissora para a próxima prova de controle articulado. A compatibilidade com o fork real Bevy 0.20.0-dev continua sem solução: as execuções físicas usaram uma cópia diagnóstica do Bevy com metadados normalizados para 0.20.0. Não importar nenhuma dependência ou código ao produto antes de resolver esse ponto e decidir a autoridade do contato.

## Condições e limites do experimento

- Cadência do aplicativo: 240 Hz; tempo físico reduzido à metade; janela nominal de 5 s.
- Tronco fixo para isolar quadril, joelho, canela e pé. Não há perna de apoio, equilíbrio, inclinação do tronco, entrada interativa nem visualização.
- Nos ensaios `control` e `no-input`, o piso foi removido e a bola ficou fixa, para separar atuação articular de contato. Em `contact`, o piso e a bola dinâmica foram habilitados.
- As dimensões foram normalizadas: `avian3d::Collider::cuboid` recebe dimensões totais; Rapier recebe meias dimensões. Os logs anteriores à normalização são diagnósticos e não devem ser comparados.
- Avian usa `default-features = false`; foi necessário habilitar `xpbd_joints`. Sem esse recurso, o grafo registrava juntas, mas o solver XPBD delas não era instalado.
- Rapier foi medido primeiro com torque máximo 30, rigidez 80 e amortecimento 12; depois com torque 300, rigidez 800 e amortecimento 40. São ajustes de harness, não calibração biomecânica nem comparação de torque equivalente entre engines.
- O campo `foot_v` do harness Rapier não é evidência de velocidade: o componente consultado não é atualizado pelo plugin. A análise Rapier usa ângulos e posições dos corpos.

## Evidências

| Candidato e cenário | Observação | Evidência |
|---|---|---|
| Avian, sem entrada | Em `t=3.4`, pé em aproximadamente `(0.176, 0.041)`; o tronco permanece fixo e a perna quase não se afasta da pose inicial. | `avian-no-input-isolated.log` |
| Avian, com entrada | Em `t=3.4`, pé em `(0.733, 0.322)` e velocidade registrada de `(1.955, 1.547, 0.156)`. O grafo contém as três juntas do rig. | `avian-control-isolated.log` |
| Avian, contato | Em `t=3.4`, a bola passa de `x=0.62` para `x≈0.767`, com velocidade `(+1.306, ~0, +0.045) m/s`. Em `t=5`, continua sobre o piso largo, em `x≈1.756`. | `avian-contact-final.log` |
| Rapier, sem entrada | Em `t=3.4`, quadril `≈−0.001 rad`, joelho `≈−0.002 rad`, pé em `(0.171, 0.038)`. | `rapier-no-input-final.log` |
| Rapier, controle com parâmetros iniciais | Em `t=3.4`, quadril `≈0.049 rad`, joelho `≈−0.084 rad`, pé em `(0.211, 0.044)`. Há resposta física, mas curta. | `rapier-control-final.log` |
| Rapier, calibração forte | Sem piso, o pé chega a `(0.524, 0.141)` em `t=4` e `(0.594, 0.226)` em `t=5`. Com piso e bola, a trajetória não alcança a bola e ela permanece sem impulso. | `rapier-control-tuned.log`, `rapier-contact-tuned.log` |
| Solver próprio, impacto isolado | Sem velocidade do pé, impulso e velocidade da bola são zero. Com `1.3 m/s` em `+X`, massa efetiva de `2.5 kg` e perfil `FootInstep`, o solver produz `1.967 m/s` em `+X`, impulso normal `0.846 N·s` e deformação máxima `0.00527 m`. | `solver-proprio-contact.log` |

As velocidades da bola de Avian e do solver próprio não são uma comparação direta: no solver próprio a velocidade do pé foi fornecida como entrada e o contato foi aplicado uma única vez; no Avian, o motor articulado e a colisão ocorreram juntos. O solver próprio não aplicou reação de volta ao pé.

## Compatibilidade com Bevy

O fork em `../bevy/Cargo.toml` declara `0.20.0-dev`. Avian 0.8.0 e `bevy_rapier3d` 0.37.0 declaram dependência `0.20`, que seleciona a versão estável. Os testes diretos `avian-fork-check` e `rapier-fork-check` falharam ao chamar `App::add_plugins`: o grafo contém duas identidades de `bevy_app`, e o plugin implementa o trait da cópia estável em vez do trait do fork. As evidências completas estão em `avian-fork-compat.log` e `rapier-fork-compat.log`. Os harnesses de movimento usaram `uma cópia temporária do Bevy com metadados normalizados para 0.20.0`, uma cópia diagnóstica cuja versão foi normalizada para 0.20.0; isso confirma execução contra a API correspondente, mas **não** integração com o fork real.

## Conclusão provisória e próxima decisão

1. Manter Avian como candidato principal para um próximo harness articulado, pois a diferença entre entrada ausente e entrada presente foi clara e o contato transmitiu velocidade à bola.
2. Manter o solver próprio como autoridade atual da bola; ele não substitui uma engine de corpo articulado.
3. Não deixar Avian/Rapier e o solver próprio resolverem simultaneamente o mesmo contato. A próxima etapa deve escolher e testar uma ponte única. Uma ponte que apenas fornece posição/velocidade do pé ao solver atual não devolve reação à perna; resposta recíproca exige contrato explícito de impulso.
4. Antes de integração no produto, resolver a dependência contra o fork real e produzir um harness visível com perna de apoio. Rapier permanece alternativa, mas o seu perfil de comando e contato ainda precisa de calibração própria.

O número de comandos permanece variável por fase e por movimentos possíveis. A proposta continua física e emergente; os alvos temporizados deste harness foram somente estímulos de teste.

## Varredura obrigatória

- Segurança: nenhum achado nesta fatia.
- Dados pessoais: nenhum achado.
- Performance com impacto de usuário: não avaliável; não houve código do produto alterado.
- Requisitos: equilíbrio sobre a perna de apoio e resposta visual em câmera lenta não foram simulados; continuam requisitos pendentes, não conclusões do SPIKE.
- Gates: não há evidência de validação visual/manual. O `doctor` não foi executado no ambiente do mantenedor porque `node` não estava instalado, conforme informado anteriormente.

## Artefatos e validação

Os logs finais estão nesta pasta. `avian-fork-check/` e `rapier-fork-check/` registram a incompatibilidade contra o fork; os logs sem o sufixo `final`/`tuned` registram tentativas diagnósticas anteriores, inclusive dimensões incompatíveis, e foram preservados para rastreabilidade.

O roteiro e os casos manuais estão em `roteiro-validacao-manual.md` e `casos-validacao.md`. Como o harness é headless, eles permitem conferir comandos, números e limites, mas não validam a leitura visual do movimento nem a experiência de jogo. Essa validação continua pendente.
