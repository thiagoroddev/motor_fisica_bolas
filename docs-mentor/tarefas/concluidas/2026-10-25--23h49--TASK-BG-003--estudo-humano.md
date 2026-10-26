# TASK-BG-003 · Bola ganha energia no contato contínuo com a parede

<!-- mentor:plano:inicio -->
## Plano aprovado em duas etapas (Portão 1 · etapa 1 aprovada em 25/10/2026)

**Origem:** na validação da TASK-BG-002, o mantenedor viu a bola ganhar força anormal ao tocar a parede no modo carrinho (2 de 5 tentativas). Uma varredura de 3.000 lançamentos com o lançador do principal mostrou ganho de energia em 60 casos com o solver anterior à TASK-BG-002 e 68 com o atual; o pior foi de 51 J para 4.120 J, com a bola saindo da parede a 137 m/s. Nos casos, a bola está em contato contínuo com uma parede, rente ao chão e girando, e sai com velocidade normal à parede muito maior. Hipótese refutada: penetração profunda no início do contato (compressões de 0,7 a 6,8 mm).

**Critério da tarefa toda:** com os valores padrão, o retorno do contato devolve no máximo 0,9925 da energia (teto de `max_cor_cap` com `squash_impulse_boost` = 0,48); a energia da bola fora de contato nunca pode subir. O ganho de desenho (F7/F8) só passa de 1 se o parâmetro for aumentado.

**Etapa 1 (aprovada):**
1. A varredura vira teste permanente em `src/physics/solver.rs` (bola de futebol de campo, arena 44×8×24 m, lançador do principal): um subconjunto na suíte normal, para os gates não ficarem lentos, e a varredura completa de 3.000 lançamentos como critério explícito. Vermelho registrado antes de qualquer correção.
2. Diagnóstico: um caso anômalo com os valores exatos, rastreado dentro do contato com a parede (compressão, velocidade normal e tangencial, giro, força da mola e do atrito, energia), para achar em qual termo a energia entra.
3. Causa com evidência e proposta de correção apresentadas para aprovação.

**Etapa 2 (a aprovar depois do diagnóstico):** correção até zero anomalias na varredura completa; os 50 testes atuais passando (caminho no ar e bola rolando contra a parede); benchmark idêntico ou, se a correção tocar o contato com o chão, diferença apresentada antes de seguir; validação manual de lançamentos contra as paredes no modo carrinho.

**Riscos:** diagnóstico inconclusivo (parar e apresentar opções); a causa pode estar no contato contínuo em geral e mudar os quiques no chão e a calibração; a fatia 2 do carrinho pode precisar do mesmo conserto.

**Proporcionalidade:** pediram abrir a tarefa com a varredura como teste; proponho o teste, um diagnóstico rastreado e a proposta de correção, num arquivo só.

**Decisões aplicáveis:** `bevy-ball-physics.md` e `rust.md`. **Habilidades:** `spike-e-investigacao`, `bevy-ball-physics` e `physics-test-validator`. **Avaliação:** complexidade alta, dominada pela incerteza; perfil avançado, esforço alto; esforço registrado M/G.
**Etapa 2 (aprovada em 25/10/2026 com a opção 1 do diagnóstico):** contatos simultâneos no laço de micro-passos, no padrão de multi-contato por penalidade do DEM. Cada plano penetrado soma a sua mola, o seu suporte e o seu atrito com o próprio estado (`PlaneContact`: velocidade de entrada, compressão máxima, cronômetro e pico de aceleração); um plano tocado no meio do contato começa ali; o contato acaba quando nenhum plano está penetrado. Contatos num plano só mantêm a mesma aritmética: o caminho no ar (1e-12) e o benchmark (que usa só o piso) precisam continuar idênticos. Um contato que entra no meio de outro abaixo do limiar de repouso é só apoio e não sobrescreve o último quique na telemetria. `in_continuous_contact` vira derivado da lista de contatos. Aceite: zero ganhos na varredura completa, os testes atuais passando, benchmark idêntico e validação manual de lançamentos contra as paredes no modo carrinho.
<!-- mentor:plano:fim -->

## Diagnóstico da etapa 1 (25/10/2026)

**Vermelho registrado.** `testes_energia_contato_parede::subconjunto_sem_ganho_de_energia` falha com 9 de 320 lançamentos ganhando energia (gate `testes --esperando-vermelho`, log `docs-mentor/.evidencias/logs/TASK-BG-003-testes-1792977295837.log`). A varredura completa (`varredura_completa_sem_ganho_de_energia`, com `--ignored`) segue em 68 de 3.000.

**Causa.** O contato contínuo só enxerga um plano. Enquanto `condition.in_continuous_contact` está ativo, `step_single_ball` chama `step_continuous_plane_contact` apenas para `contact_plane_idx` e encerra o passo. A detecção dos outros planos (o CCD do laço no ar) fica parada durante o contato inteiro. Num quique rasante no piso (velocidade normal de 0,1 a 0,6 m/s), o contato é mole e longo, cerca de 15 ms, e a bola segue a 8–14 m/s na horizontal. Nessa janela ela anda de 10 a 20 cm e entra na parede sem ser vista. Quando o contato com o piso termina, o CCD acha a parede já penetrada (`gap <= 0`, `toi = 0`), e o contato com a parede começa com a compressão igual à penetração. A mola então devolve uma energia elástica que a bola nunca armazenou.

**Rastreio do caso 96.** Spawn (7,07; 0,11; 9,27), yaw 34°, pitch 2,7°, 15,6 m/s, topspin 600 rpm, raio da bola 11 cm.

| Passo | Contato contínuo | Penetração no piso | Penetração na parede z+ | Velocidade z | Energia |
|---:|---|---:|---:|---:|---:|
| 202 | piso (início) | 0,2 mm | fora | 11,70 m/s | 51,6 J |
| 209 | piso | 2,9 mm | 75 mm | 11,38 m/s | 50,5 J |
| 216 | piso (fim do passo) | 0,3 mm | 157 mm | 11,14 m/s | 50,0 J |
| 217 | parede z+ (começa com ~16 cm, chega a 164 mm) | fora | 152 mm | −58,2 m/s | 743 J |
| 218 | parede z+ | fora | 38 mm | −137,4 m/s | 4.072 J |
| 219 | no ar | fora | fora | −138,2 m/s | 4.120 J |

**Os 68 casos têm o mesmo mecanismo.** Em todos, antes do ganho, a bola penetrou de 5,1 a 157 mm (mediana 35 mm) num plano diferente do que estava em contato contínuo. Foram 64 casos de piso para parede, 2 de parede para piso e 2 de parede para parede (cantos). Nenhum fica abaixo de 5 mm.

**Contraprova.** A mesma varredura no modo de impulso instantâneo, que não tem janela de contato, dá 0 de 3.000.

**Correção do registro.** A hipótese de penetração profunda tinha sido descartada por uma medição de 0,7 a 6,8 mm. Essa medição não pegou a penetração no plano vizinho, que acontece durante o contato com o piso e chega a 16 cm.

**Por que é intermitente no app.** O defeito precisa de um quique rasante no piso a menos de cerca de 20 cm de uma parede, com a bola rápida na horizontal: uma pose de lançamento específica, como o mantenedor relatou. O defeito já existia antes da TASK-BG-002 (60 casos). Com ela, a bola rolando também chega às paredes, e a contagem foi a 68.

**Proposta para a etapa 2 (a aprovar).**

1. *Recomendada:* contatos simultâneos no laço de micro-passos, no padrão de multi-contato por penalidade do Método dos Elementos Discretos (DEM, Cundall e Strack, 1979).
   - A cada micro-passo, todo plano penetrado soma sua mola, seu suporte e seu atrito, cada um com o próprio estado: velocidade de entrada, compressão máxima e fase de ida e volta.
   - Um plano tocado no meio do contato começa ali, com a penetração de um micro-passo (~0,2 mm), não 16 cm. O contato termina quando nenhum plano está penetrado.
   - Com um plano só, a aritmética fica igual à de hoje: o caminho no ar (tolerância 1e-12) e o benchmark precisam continuar idênticos.
   - Muda `src/physics/solver.rs` (estado por plano em `BallCondition`, o laço de `step_continuous_plane_contact` e a entrada em `step_single_ball`) e o reset do contato em `src/physics/interactor.rs`.
   - Ponto a desenhar no plano: a saída de um canto para o rolamento (`is_grounded`) quando sobra só o piso com velocidade abaixo do limiar de repouso.
2. *Mais barata, não recomendada:* ao começar um contato já penetrado, empurrar a bola para fora sem mexer na velocidade (projeção de posição, como nos motores de corpos rígidos). Mata o ganho de energia em cerca de 10 linhas, mas a bola continua entrando até 16 cm na parede por ~15 ms e reaparece fora, com o rebote saindo do lugar errado. Isso fica visível no modo carrinho, que é bancada de impacto.
3. *Descartada:* interromper o contato com o piso quando a bola toca a parede. O piso fica comprimido, e o próximo contato com ele começa penetrado: o mesmo defeito, menor.

**Esforço e risco da opção 1.** Esforço M/G, o mesmo registrado. Os quiques em canto (piso e parede ao mesmo tempo) passam a ter física de verdade e, por isso, mudam; quiques num plano só não podem mudar.

**Varredura do que se reporta sempre (§6).** Nada encontrado: segurança, dados pessoais, performance, requisito ausente e gate vazio.

## Decisoes tomadas
- Opção 1 do diagnóstico, aprovada: multi-contato por penalidade do DEM. O estado por plano (`PlaneContact`) substitui os campos `contact_*` de `BallCondition`, e `in_continuous_contact` virou método derivado da lista, sem estado redundante.
- As somas de força e torque começam no primeiro contato, não em zero. Com um plano só, a aritmética é a mesma de antes, sem somas de zero que poderiam trocar o sinal de zeros e mudar os relatórios.
- Último quique num encadeamento de contatos: fica registrado o de maior velocidade de entrada. A primeira versão (o piso que entra abaixo do limiar de repouso não registra) não cobria a bola com giro para trás: a parede a empurra contra o piso a 0,6 m/s, o piso termina por último e o HUD mostraria COR 1,21, que pareceria o defeito de volta.
- Até 4 contatos simultâneos; o canto da sala usa 3.
- Planos que deixam de existir (sala redimensionada, céu aberto) saem do contato, no lugar da checagem de índice antiga.
- Quando nenhum contato está penetrado nem se aproximando, o retorno antecipado agora também esvazia a lista. Antes, o estado de contato ficava pendurado. Esse caminho não é alcançado no fluxo normal.

## O que nao foi feito, e por que
- Contato da bola com o carrinho e as traves: é a fatia TASK-RF-003.
- Sem sub-relaxação do atrito com vários contatos: a varredura não mostrou ganho, então ficou simples.
- Os avisos antigos do clippy em código de teste (`--all-targets`) não foram mexidos, por estarem fora do escopo. O gate de lint declarado não roda nos testes.
- Alternar o modo contínuo no meio de um contato continua deixando a lista como estava, como antes.

## Testes de descoberta
- `testes_energia_contato_parede::subconjunto_sem_ganho_de_energia` (320 lançamentos, suíte normal) e `varredura_completa_sem_ganho_de_energia` (3.000, `--ignored`): vermelho com 9 de 320 e 68 de 3.000; verde com 0 e 0.
- `testes_bola_no_chao_e_paredes::canto_registra_o_impacto_na_parede_como_ultimo_quique`: apareceu no rastreio da bola com giro para trás. Na prova de mutação, sem a regra, o registro fica com 0,63 m/s (piso) em vez de 2,19 m/s (parede).

## Aprendizados
- Medir a penetração em todos os planos, não só no plano do contato: a medição anterior (0,7 a 6,8 mm) descartou a hipótese certa.
- Contato de penalidade com janela de vários passos precisa enxergar todos os planos durante a janela.
- O quique rasante é o contato mais longo (~15 ms) e é nele que a bola anda mais enquanto está em contato.
- O benchmark só usa o piso: prova a identidade dos contatos num plano só, mas não cobre o canto. Quem cobre o canto é a varredura.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. `cargo run -- --carrinho`, Enter para o lançador, bola de futebol de campo.
2. Lançamentos rasantes perto de uma parede: bola a menos de 1 m da parede, inclinação baixa (0 a 3°), velocidade alta (12 a 20 m/s), com topspin, mirando a parede em ângulo. A bola deve bater e voltar sem ganhar força. Repita umas 10 vezes, variando a direção.
3. Bola rolando contra a parede, com e sem giro: bate, sobe um pouco e volta.
4. Cantos: lance na quina entre piso e parede e no canto de duas paredes.
5. HUD: depois de um quique no canto, o último quique mostra o impacto da parede, com COR abaixo de 1.
6. Modo principal (`cargo run`): os lançamentos de sempre contra as paredes se comportam como antes.

## Desfecho e Validacao Real
Automatizado: gates de tipos, lint, testes e build aprovados; 52 testes; varredura completa com 0 de 3.000 (eram 68); caminho no ar idêntico à referência (1e-12); benchmark com os 10 relatórios iguais aos commitados. O caso 96 agora bate na parede a 11,7 m/s e sai a 10,2 m/s (COR 0,875), e a energia cai de 51,6 J para 35,3 J.

Validação manual (mantenedor, 25/10/2026): no modo carrinho, os lançamentos rasantes perto da parede e os cantos batem e voltam sem força anormal, e o modo principal ficou igual.

Revisão de task: 2 observações, descartadas com motivo (limite de não deslizamento por contato e teto de 4 contatos). Corrigido durante a revisão: o teste do canto passou a comparar com tolerância, e saiu o bloco depois do laço de micro-passos, redundante com a liberação ao fim do último micro-passo. Testes, varredura completa e benchmark foram repetidos depois, com o mesmo resultado.

Armadilha: o benchmark só usa o piso, então prova a identidade dos contatos num plano só, mas não cobre o canto. O canto é coberto pela varredura de 3.000 lançamentos e pelo teste do último quique.

```json mentor:memoria
{
  "resultado": "Bola num quique rasante perto da parede ou num canto não ganha mais energia: o contato contínuo soma todos os planos penetrados; varredura de 68 para 0 em 3.000; caminho no ar e benchmark idênticos; validado pelo mantenedor no modo carrinho e no principal.",
  "aprendizados": [
    "Medir a penetração em todos os planos, não só no do contato: a medição de 0,7 a 6,8 mm tinha descartado a hipótese certa.",
    "Contato de penalidade com janela de vários passos precisa enxergar todos os planos durante a janela.",
    "Somar forças a partir do primeiro termo mantém a aritmética de um plano só idêntica e o benchmark byte a byte.",
    "Num canto, o contato que termina por último pode não ser o impacto: o registro usa o de maior velocidade de entrada."
  ],
  "limites_conhecidos": [
    "Atrito com vários contatos limitado por contato, sem acoplamento; sem oscilação observada.",
    "Até 4 contatos simultâneos; o canto da sala usa 3.",
    "O benchmark só usa o piso; o canto é coberto pela varredura e pelo teste do último quique."
  ]
}
```

## Anexo · varredura de energia usada no diagnóstico (25/10/2026)

Módulo de teste temporário que reproduziu o defeito (60 de 3.000 lançamentos com o solver anterior à TASK-BG-002 e 68 com o atual). Preservado aqui para virar o teste de regressão desta tarefa, que hoje é `testes_energia_contato_parede` em `src/physics/solver.rs`; colado ao fim de `src/physics/solver.rs`, roda com `cargo test --locked -q varredura_temporaria_energia -- --nocapture`.

```rust
#[cfg(test)]
mod varredura_temporaria_energia {
    use super::*;
    use crate::physics::interactor::{BallLaunchConfig, InteractorTool};
    use crate::physics::profile::CANONICAL_FOOTBALL;

    fn energia(p: &BallProfile, k: &BallKinematics) -> f64 {
        0.5 * p.mass * k.vel.length_squared() + 0.5 * p.inertia * k.omega.length_squared() + p.mass * 9.80665 * (k.pos.y - p.radius)
    }

    #[test]
    fn varrer() {
        let p = &CANONICAL_FOOTBALL;
        let planos = CollisionPlane::room_box(44.0, 8.0, 24.0, SURFACE_RIGID_CONCRETE);
        let env = FluidEnvironment::default();
        let mut semente: u64 = 0x9E3779B97F4A7C15;
        let mut aleatorio = || { semente ^= semente << 13; semente ^= semente >> 7; semente ^= semente << 17; (semente >> 11) as f64 / (1u64 << 53) as f64 };
        let (mut casos, mut anomalias) = (0, 0);
        for _ in 0..3000 {
            let mut cfg = BallLaunchConfig::default();
            cfg.tool = InteractorTool::DirectLaunch;
            cfg.spawn_pos = DVec3::new(-21.0 + 42.0 * aleatorio(), [p.radius, p.radius, 0.3, 1.0][(aleatorio() * 4.0) as usize], -11.0 + 22.0 * aleatorio());
            cfg.yaw_deg = 360.0 * aleatorio();
            cfg.pitch_deg = -5.0 + 25.0 * aleatorio();
            cfg.speed_m_s = 2.0 + 18.0 * aleatorio();
            cfg.topspin_rpm = [0.0, 600.0, -600.0, 0.0][(aleatorio() * 4.0) as usize];
            cfg.sidespin_rpm = [0.0, 0.0, 500.0, -500.0][(aleatorio() * 4.0) as usize];
            cfg.gyrospin_rpm = 0.0;
            let mut kin = BallKinematics::new(cfg.spawn_pos, DVec3::ZERO, DVec3::ZERO);
            let mut cond = BallCondition::from_profile(p, 42);
            let mut def = BallGpuDeformation::default();
            cfg.execute_on_ball(p, &mut kin, &mut cond, &mut def);
            casos += 1;
            let mut e_livre = energia(p, &kin);
            let mut maior_penetracao_inicial = (0.0_f64, 0usize, 0usize);
            let mut normais = 0usize;
            for passo in 0..(6 * 960) {
                let estava_em_contato = cond.in_continuous_contact;
                let antes = (kin.pos, kin.vel, kin.is_grounded, cond.in_continuous_contact, cond.contact_plane_idx);
                step_single_ball(p, &mut kin, &mut cond, &mut def, &planos, &env, 1.0 / 960.0, true);
                if cond.in_continuous_contact && !estava_em_contato {
                    let pl = &planos[cond.contact_plane_idx];
                    let d0 = cond.contact_max_delta;
                    let _ = pl;
                    if d0 > maior_penetracao_inicial.0 { maior_penetracao_inicial = (d0, cond.contact_plane_idx, passo); }
                    normais += 1;
                }
                if cond.in_continuous_contact { continue; }
                let e = energia(p, &kin);
                if e > e_livre * 1.02 + 0.005 {
                    anomalias += 1;
                    if anomalias <= 8 {
                        eprintln!("PENETRACAO caso={casos}: maior compressao registrada ao entrar em contato = {:.4} m no plano {} (passo {}), contatos iniciados = {normais}", maior_penetracao_inicial.0, maior_penetracao_inicial.1, maior_penetracao_inicial.2);
                        eprintln!("ANOMALIA caso={casos} t={:.4}s spawn=({:.2},{:.2},{:.2}) yaw={:.0} pitch={:.1} v={:.1} top={} side={} | E {:.3} -> {:.3} J | antes pos=({:.3},{:.3},{:.3}) vel=({:.2},{:.2},{:.2}) chao={} contato={}/{} | depois vel=({:.2},{:.2},{:.2}) y={:.3}",
                            passo as f64 / 960.0, cfg.spawn_pos.x, cfg.spawn_pos.y, cfg.spawn_pos.z, cfg.yaw_deg, cfg.pitch_deg, cfg.speed_m_s, cfg.topspin_rpm, cfg.sidespin_rpm,
                            e_livre, e, antes.0.x, antes.0.y, antes.0.z, antes.1.x, antes.1.y, antes.1.z, antes.2, antes.3, antes.4, kin.vel.x, kin.vel.y, kin.vel.z, kin.pos.y);
                    }
                    break;
                }
                e_livre = e_livre.min(e).max(e.min(e_livre));
                e_livre = e;
            }
        }
        eprintln!("RESUMO casos={casos} anomalias={anomalias}");
    }
}
```

