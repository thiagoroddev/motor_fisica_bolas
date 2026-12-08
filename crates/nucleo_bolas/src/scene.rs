//! Passo de cena com várias bolas e contato entre elas (TASK-RF-027, DIR-ADR-005-01).
//!
//! A cena guarda até `capacity` bolas, os planos e o ambiente. A cada subpasso:
//! - a fase larga testa todos os pares (cena pequena, até 100 bolas) e junta em ilhas as bolas
//!   em contato ou ao alcance dentro do subpasso;
//! - a bola isolada segue o `step_single_ball` de sempre, sem mudança;
//! - cada ilha é integrada em micro-passos Velocity-Verlet com os planos e os pares, a força de
//!   cada par igual e oposta nas duas bolas;
//! - a ilha calma por tempo suficiente dorme inteira, e acorda quando outra bola chega ao alcance.
//!
//! A memória é fixa: os estados de par (n(n−1)/2) e os buffers do passo são alocados na criação.

use super::ball_contact::{
    pair_force_second_half, pair_forces_first_half_com_geometria, BallRef, PairSpring, PairState,
};
use super::ball_contact::{rolling_and_pivot_torque, tangential_spring_force, KT_SOBRE_KN};
use super::kinematic::{FormaId, Fronteiras, Toque, ZONA_CAMARA};
use super::math::{det, DQuat, DVec3};
use super::profile::BallProfile;
use super::solver::{
    evaluate_aerodynamics, join_touched_planes, plane_forces_first_half, plane_forces_second_half,
    release_separated_contacts, step_single_ball, support_force, BallCondition, BallGpuDeformation,
    BallKinematics, CollisionPlane, ContactSpring, FluidEnvironment, PlaneContact,
    MAX_PLANE_CONTACTS, SURFACE_RIGID_CONCRETE,
};

/// Folga além do deslocamento máximo no subpasso para uma bola entrar na ilha de outra (m).
const MARGEM_DE_ALCANCE: f64 = 1e-3;
/// Micro-passo nominal do contato contínuo, o mesmo do solver de uma bola (s).
const MICRO_PASSO_NOMINAL: f64 = 20e-6;
/// Micro-passos por tempo de contato típico do perfil (contrato do épico desde o Portão 1 da F6a).
pub const MICRO_PASSOS_POR_CONTATO: usize = 50;
/// Velocidade (linear, e de giro na superfície) abaixo da qual a bola da ilha conta como parada.
const LIMIAR_DE_REPOUSO: f64 = 0.01;
/// Tempo que a ilha inteira precisa ficar parada para dormir (s).
const TEMPO_PARA_DORMIR: f64 = 0.5;
/// Passadas da fase larga: a velocidade de uma ilha passa às bolas dela, e o alcance cresce até
/// nenhuma ilha nova se juntar (uma bola que recebe o impulso de outra no meio do subpasso).
const PASSADAS_DE_ALCANCE: usize = 4;

type ContatosDePlano = ([PlaneContact; MAX_PLANE_CONTACTS], usize);

/// Contatos simultâneos de uma bola com fronteiras (casca, janela, pás e hastes).
const MAX_CONTATOS_FRONTEIRA: usize = 6;
/// Formas de fronteira ao alcance de uma bola num subpasso.
const MAX_FORMAS_PERTO: usize = 24;

/// Contato contínuo da bola com uma forma de fronteira: o mesmo estado do contato com plano
/// (compressão, retorno e mola tangencial) e o atrito da primeira metade do micro-passo.
#[derive(Debug, Clone, Copy)]
struct ContatoFronteira {
    forma: FormaId,
    estado: PlaneContact,
    f_tangente: DVec3,
    /// Toque calculado no começo do micro-passo (`tau`) e reaproveitado na primeira metade.
    toque_atual: Toque,
}

impl Default for ContatoFronteira {
    fn default() -> Self {
        Self {
            forma: FormaId::Casca,
            estado: PlaneContact::default(),
            f_tangente: DVec3::ZERO,
            toque_atual: Toque {
                normal: DVec3::Y,
                profundidade: 0.0,
                ponto: DVec3::ZERO,
                velocidade: DVec3::ZERO,
                giro: DVec3::ZERO,
                material: SURFACE_RIGID_CONCRETE,
            },
        }
    }
}

type ContatosDeFronteira = ([ContatoFronteira; MAX_CONTATOS_FRONTEIRA], usize);
type FormasPerto = ([FormaId; MAX_FORMAS_PERTO], usize);

/// Uma bola da cena: perfil (copiado, para a cena poder misturar perfis), cinemática, condição e
/// deformação visual.
#[derive(Debug, Clone, Copy)]
pub struct SceneBall {
    pub profile: BallProfile,
    pub kin: BallKinematics,
    pub cond: BallCondition,
    pub gpu: BallGpuDeformation,
}

/// O que o último subpasso fez, para telemetria e benchmark.
#[derive(Debug, Clone, Copy, Default)]
pub struct SceneStepStats {
    pub ilhas: usize,
    pub bolas_em_ilhas: usize,
    pub ilhas_dormindo: usize,
    pub pares_candidatos: usize,
    pub pares_em_contato: usize,
    pub micro_passos: usize,
    /// Contatos de bolas com fronteiras (casca, janela, pás e hastes) no fim do subpasso
    pub contatos_com_fronteiras: usize,
}

pub struct BallScene {
    pub balls: Vec<SceneBall>,
    pub planes: Vec<CollisionPlane>,
    pub env: FluidEnvironment,
    /// Deixa a ilha calma dormir inteira (o globo girando nunca dorme; a pilha parada, sim)
    pub allow_sleep: bool,
    /// Contato contínuo viscoelástico das bolas isoladas com os planos (o padrão dos modos)
    pub use_continuous_contact: bool,
    /// Paredes e peças com movimento prescrito (o globo, TASK-RF-029)
    pub fronteiras: Fronteiras,
    /// Micro-passos por tempo de contato do perfil nas ilhas (contrato do épico, Portão 1 da F6a)
    pub micro_passos_por_contato: usize,
    pub last_stats: SceneStepStats,
    capacity: usize,
    pares: Vec<PairState>,
    /// Tempo que cada bola está parada dentro da ilha (s)
    calma: Vec<f64>,
    /// A bola dorme porque a ilha dela dormiu (e não pelo repouso de uma bola no piso)
    dormindo_pela_cena: Vec<bool>,
    // Buffers do passo, alocados na criação.
    raiz: Vec<usize>,
    ilha_de: Vec<usize>,
    velocidade_de_alcance: Vec<f64>,
    velocidade_da_ilha: Vec<f64>,
    candidatos: Vec<(usize, usize)>,
    membros: Vec<usize>,
    pares_da_ilha: Vec<(usize, usize, usize)>,
    tocou: Vec<bool>,
    contatos: Vec<ContatosDePlano>,
    tangente_dos_planos: Vec<[DVec3; MAX_PLANE_CONTACTS]>,
    molas: Vec<ContactSpring>,
    aero_linear: Vec<DVec3>,
    aero_angular: Vec<DVec3>,
    forca: Vec<DVec3>,
    torque: Vec<DVec3>,
    alavanca: Vec<DVec3>,
    v_meia: Vec<DVec3>,
    contatos_fronteira: Vec<ContatosDeFronteira>,
    formas_perto: Vec<FormasPerto>,
    /// Buffers pré-alocados de aceleração (zero alocação por passo):
    rotacoes_rotores: Vec<DQuat>,
    esferas_rotores: Vec<(DVec3, f64, f64)>,
    faixas_rotores: Vec<(usize, usize)>,
    geom_pares: Vec<(DVec3, f64, bool)>,
    inv_mass: Vec<f64>,
    inv_inertia: Vec<f64>,
    m_eff_t: Vec<f64>,
}

impl BallScene {
    pub fn new(planes: &[CollisionPlane], env: FluidEnvironment, capacity: usize) -> Self {
        let n_pares = capacity * capacity.saturating_sub(1) / 2;
        Self {
            balls: Vec::with_capacity(capacity),
            planes: planes.to_vec(),
            env,
            allow_sleep: true,
            use_continuous_contact: true,
            fronteiras: Fronteiras::default(),
            micro_passos_por_contato: MICRO_PASSOS_POR_CONTATO,
            last_stats: SceneStepStats::default(),
            capacity,
            pares: vec![PairState::default(); n_pares],
            calma: vec![0.0; capacity],
            dormindo_pela_cena: vec![false; capacity],
            raiz: vec![0; capacity],
            ilha_de: vec![0; capacity],
            velocidade_de_alcance: vec![0.0; capacity],
            velocidade_da_ilha: vec![0.0; capacity],
            candidatos: Vec::with_capacity(n_pares),
            membros: Vec::with_capacity(capacity),
            pares_da_ilha: Vec::with_capacity(n_pares),
            tocou: vec![false; n_pares],
            contatos: vec![([PlaneContact::default(); MAX_PLANE_CONTACTS], 0); capacity],
            tangente_dos_planos: vec![[DVec3::ZERO; MAX_PLANE_CONTACTS]; capacity],
            molas: vec![ContactSpring::default(); capacity],
            aero_linear: vec![DVec3::ZERO; capacity],
            aero_angular: vec![DVec3::ZERO; capacity],
            forca: vec![DVec3::ZERO; capacity],
            torque: vec![DVec3::ZERO; capacity],
            alavanca: vec![DVec3::ZERO; capacity],
            v_meia: vec![DVec3::ZERO; capacity],
            contatos_fronteira: vec![([ContatoFronteira::default(); MAX_CONTATOS_FRONTEIRA], 0); capacity],
            formas_perto: vec![([FormaId::Casca; MAX_FORMAS_PERTO], 0); capacity],
            rotacoes_rotores: Vec::with_capacity(8),
            esferas_rotores: Vec::with_capacity(96),
            faixas_rotores: Vec::with_capacity(8),
            geom_pares: vec![(DVec3::ZERO, 0.0, false); n_pares],
            inv_mass: vec![0.0; capacity],
            inv_inertia: vec![0.0; capacity],
            m_eff_t: vec![0.0; capacity],
        }
    }

    /// Acorda a bola (e, no próximo passo, a ilha dela): para quem mexe na bola de fora, como o
    /// chute de agitação do benchmark.
    pub fn wake(&mut self, k: usize) {
        self.balls[k].kin.is_sleeping = false;
        self.dormindo_pela_cena[k] = false;
        self.calma[k] = 0.0;
    }

    /// Acrescenta uma bola e devolve o índice dela. Passar da capacidade é erro de programação.
    pub fn add_ball(&mut self, profile: BallProfile, pos: DVec3, vel: DVec3, omega: DVec3, seed: u64) -> usize {
        assert!(self.balls.len() < self.capacity, "cena cheia: capacidade {}", self.capacity);
        self.balls.push(SceneBall {
            profile,
            kin: BallKinematics::new(pos, vel, omega),
            cond: BallCondition::from_profile(&profile, seed),
            gpu: BallGpuDeformation::default(),
        });
        self.balls.len() - 1
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    fn indice_par(&self, i: usize, j: usize) -> usize {
        let (i, j) = if i < j { (i, j) } else { (j, i) };
        i * (2 * self.capacity - i - 1) / 2 + (j - i - 1)
    }

    /// Estado do par (i, j), em qualquer ordem.
    pub fn pair(&self, i: usize, j: usize) -> &PairState {
        &self.pares[self.indice_par(i, j)]
    }

    /// Avança a cena um subpasso: fase larga, ilhas, bolas isoladas pelo passo de sempre, ilhas em
    /// micro-passos e repouso por grupo.
    pub fn step(&mut self, dt: f64) {
        let n = self.balls.len();
        for b in &mut self.balls {
            b.kin.save_previous_step();
        }
        self.formar_ilhas(dt);
        let mut stats = SceneStepStats {
            pares_candidatos: self.candidatos.len(),
            ..Default::default()
        };
        let mut membros = std::mem::take(&mut self.membros);
        let mut pares_da_ilha = std::mem::take(&mut self.pares_da_ilha);
        for r in 0..n {
            if self.ilha_de[r] != r {
                continue;
            }
            membros.clear();
            membros.extend((r..n).filter(|&k| self.ilha_de[k] == r));
            // A bola sozinha longe das fronteiras segue o passo de uma bola; perto de uma
            // fronteira, ela vira uma ilha de uma bola, integrada em micro-passos.
            if membros.len() == 1 && self.formas_perto[r].1 == 0 && self.contatos_fronteira[r].1 == 0 {
                self.passo_isolado(r, dt);
                continue;
            }
            if membros.iter().all(|&k| self.balls[k].kin.is_sleeping) {
                for &k in &membros {
                    let b = &mut self.balls[k];
                    b.gpu.decay(b.profile.radius as f32, dt as f32);
                }
                stats.ilhas_dormindo += 1;
                continue;
            }
            pares_da_ilha.clear();
            for &(i, j) in &self.candidatos {
                if self.ilha_de[i] == r {
                    pares_da_ilha.push((i, j, self.indice_par(i, j)));
                }
            }
            stats.ilhas += 1;
            stats.bolas_em_ilhas += membros.len();
            self.integrar_ilha(&membros, &pares_da_ilha, dt, &mut stats);
            self.atualizar_repouso(&membros, dt);
        }
        self.membros = membros;
        self.pares_da_ilha = pares_da_ilha;
        self.last_stats = stats;
        self.fronteiras.avancar(dt);
    }

    /// Bola sozinha: o passo de uma bola, sem mudança. Se ela dormia porque a ilha dela dormiu,
    /// acorda: sem as outras, o repouso dela é o do passo de uma bola.
    fn passo_isolado(&mut self, k: usize, dt: f64) {
        if self.dormindo_pela_cena[k] {
            self.balls[k].kin.is_sleeping = false;
            self.dormindo_pela_cena[k] = false;
        }
        self.calma[k] = 0.0;
        self.contatos_fronteira[k].1 = 0;
        let b = &mut self.balls[k];
        step_single_ball(
            &b.profile,
            &mut b.kin,
            &mut b.cond,
            &mut b.gpu,
            &self.planes,
            &self.env,
            dt,
            self.use_continuous_contact,
        );
    }

    fn achar(&mut self, mut k: usize) -> usize {
        while self.raiz[k] != k {
            self.raiz[k] = self.raiz[self.raiz[k]];
            k = self.raiz[k];
        }
        k
    }

    fn unir(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.achar(a), self.achar(b));
        if ra < rb {
            self.raiz[rb] = ra;
        } else if rb < ra {
            self.raiz[ra] = rb;
        }
    }

    /// Fase larga: todos os pares, em ordem fixa de índice. Um par entra se está em contato ou se
    /// as bolas podem se alcançar dentro do subpasso; as ilhas são os componentes conexos, com a
    /// raiz no menor índice. A velocidade de alcance de cada bola sobe até a maior da ilha dela e
    /// a busca se repete, para a bola que recebe o impulso de outra no meio do subpasso.
    fn formar_ilhas(&mut self, dt: f64) {
        let n = self.balls.len();
        let g = self.env.gravity.length();
        let g_dt2_margem = g * dt * dt + MARGEM_DE_ALCANCE;
        for k in 0..n {
            let kin = &self.balls[k].kin;
            self.velocidade_de_alcance[k] = if kin.is_sleeping { 0.0 } else { kin.vel.length() };
        }
        let v_fronteira = self.fronteiras.velocidade_maxima();
        self.formar_contatos_com_fronteiras(dt, v_fronteira);
        let dobro_fronteira = 2.0 * v_fronteira;
        if dobro_fronteira > 0.0 {
            for k in 0..n {
                if self.formas_perto[k].1 > 0 {
                    // Uma peça pode lançar a bola a até cerca do dobro da velocidade dela.
                    self.velocidade_de_alcance[k] += dobro_fronteira;
                }
            }
        }
        for _ in 0..PASSADAS_DE_ALCANCE {
            for (k, raiz) in self.raiz.iter_mut().enumerate().take(n) {
                *raiz = k;
            }
            self.candidatos.clear();
            for i in 0..n {
                let pi = self.balls[i].kin.pos;
                let ri = self.balls[i].profile.radius;
                let vi = self.velocidade_de_alcance[i];
                for j in (i + 1)..n {
                    let pj = self.balls[j].kin.pos;
                    let rj = self.balls[j].profile.radius;
                    let limite = ri + rj + (vi + self.velocidade_de_alcance[j]) * dt + g_dt2_margem;
                    if self.pares[self.indice_par(i, j)].ativo || (pj - pi).length_squared() < limite * limite {
                        self.candidatos.push((i, j));
                        self.unir(i, j);
                    }
                }
            }
            for k in 0..n {
                self.ilha_de[k] = self.achar(k);
                self.velocidade_da_ilha[k] = 0.0;
            }
            for k in 0..n {
                let r = self.ilha_de[k];
                self.velocidade_da_ilha[r] = self.velocidade_da_ilha[r].max(self.velocidade_de_alcance[k]);
            }
            let mut cresceu = false;
            for k in 0..n {
                let v = self.velocidade_da_ilha[self.ilha_de[k]];
                if v > self.velocidade_de_alcance[k] {
                    self.velocidade_de_alcance[k] = v;
                    cresceu = true;
                }
            }
            if !cresceu {
                break;
            }
        }
    }

    /// Fase larga das fronteiras: para cada bola, as formas que ela pode tocar no subpasso (pelo
    /// deslocamento dela, alargado pela velocidade das peças) e as que ela já toca. A bola perto
    /// de uma fronteira que se move acorda.
    fn formar_contatos_com_fronteiras(&mut self, dt: f64, v_fronteira: f64) {
        let n = self.balls.len();
        if self.fronteiras.vazia() {
            for perto in self.formas_perto.iter_mut().take(n) {
                perto.1 = 0;
            }
            return;
        }
        let g = self.env.gravity.length();
        let fronteiras_movem = v_fronteira > 0.0;

        // Pré-calcula uma única vez por subpasso as esferas envolventes de todas as formas de rotor
        // (elimina recalcular `DQuat::from_axis_angle` e `sqrt` para cada uma das 60 bolas).
        self.esferas_rotores.clear();
        self.faixas_rotores.clear();
        for rotor in &self.fronteiras.rotores {
            let inicio = self.esferas_rotores.len();
            let q = rotor.rotacao(0.0);
            let giro_abs = rotor.giro.abs();
            for f in 0..rotor.formas.len() {
                let (centro, raio) = rotor.esfera_envolvente_com_rotacao(f, q);
                let varrido = if giro_abs > 0.0 {
                    let d = centro - rotor.origem;
                    let ao_eixo = (d - rotor.eixo * d.dot(rotor.eixo)).length();
                    giro_abs * (ao_eixo + raio) * dt
                } else {
                    0.0
                };
                self.esferas_rotores.push((centro, raio, varrido));
            }
            self.faixas_rotores.push((inicio, self.esferas_rotores.len()));
        }

        let g_dt2_margem = g * dt * dt + MARGEM_DE_ALCANCE;
        let dobro_fronteira = 2.0 * v_fronteira;
        for k in 0..n {
            let b = &self.balls[k];
            let pos = b.kin.pos;
            let raio_bola = b.profile.radius;
            let v = if b.kin.is_sleeping { 0.0 } else { b.kin.vel.length() };
            let deslocamento = (v + dobro_fronteira) * dt + g_dt2_margem;
            let (contatos, n_contatos) = &self.contatos_fronteira[k];
            let contatos_ativos = &contatos[..*n_contatos];
            let perto = &mut self.formas_perto[k];
            perto.1 = 0;
            let zona = self.fronteiras.zona_da_bola(pos);

            let mut tentar = |id: FormaId, incluir: bool| {
                if incluir && perto.1 < MAX_FORMAS_PERTO {
                    perto.0[perto.1] = id;
                    perto.1 += 1;
                }
            };

            if self.fronteiras.casca.is_some() {
                let id = FormaId::Casca;
                let tocando = contatos_ativos.iter().any(|c| c.forma == id);
                tentar(id, tocando || self.fronteiras.ao_alcance(id, pos, raio_bola, deslocamento, dt));
            }
            for j in 0..self.fronteiras.janelas.len() {
                let id = FormaId::Janela(j);
                let tocando = contatos_ativos.iter().any(|c| c.forma == id);
                tentar(id, tocando || self.fronteiras.ao_alcance(id, pos, raio_bola, deslocamento, dt));
            }
            for (r, rotor) in self.fronteiras.rotores.iter().enumerate() {
                let na_zona = rotor.zona & zona != 0;
                let tem_contato_no_rotor =
                    contatos_ativos.iter().any(|c| matches!(c.forma, FormaId::Rotor(rr, _) if rr == r));
                if !na_zona && !tem_contato_no_rotor {
                    continue;
                }
                let (ini, fim) = self.faixas_rotores[r];
                for (f, &(centro, raio, varrido)) in self.esferas_rotores[ini..fim].iter().enumerate() {
                    let id = FormaId::Rotor(r, f);
                    let tocando = tem_contato_no_rotor && contatos_ativos.iter().any(|c| c.forma == id);
                    let ao_alcance = if na_zona && !tocando {
                        let lim = raio + raio_bola + deslocamento + varrido;
                        (pos - centro).length_squared() < lim * lim
                    } else {
                        false
                    };
                    tentar(id, tocando || ao_alcance);
                }
            }
            if self.fronteiras.tambor.is_some() {
                let na_zona = ZONA_CAMARA & zona != 0;
                for id in [FormaId::Tambor, FormaId::TamborFrente] {
                    let tocando = contatos_ativos.iter().any(|c| c.forma == id);
                    tentar(id, tocando || (na_zona && self.fronteiras.ao_alcance(id, pos, raio_bola, deslocamento, dt)));
                }
            }
            for (t, tubo) in self.fronteiras.tubos.iter().enumerate() {
                let id = FormaId::Tubo(t);
                let tocando = contatos_ativos.iter().any(|c| c.forma == id);
                let na_zona = tubo.zona & zona != 0;
                tentar(id, tocando || (na_zona && self.fronteiras.ao_alcance(id, pos, raio_bola, deslocamento, dt)));
            }
            for (p, placa) in self.fronteiras.placas.iter().enumerate() {
                let id = FormaId::Placa(p);
                let tocando = contatos_ativos.iter().any(|c| c.forma == id);
                let na_zona = placa.zona & zona != 0;
                tentar(id, tocando || (na_zona && self.fronteiras.ao_alcance(id, pos, raio_bola, deslocamento, dt)));
            }

            if fronteiras_movem && perto.1 > 0 && self.balls[k].kin.is_sleeping {
                self.balls[k].kin.is_sleeping = false;
                self.dormindo_pela_cena[k] = false;
                self.calma[k] = 0.0;
            }
        }
    }

    /// Integra uma ilha no subpasso em micro-passos Velocity-Verlet: planos de cada bola (com a
    /// mola tangencial da cena), fronteiras (com a velocidade da superfície) e pares, a força de
    /// cada par igual e oposta nas duas bolas. A aerodinâmica fica constante no subpasso, como na
    /// janela de corpos (TASK-RF-003). O micro-passo sai do menor tempo de contato típico dos
    /// perfis da ilha (`micro_passos_por_contato` por contato, DIR-ADR-006-01).
    fn integrar_ilha(
        &mut self,
        membros: &[usize],
        pares_da_ilha: &[(usize, usize, usize)],
        dt: f64,
        stats: &mut SceneStepStats,
    ) {
        let n_sub = if self.micro_passos_por_contato > 0 {
            let t_contato = membros
                .iter()
                .map(|&k| self.balls[k].profile.typical_contact_time)
                .fold(f64::INFINITY, f64::min);
            ((dt * self.micro_passos_por_contato as f64 / t_contato).ceil() as usize).clamp(8, 64)
        } else {
            ((dt / MICRO_PASSO_NOMINAL).ceil() as usize).clamp(8, 64)
        };
        let dt_micro = dt / (n_sub as f64);
        let Self {
            balls,
            planes,
            env,
            pares,
            dormindo_pela_cena,
            tocou,
            contatos,
            tangente_dos_planos,
            molas,
            aero_linear,
            aero_angular,
            forca,
            torque,
            alavanca,
            v_meia,
            fronteiras,
            contatos_fronteira,
            formas_perto,
            rotacoes_rotores,
            geom_pares,
            inv_mass,
            inv_inertia,
            m_eff_t,
            ..
        } = self;
        let g = env.gravity;
        let tem_planos = !planes.is_empty();

        for &k in membros {
            let b = &mut balls[k];
            b.gpu.decay(b.profile.radius as f32, dt as f32);
            b.kin.is_sleeping = false;
            b.kin.is_grounded = false;
            dormindo_pela_cena[k] = false;
            let im = 1.0 / b.profile.mass;
            let ii = 1.0 / b.profile.inertia;
            inv_mass[k] = im;
            inv_inertia[k] = ii;
            m_eff_t[k] = 1.0 / (im + (b.profile.radius * b.profile.radius) * ii);
            let aero = evaluate_aerodynamics(&b.profile, &b.kin, &mut b.cond, env, dt);
            aero_linear[k] = (aero.drag_force + aero.magnus_force + aero.wake_force) * im;
            aero_angular[k] = aero.spin_decay_torque * ii;
            molas[k] = ContactSpring::of(&b.profile, &b.cond);
            if tem_planos {
                // Planos que deixaram de existir saem do contato, como no passo de uma bola.
                let mut lista = b.cond.contacts;
                let mut count = 0;
                for c in 0..b.cond.contact_count {
                    if lista[c].plane_idx < planes.len() {
                        lista[count] = lista[c];
                        count += 1;
                    }
                }
                contatos[k] = (lista, count);
            } else {
                contatos[k].1 = 0;
            }
        }

        for passo in 0..n_sub {
            let tau = passo as f64 * dt_micro;
            rotacoes_rotores.clear();
            for rotor in &fronteiras.rotores {
                rotacoes_rotores.push(rotor.rotacao(tau));
            }
            for &k in membros {
                let b = &mut balls[k];
                if tem_planos {
                    let (lista, count) = &mut contatos[k];
                    release_separated_contacts(&b.profile, &mut b.kin, &mut b.cond, planes, lista, count);
                    join_touched_planes(&b.profile, &b.kin, &mut b.cond, planes, lista, count);
                }
                atualizar_contatos_com_fronteiras(
                    fronteiras,
                    rotacoes_rotores,
                    b,
                    &mut contatos_fronteira[k],
                    &formas_perto[k],
                    tau,
                );
            }
            // Pares: o contato começa quando as bolas se sobrepõem e termina quando, separadas,
            // elas se afastam. Rejeição rápida por distância ao quadrado para pares inativos e
            // reaproveitamento de `(normal, sobreposicao)` na primeira metade.
            for (p, &(i, j, idx)) in pares_da_ilha.iter().enumerate() {
                let (bi, bj) = (&balls[i], &balls[j]);
                let estado = &mut pares[idx];
                let d = bj.kin.pos - bi.kin.pos;
                let r_sum = bi.profile.radius + bj.profile.radius;
                let d_sq = d.length_squared();
                if (!estado.ativo && d_sq >= r_sum * r_sum) || d_sq < 1e-24 {
                    geom_pares[p].2 = false;
                    continue;
                }
                let dist = d_sq.sqrt();
                let normal = d * (1.0 / dist);
                let sobreposicao = r_sum - dist;
                if estado.ativo {
                    let v_n = (bj.kin.vel - bi.kin.vel).dot(normal);
                    if sobreposicao <= 0.0 && v_n >= 0.0 && estado.duracao > 0.0 {
                        estado.encerrar(v_n);
                    }
                } else if sobreposicao > 0.0 {
                    estado.iniciar(PairSpring::new(&bi.profile, &bi.cond, &bj.profile, &bj.cond));
                }
                geom_pares[p] = (normal, sobreposicao, estado.ativo);
            }

            // Primeira metade: forças nas posições atuais.
            for &k in membros {
                let b = &balls[k];
                if tem_planos {
                    let (lista, count) = &mut contatos[k];
                    (forca[k], torque[k]) = plane_forces_first_half(
                        &b.profile,
                        &b.kin,
                        &b.cond,
                        planes,
                        &mut lista[..*count],
                        &molas[k],
                        g,
                        m_eff_t[k],
                        dt_micro,
                        &mut tangente_dos_planos[k],
                        true,
                    );
                } else {
                    forca[k] = DVec3::ZERO;
                    torque[k] = DVec3::ZERO;
                }
                let (lista_f, n_f) = &mut contatos_fronteira[k];
                for c in lista_f[..*n_f].iter_mut() {
                    let toque = c.toque_atual;
                    let (f, t) = fronteira_primeira_metade(b, &molas[k], &toque, c, g, m_eff_t[k], dt_micro);
                    forca[k] += f;
                    torque[k] += t;
                }
            }
            for (p, &(i, j, idx)) in pares_da_ilha.iter().enumerate() {
                tocou[p] = false;
                let (normal, sobreposicao, ativo) = geom_pares[p];
                if !ativo {
                    continue;
                }
                let (a, b) = (bola(balls, i), bola(balls, j));
                if let Some(f) = pair_forces_first_half_com_geometria(&a, &b, &mut pares[idx], normal, sobreposicao, dt_micro) {
                    tocou[p] = true;
                    forca[i] += f.forca_na_1;
                    forca[j] -= f.forca_na_1;
                    torque[i] += f.freio_na_1;
                    torque[j] -= f.freio_na_1;
                    alavanca[i] += f.alavanca_1;
                    alavanca[j] += f.alavanca_2;
                }
            }

            // Posição e meia velocidade; o giro recebe a primeira metade do torque dos pares.
            for &k in membros {
                let b = &mut balls[k];
                let a_0 = forca[k] * inv_mass[k] + g + aero_linear[k];
                let alpha_0 = torque[k] * inv_inertia[k] + aero_angular[k];
                b.kin.pos += b.kin.vel * dt_micro + a_0 * (0.5 * dt_micro * dt_micro);
                v_meia[k] = b.kin.vel + a_0 * (0.5 * dt_micro);
                b.kin.omega += alpha_0 * dt_micro + alavanca[k] * (0.5 * dt_micro * inv_inertia[k]);
                b.kin.rot = b.kin.rot.integrate_angular_velocity(b.kin.omega, dt_micro);
                alavanca[k] = DVec3::ZERO;
            }

            // Segunda metade: força normal nas novas posições, tangencial da primeira metade.
            let tau_fim = tau + dt_micro;
            rotacoes_rotores.clear();
            for rotor in &fronteiras.rotores {
                rotacoes_rotores.push(rotor.rotacao(tau_fim));
            }
            for &k in membros {
                let b = &mut balls[k];
                if tem_planos {
                    let (lista, count) = &mut contatos[k];
                    forca[k] = plane_forces_second_half(
                        &b.profile,
                        &b.kin,
                        &b.cond,
                        &mut b.gpu,
                        planes,
                        &mut lista[..*count],
                        &molas[k],
                        g,
                        v_meia[k],
                        dt_micro,
                        &tangente_dos_planos[k],
                    );
                } else {
                    forca[k] = DVec3::ZERO;
                }
                let (lista_f, n_f) = &mut contatos_fronteira[k];
                for c in lista_f[..*n_f].iter_mut() {
                    let toque = fronteiras.toque_com_rotacoes(c.forma, rotacoes_rotores, b.kin.pos, b.profile.radius, tau_fim);
                    forca[k] += fronteira_segunda_metade(b, &molas[k], &toque, c, g, v_meia[k], dt_micro);
                    b.gpu.register_contact(toque.normal, b.profile.radius, toque.profundidade.max(0.0));
                }
            }
            for (p, &(i, j, idx)) in pares_da_ilha.iter().enumerate() {
                if !tocou[p] {
                    continue;
                }
                let (a, b) = (bola(balls, i), bola(balls, j));
                let f = pair_force_second_half(&a, &b, &mut pares[idx], v_meia[i], v_meia[j]);
                forca[i] += f.forca_na_1;
                forca[j] -= f.forca_na_1;
                alavanca[i] += f.alavanca_1;
                alavanca[j] += f.alavanca_2;
                let (ri, rj) = (balls[i].profile.radius, balls[j].profile.radius);
                balls[i].gpu.register_contact(-f.normal, ri, f.deformacao_1);
                balls[j].gpu.register_contact(f.normal, rj, f.deformacao_2);
            }
            for &k in membros {
                let b = &mut balls[k];
                b.kin.vel = v_meia[k] + (forca[k] * inv_mass[k] + g + aero_linear[k]) * (0.5 * dt_micro);
                b.kin.omega += alavanca[k] * (0.5 * dt_micro * inv_inertia[k]);
                alavanca[k] = DVec3::ZERO;
            }

            if tem_planos {
                for &k in membros {
                    let b = &mut balls[k];
                    let (lista, count) = &mut contatos[k];
                    release_separated_contacts(&b.profile, &mut b.kin, &mut b.cond, planes, lista, count);
                }
            }
        }

        for &k in membros {
            let (lista, count) = contatos[k];
            balls[k].cond.contacts = lista;
            balls[k].cond.contact_count = count;
        }
        stats.micro_passos += n_sub;
        stats.pares_em_contato += pares_da_ilha.iter().filter(|&&(_, _, idx)| pares[idx].ativo).count();
        stats.contatos_com_fronteiras += membros.iter().map(|&k| contatos_fronteira[k].1).sum::<usize>();
    }

    /// Repouso por grupo: a ilha em que toda bola ficou parada por `TEMPO_PARA_DORMIR` dorme
    /// inteira, com a velocidade zerada, e acorda quando outra bola chega ao alcance.
    fn atualizar_repouso(&mut self, membros: &[usize], dt: f64) {
        let mut todas_calmas = true;
        for &k in membros {
            let b = &self.balls[k];
            let parada = b.kin.vel.length() < LIMIAR_DE_REPOUSO
                && b.kin.omega.length() * b.profile.radius < LIMIAR_DE_REPOUSO;
            self.calma[k] = if parada { self.calma[k] + dt } else { 0.0 };
            todas_calmas &= self.calma[k] >= TEMPO_PARA_DORMIR;
        }
        if self.allow_sleep && todas_calmas {
            for &k in membros {
                let kin = &mut self.balls[k].kin;
                kin.vel = DVec3::ZERO;
                kin.omega = DVec3::ZERO;
                kin.is_sleeping = true;
                self.dormindo_pela_cena[k] = true;
            }
        }
    }

    /// Energia cinética de translação e de giro (J).
    pub fn kinetic_energy(&self) -> f64 {
        self.balls
            .iter()
            .map(|b| {
                0.5 * b.profile.mass * b.kin.vel.length_squared()
                    + 0.5 * b.profile.inertia * b.kin.omega.length_squared()
            })
            .sum()
    }

    /// Energia cinética mais a potencial da gravidade (J), sem a elástica dos contatos.
    pub fn total_energy(&self) -> f64 {
        self.kinetic_energy()
            - self.balls.iter().map(|b| b.profile.mass * self.env.gravity.dot(b.kin.pos)).sum::<f64>()
    }

    pub fn linear_momentum(&self) -> DVec3 {
        self.balls.iter().fold(DVec3::ZERO, |p, b| p + b.kin.vel * b.profile.mass)
    }

    /// Momento angular em torno de `about`: orbital mais o giro próprio.
    pub fn angular_momentum(&self, about: DVec3) -> DVec3 {
        self.balls.iter().fold(DVec3::ZERO, |l, b| {
            l + (b.kin.pos - about).cross(b.kin.vel * b.profile.mass) + b.kin.omega * b.profile.inertia
        })
    }
}

/// Resultado do benchmark de CPU do contato entre bolas (`--benchmark-contato`).
#[derive(Debug, Clone, serde::Serialize)]
pub struct ContactBenchmarkReport {
    pub tarefa: &'static str,
    pub bola: &'static str,
    pub bolas: usize,
    pub caixa_m: [f64; 3],
    pub passo_s: f64,
    pub tempo_simulado_s: f64,
    pub tempo_cpu_s: f64,
    pub razao_cpu_por_tempo_simulado: f64,
    pub orcamento_razao: f64,
    pub dentro_do_orcamento: bool,
    pub compilacao: &'static str,
    pub repouso_por_grupo: bool,
    pub chutes: usize,
    pub velocidade_dos_chutes_m_s: [f64; 2],
    pub media_de_pares_em_contato: f64,
    pub maximo_de_pares_em_contato: usize,
    pub media_de_pares_candidatos: f64,
    pub media_de_bolas_em_ilhas: f64,
    pub media_de_ilhas: f64,
    pub micro_passos_por_segundo_simulado: f64,
    pub sobreposicao_maxima_entre_bolas_mm: f64,
    pub bolas_fora_da_caixa: usize,
    pub energia_cinetica_final_j: f64,
    pub observacao: &'static str,
}

/// Gerador determinístico do benchmark, dos testes de cena e das bolas do globo (xorshift64*), sem
/// dependência nova.
pub(crate) struct Sorteio(pub(crate) u64);

impl Sorteio {
    pub(crate) fn uniforme(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64 / (1u64 << 53) as f64;
        lo + (hi - lo) * x
    }
}

/// Benchmark de CPU: 60 bolas de sorteio numa caixa de 0,25 × 0,60 × 0,25 m, 10 s simulados a
/// 240 Hz, com 6 chutes de agitação a cada 0,1 s (1 a 3,6 m/s, a faixa de impacto do globo
/// Stresa) e sem repouso por grupo, que é o pior caso do globo girando. O piso estreito deixa as
/// bolas em 2 a 3 camadas, com contato permanente como no leito de cerca de 8 cm do globo; numa
/// caixa de 0,40 m as 60 bolas cabiam numa camada só e o benchmark media só 7 pares em contato.
/// Mede só o laço da física.
///
/// `relogio` devolve segundos de um relógio monotônico do chamador (o núcleo não lê relógio,
/// DIR-ADR-008-01): no desktop, `Instant`; na web, `performance.now()`.
pub fn run_contact_benchmark(relogio: &dyn Fn() -> f64) -> ContactBenchmarkReport {
    const BOLAS: usize = 60;
    const DT: f64 = 1.0 / 240.0;
    const SEGUNDOS: f64 = 10.0;
    const ORCAMENTO: f64 = 0.5;
    const CHUTE: [f64; 2] = [1.0, 3.6];
    let caixa = [0.25, 0.60, 0.25];
    let perfil = super::profile::CANONICAL_LOTTERY_DRAW;
    let planos = CollisionPlane::room_box(caixa[0], caixa[1], caixa[2], super::solver::SURFACE_RIGID_CONCRETE);
    let mut cena = BallScene::new(&planos, FluidEnvironment::default(), BOLAS);
    cena.allow_sleep = false;
    let mut sorteio = Sorteio(0x5EED_F420_2600);
    for k in 0..BOLAS {
        let (ix, iz, iy) = (k % 4, (k / 4) % 4, k / 16);
        let pos = DVec3::new(
            -0.0825 + 0.055 * ix as f64,
            0.04 + 0.06 * iy as f64,
            -0.0825 + 0.055 * iz as f64,
        );
        let vel = DVec3::new(sorteio.uniforme(-0.5, 0.5), sorteio.uniforme(-0.5, 0.5), sorteio.uniforme(-0.5, 0.5));
        let omega = DVec3::new(sorteio.uniforme(-20.0, 20.0), sorteio.uniforme(-20.0, 20.0), sorteio.uniforme(-20.0, 20.0));
        cena.add_ball(perfil, pos, vel, omega, 1 + k as u64);
    }

    let passos = (SEGUNDOS / DT).round() as usize;
    let passos_entre_chutes = (0.1 / DT).round() as usize;
    let (mut soma_pares, mut max_pares, mut soma_bolas_ilhas, mut soma_ilhas, mut micro) = (0, 0, 0, 0, 0);
    let mut soma_candidatos = 0;
    let mut chutes = 0;
    let mut sobreposicao_maxima: f64 = 0.0;
    let inicio = relogio();
    for passo in 0..passos {
        if passo % passos_entre_chutes == 0 {
            for _ in 0..6 {
                let k = (sorteio.uniforme(0.0, BOLAS as f64) as usize).min(BOLAS - 1);
                let ang = sorteio.uniforme(0.0, 2.0 * std::f64::consts::PI);
                let subida = sorteio.uniforme(0.3, 1.0);
                let lado = (1.0 - subida * subida).sqrt();
                let direcao = DVec3::new(lado * det::cos(ang), subida, lado * det::sin(ang));
                cena.balls[k].kin.vel = direcao * sorteio.uniforme(CHUTE[0], CHUTE[1]);
                cena.wake(k);
                chutes += 1;
            }
        }
        cena.step(DT);
        let s = cena.last_stats;
        soma_pares += s.pares_em_contato;
        soma_candidatos += s.pares_candidatos;
        max_pares = max_pares.max(s.pares_em_contato);
        soma_bolas_ilhas += s.bolas_em_ilhas;
        soma_ilhas += s.ilhas;
        micro += s.micro_passos;
    }
    let tempo_cpu = relogio() - inicio;
    for estado in &cena.pares {
        if estado.contatos_concluidos > 0 || estado.ativo {
            let pico = estado.ultimo.map_or(0.0, |r| r.sobreposicao_maxima).max(estado.sobreposicao_maxima);
            sobreposicao_maxima = sobreposicao_maxima.max(pico);
        }
    }
    let fora = cena
        .balls
        .iter()
        .filter(|b| {
            let p = b.kin.pos;
            p.x.abs() > caixa[0] / 2.0 || p.z.abs() > caixa[2] / 2.0 || p.y < 0.0 || p.y > caixa[1]
        })
        .count();
    let razao = tempo_cpu / SEGUNDOS;
    ContactBenchmarkReport {
        tarefa: "TASK-RF-027",
        bola: perfil.name,
        bolas: BOLAS,
        caixa_m: caixa,
        passo_s: DT,
        tempo_simulado_s: SEGUNDOS,
        tempo_cpu_s: tempo_cpu,
        razao_cpu_por_tempo_simulado: razao,
        orcamento_razao: ORCAMENTO,
        dentro_do_orcamento: razao <= ORCAMENTO,
        compilacao: if cfg!(debug_assertions) { "debug" } else { "release" },
        repouso_por_grupo: cena.allow_sleep,
        chutes,
        velocidade_dos_chutes_m_s: CHUTE,
        media_de_pares_em_contato: soma_pares as f64 / passos as f64,
        maximo_de_pares_em_contato: max_pares,
        media_de_pares_candidatos: soma_candidatos as f64 / passos as f64,
        media_de_bolas_em_ilhas: soma_bolas_ilhas as f64 / passos as f64,
        media_de_ilhas: soma_ilhas as f64 / passos as f64,
        micro_passos_por_segundo_simulado: micro as f64 / SEGUNDOS,
        sobreposicao_maxima_entre_bolas_mm: sobreposicao_maxima * 1e3,
        bolas_fora_da_caixa: fora,
        energia_cinetica_final_j: cena.kinetic_energy(),
        observacao: "Tempo de CPU de um núcleo, só o laço da física; a razão mede quanto do tempo real a física consome.",
    }
}

/// Começa e encerra os contatos da bola com as formas de fronteira, como nos planos: entra quando
/// a bola penetra a forma, sai quando, separada, ela se afasta da superfície.
fn atualizar_contatos_com_fronteiras(
    fronteiras: &Fronteiras,
    rotacoes: &[DQuat],
    b: &SceneBall,
    contatos: &mut ContatosDeFronteira,
    perto: &FormasPerto,
    tau: f64,
) {
    let (lista, n) = contatos;
    let mut i = 0;
    while i < *n {
        let c = &mut lista[i];
        let t = fronteiras.toque_com_rotacoes(c.forma, rotacoes, b.kin.pos, b.profile.radius, tau);
        let v_n = (b.kin.vel - t.velocidade).dot(t.normal);
        if t.profundidade <= 0.0 && v_n >= 0.0 && c.estado.timer > 0.0 {
            lista.copy_within(i + 1..*n, i);
            *n -= 1;
        } else {
            c.toque_atual = t;
            i += 1;
        }
    }
    for &id in &perto.0[..perto.1] {
        if *n == MAX_CONTATOS_FRONTEIRA {
            break;
        }
        if lista[..*n].iter().any(|c| c.forma == id) {
            continue;
        }
        let t = fronteiras.toque_com_rotacoes(id, rotacoes, b.kin.pos, b.profile.radius, tau);
        if t.profundidade > 0.0 {
            lista[*n] = ContatoFronteira {
                forma: id,
                toque_atual: t,
                ..Default::default()
            };
            *n += 1;
        }
    }
}

/// Primeira metade do micro-passo contra uma fronteira: a mesma mola de duas fases e o mesmo
/// suporte do contato com plano, com a velocidade relativa à superfície; o atrito com histórico
/// e o freio de rolamento da cena, com o giro relativo ao da superfície (DIR-ADR-006-01).
fn fronteira_primeira_metade(
    b: &SceneBall,
    mola: &ContactSpring,
    t: &Toque,
    c: &mut ContatoFronteira,
    g: DVec3,
    m_eff_t: f64,
    dt_micro: f64,
) -> (DVec3, DVec3) {
    let p = &b.profile;
    let n = t.normal;
    let v_n = (b.kin.vel - t.velocidade).dot(n);
    let e = &mut c.estado;
    if v_n < 0.0 {
        e.approach_speed = e.approach_speed.max(-v_n);
    }
    let delta = t.profundidade.max(0.0);
    e.max_delta = e.max_delta.max(delta);
    let f_mola = mola.force(p, &t.material, delta, v_n, e.max_delta, e.approach_speed.max(0.1), &b.cond);
    let f_n = f_mola + if delta > 0.0 { support_force(p, g, n) } else { 0.0 };
    e.peak_accel_g = e.peak_accel_g.max(f_mola / p.mass / 9.80665);

    let braco = -n * p.radius;
    let v_c = b.kin.vel + b.kin.omega.cross(braco) - t.velocidade;
    let v_t = v_c - n * v_c.dot(n);
    let k_lin = mola.linear_stiffness_for_load(f_n);
    let mu = 0.5 * (p.kinetic_friction_base + t.material.mu_kinetic);
    let f_t = tangential_spring_force(
        &mut e.tangent_spring_force,
        &mut e.tangent_stiffness,
        n,
        v_t,
        KT_SOBRE_KN * k_lin,
        m_eff_t,
        mu * f_n,
        dt_micro,
    );
    c.f_tangente = f_t;
    let delta_eq = if k_lin > 0.0 { mola.exponent * f_n / k_lin } else { 0.0 };
    let freio = rolling_and_pivot_torque(
        b.kin.omega - t.giro,
        n,
        f_n,
        p.rolling_resistance_base * t.material.rolling_resistance_mult,
        p.radius,
        mu,
        (p.radius * delta_eq).sqrt(),
        p.inertia,
        dt_micro,
    );
    let f = n * f_n + f_t;
    (f, braco.cross(f) + freio)
}

/// Segunda metade do micro-passo contra uma fronteira: força normal na nova posição e na nova
/// pose da peça, com a velocidade de meio passo; atrito da primeira metade.
fn fronteira_segunda_metade(
    b: &SceneBall,
    mola: &ContactSpring,
    t: &Toque,
    c: &mut ContatoFronteira,
    g: DVec3,
    v_meia: DVec3,
    dt_micro: f64,
) -> DVec3 {
    let p = &b.profile;
    let n = t.normal;
    let e = &mut c.estado;
    let delta = t.profundidade.max(0.0);
    e.max_delta = e.max_delta.max(delta);
    let v_n = (v_meia - t.velocidade).dot(n);
    let f_mola = mola.force(p, &t.material, delta, v_n, e.max_delta, e.approach_speed.max(0.1), &b.cond);
    let f_n = f_mola + if delta > 0.0 { support_force(p, g, n) } else { 0.0 };
    e.peak_accel_g = e.peak_accel_g.max(f_mola / p.mass / 9.80665);
    e.timer += dt_micro;
    n * f_n + c.f_tangente
}

fn bola(balls: &[SceneBall], k: usize) -> BallRef<'_> {
    let b = &balls[k];
    BallRef {
        profile: &b.profile,
        kin: &b.kin,
        cond: &b.cond,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ball_contact::{PairRecord, PairSpring};
    use crate::profile::{SpinDecayModel, CANONICAL_LOTTERY_DRAW};
    use crate::solver::{ContactSpring, SURFACE_RIGID_CONCRETE};

    const DT: f64 = 1.0 / 240.0;

    /// Bola de sorteio com restituição constante `e` e sem decaimento de giro no ar, para os
    /// testes contra solução analítica no vácuo.
    fn perfil_vacuo(e: f64) -> BallProfile {
        let mut p = CANONICAL_LOTTERY_DRAW;
        let tabela: &'static [(f64, f64)] = Box::leak(vec![(0.0, e), (100.0, e)].into_boxed_slice());
        p.cor_vs_speed = tabela;
        p.spin_decay_air = SpinDecayModel::ExponentialTimeConstant { tau_sec: 1e12 };
        p
    }

    /// Bola de sorteio com a restituição real, sem decaimento de giro no ar (o vácuo não tem torque
    /// externo, e o momento angular precisa se conservar).
    fn perfil_real_no_vacuo() -> BallProfile {
        let mut p = CANONICAL_LOTTERY_DRAW;
        p.spin_decay_air = SpinDecayModel::ExponentialTimeConstant { tau_sec: 1e12 };
        p
    }

    fn vacuo() -> FluidEnvironment {
        FluidEnvironment {
            air_density: 0.0,
            gravity: DVec3::ZERO,
            ..Default::default()
        }
    }

    fn rodar_ate_separar(cena: &mut BallScene, i: usize, j: usize, t_max: f64) -> PairRecord {
        for _ in 0..(t_max / DT) as usize {
            cena.step(DT);
            if let Some(registro) = cena.pair(i, j).ultimo {
                // Dois subpassos a mais: a bola sai do alcance e volta ao passo isolado.
                cena.step(DT);
                cena.step(DT);
                return registro;
            }
        }
        panic!("o par ({i}, {j}) não registrou contato concluído em {t_max} s");
    }

    fn k_plano(p: &BallProfile) -> f64 {
        ContactSpring::of(p, &BallCondition::from_profile(p, 1)).k_eff
    }

    /// Hertz com amortecimento de duas fases: compressão elástica até δmax, retorno com a força
    /// escalada por e². Devolve (δmax, tempo de contato) para K, m* e velocidade relativa v.
    fn hertz_duas_fases(k_par: f64, m_estrela: f64, v: f64, e: f64) -> (f64, f64) {
        let delta_max = (5.0 * m_estrela * v * v / (4.0 * k_par)).powf(0.4);
        (delta_max, 1.4716 * delta_max / v * (1.0 + 1.0 / e))
    }

    fn rel(medido: f64, esperado: f64) -> f64 {
        (medido - esperado).abs() / esperado.abs()
    }

    #[test]
    fn scene_hertz_impacto_normal_de_duas_esferas_iguais() {
        let e = 0.96;
        let p = perfil_vacuo(e);
        let r = p.radius;
        let v = 0.15;
        let mut cena = BallScene::new(&[], vacuo(), 2);
        let a = cena.add_ball(p, DVec3::new(-r - 0.001, 0.0, 0.0), DVec3::new(v, 0.0, 0.0), DVec3::ZERO, 1);
        let b = cena.add_ball(p, DVec3::new(r + 0.001, 0.0, 0.0), DVec3::new(-v, 0.0, 0.0), DVec3::ZERO, 2);
        let registro = rodar_ate_separar(&mut cena, a, b, 1.0);

        // Hertz de duas esferas iguais: E* da bola tirado da mola contra plano rígido
        // (k = 4/3·E*·√R), E*par = E*/2, R* = R/2, m* = m/2.
        let e_estrela = 3.0 * k_plano(&p) / (4.0 * r.sqrt());
        let k_hertz = 4.0 / 3.0 * (e_estrela / 2.0) * (r / 2.0).sqrt();
        let (delta_h, t_h) = hertz_duas_fases(k_hertz, p.mass / 2.0, 2.0 * v, e);
        println!(
            "δmax {:.4} mm (Hertz {:.4}), contato {:.3} ms (Hertz {:.3}), v depois {:.4} e {:.4} m/s",
            registro.sobreposicao_maxima * 1e3,
            delta_h * 1e3,
            registro.duracao * 1e3,
            t_h * 1e3,
            cena.balls[a].kin.vel.x,
            cena.balls[b].kin.vel.x
        );
        assert!(rel(registro.sobreposicao_maxima, delta_h) < 0.05, "deformação máxima fora de 5% de Hertz");
        assert!(rel(registro.duracao, t_h) < 0.05, "tempo de contato fora de 5% de Hertz");
        assert!(rel(cena.balls[a].kin.vel.x, -e * v) < 0.05, "velocidade da bola A fora de 5%");
        assert!(rel(cena.balls[b].kin.vel.x, e * v) < 0.05, "velocidade da bola B fora de 5%");
    }

    #[test]
    fn scene_varredura_de_restituicao() {
        for e in [0.5, 0.7, 0.85] {
            let p = perfil_vacuo(e);
            let r = p.radius;
            let mut cena = BallScene::new(&[], vacuo(), 2);
            let a = cena.add_ball(p, DVec3::new(-r - 0.002, 0.0, 0.0), DVec3::new(0.5, 0.0, 0.0), DVec3::ZERO, 1);
            let b = cena.add_ball(p, DVec3::new(r + 0.002, 0.0, 0.0), DVec3::new(-0.5, 0.0, 0.0), DVec3::ZERO, 2);
            rodar_ate_separar(&mut cena, a, b, 1.0);
            let e_medido = (cena.balls[b].kin.vel.x - cena.balls[a].kin.vel.x) / 1.0;
            println!("e alvo {e:.2}, medido {e_medido:.4}");
            assert!((e_medido - e).abs() <= 0.02, "restituição {e_medido:.4} longe de {e}");
        }
    }

    #[test]
    fn scene_obliquo_simetrico_com_giro_oposto_nao_desliza() {
        // ω_B = −ω_A em torno de um eixo perpendicular à linha dos centros: as superfícies andam
        // juntas no ponto de contato, e nenhuma força tangencial aparece.
        let p = perfil_vacuo(0.85);
        let r = p.radius;
        let w = DVec3::new(0.0, 0.0, 40.0);
        let mut cena = BallScene::new(&[], vacuo(), 2);
        let a = cena.add_ball(p, DVec3::new(-r - 0.001, 0.0, 0.0), DVec3::new(0.6, 0.0, 0.0), w, 1);
        let b = cena.add_ball(p, DVec3::new(r + 0.001, 0.0, 0.0), DVec3::new(-0.6, 0.0, 0.0), -w, 2);
        rodar_ate_separar(&mut cena, a, b, 1.0);
        let (ba, bb) = (&cena.balls[a].kin, &cena.balls[b].kin);
        println!("v_t {:.3e} {:.3e}, ω {:.4} {:.4}", ba.vel.y, bb.vel.y, ba.omega.z, bb.omega.z);
        assert!(ba.vel.y.abs() < 1e-9 && bb.vel.y.abs() < 1e-9, "velocidade tangencial final não nula");
        assert!(ba.vel.x < 0.0 && bb.vel.x > 0.0, "as bolas não voltaram");
        // Só a resistência ao rolamento mexe no giro: c_rr·F·R* ao longo do contato.
        assert!(rel(ba.omega.z, 40.0) < 0.02 && rel(bb.omega.z, -40.0) < 0.02, "giro mudou além do rolamento");
        assert!((ba.omega.z + bb.omega.z).abs() < 1e-9, "giros deixaram de ser opostos");
    }

    #[test]
    fn scene_obliquo_simetrico_com_giro_igual_desliza_por_coulomb() {
        // Giros iguais: as superfícies deslizam no contato o tempo todo (ωR grande). O impulso
        // tangencial é μ vezes o normal, e cada bola sai com v_t = μ(1+e)v_n.
        let e = 0.96;
        let p = perfil_vacuo(e);
        let r = p.radius;
        let v_n = 0.5;
        let w = DVec3::new(0.0, 0.0, 300.0);
        let mut cena = BallScene::new(&[], vacuo(), 2);
        let a = cena.add_ball(p, DVec3::new(-r - 0.001, 0.0, 0.0), DVec3::new(v_n, 0.0, 0.0), w, 1);
        let b = cena.add_ball(p, DVec3::new(r + 0.001, 0.0, 0.0), DVec3::new(-v_n, 0.0, 0.0), w, 2);
        let l_antes = cena.angular_momentum(DVec3::ZERO);
        rodar_ate_separar(&mut cena, a, b, 1.0);
        let mu = p.kinetic_friction_base;
        let esperado = mu * (1.0 + e) * v_n;
        let (va, vb) = (cena.balls[a].kin.vel, cena.balls[b].kin.vel);
        let l_depois = cena.angular_momentum(DVec3::ZERO);
        println!("v_t {:.4} {:.4} (Coulomb {:.4}), L {:?} -> {:?}", va.y, vb.y, esperado, l_antes, l_depois);
        assert!(rel(va.y.abs(), esperado) < 0.05 && rel(vb.y.abs(), esperado) < 0.05, "fora do regime de Coulomb");
        assert!((va.y + vb.y).abs() < 1e-12, "impulso tangencial não é igual e oposto");
        assert!(cena.linear_momentum().length() < 1e-12, "momento linear não se conservou");
        let escala = p.mass * v_n * r;
        assert!((l_depois - l_antes).length() < 1e-6 * escala, "momento angular não se conservou");
    }

    /// Perfil da mesma borracha com outro raio e massa: a rigidez contra plano escala com √R
    /// (Hertz), e a inércia com m·R².
    fn perfil_escalado(base: BallProfile, fator_raio: f64, fator_massa: f64) -> BallProfile {
        let mut p = base;
        p.radius *= fator_raio;
        p.area *= fator_raio * fator_raio;
        p.mass *= fator_massa;
        p.inertia = p.inertia_factor * p.mass * p.radius * p.radius;
        if let crate::profile::DeformationModel::ElastomerPowerLaw { ref mut k_ref, .. } = p.deformation {
            *k_ref *= fator_raio.sqrt();
        }
        p
    }

    #[test]
    fn scene_esferas_de_tamanhos_diferentes() {
        let e = 0.96;
        let pa = perfil_vacuo(e);
        let pb = perfil_escalado(pa, 2.0, 8.0);
        let (ra, rb) = (pa.radius, pb.radius);
        let mola = PairSpring::new(
            &pa,
            &BallCondition::from_profile(&pa, 1),
            &pb,
            &BallCondition::from_profile(&pb, 2),
        );
        // Hertz de dois corpos do mesmo material: E*par = E*/2, R* = R₁R₂/(R₁+R₂).
        let e_estrela = 3.0 * k_plano(&pa) / (4.0 * ra.sqrt());
        let r_estrela = ra * rb / (ra + rb);
        let k_hertz = 4.0 / 3.0 * (e_estrela / 2.0) * r_estrela.sqrt();
        let (k_par, n_par) = mola.constante_e_expoente();
        assert!(rel(k_par, k_hertz) < 1e-9 && (n_par - 1.5).abs() < 1e-12, "lei do par não é a de Hertz");

        let (va, vb) = (0.4, -0.1);
        let mut cena = BallScene::new(&[], vacuo(), 2);
        let a = cena.add_ball(pa, DVec3::new(-ra - 0.001, 0.0, 0.0), DVec3::new(va, 0.0, 0.0), DVec3::ZERO, 1);
        let b = cena.add_ball(pb, DVec3::new(rb + 0.001, 0.0, 0.0), DVec3::new(vb, 0.0, 0.0), DVec3::ZERO, 2);
        let p_antes = cena.linear_momentum();
        let registro = rodar_ate_separar(&mut cena, a, b, 1.0);
        let (ma, mb) = (pa.mass, pb.mass);
        let m_estrela = ma * mb / (ma + mb);
        let (delta_h, t_h) = hertz_duas_fases(k_hertz, m_estrela, va - vb, e);
        let va_esp = (ma * va + mb * vb - mb * e * (va - vb)) / (ma + mb);
        let vb_esp = (ma * va + mb * vb + ma * e * (va - vb)) / (ma + mb);
        let (va_med, vb_med) = (cena.balls[a].kin.vel.x, cena.balls[b].kin.vel.x);
        println!(
            "δmax {:.4} mm (Hertz {:.4}), contato {:.3} ms (Hertz {:.3}), v {:.4} {:.4} (esperado {:.4} {:.4})",
            registro.sobreposicao_maxima * 1e3,
            delta_h * 1e3,
            registro.duracao * 1e3,
            t_h * 1e3,
            va_med,
            vb_med,
            va_esp,
            vb_esp
        );
        assert!(rel(registro.sobreposicao_maxima, delta_h) < 0.05, "deformação máxima fora de 5%");
        assert!(rel(registro.duracao, t_h) < 0.05, "tempo de contato fora de 5%");
        assert!(rel(va_med, va_esp) < 0.05 && rel(vb_med, vb_esp) < 0.05, "velocidades fora de 5%");
        assert!((cena.linear_momentum() - p_antes).length() < 1e-12, "momento linear não se conservou");
    }

    #[test]
    fn scene_parceiro_pesado_devolve_e_vezes_v() {
        let e = 0.85;
        let pa = perfil_vacuo(e);
        let mut pb = pa;
        pb.mass *= 1000.0;
        pb.inertia *= 1000.0;
        let r = pa.radius;
        let mut cena = BallScene::new(&[], vacuo(), 2);
        let a = cena.add_ball(pa, DVec3::new(-r - 0.002, 0.0, 0.0), DVec3::new(1.0, 0.0, 0.0), DVec3::ZERO, 1);
        let b = cena.add_ball(pb, DVec3::new(r, 0.0, 0.0), DVec3::ZERO, DVec3::ZERO, 2);
        rodar_ate_separar(&mut cena, a, b, 1.0);
        let v_volta = -cena.balls[a].kin.vel.x + cena.balls[b].kin.vel.x;
        println!("volta relativa {v_volta:.4} (e·v = {e})");
        assert!((v_volta - e).abs() <= 0.02, "o parceiro pesado não devolveu e·v");
    }

    impl Sorteio {
        fn unitario(&mut self) -> DVec3 {
            loop {
                let v = DVec3::new(self.uniforme(-1.0, 1.0), self.uniforme(-1.0, 1.0), self.uniforme(-1.0, 1.0));
                let l = v.length();
                if l > 0.1 && l <= 1.0 {
                    return v * (1.0 / l);
                }
            }
        }
    }

    /// Impactos aleatórios de duas bolas reais no vácuo: devolve, por impacto, (erro do momento
    /// linear, erro do momento angular, energia antes, energia depois), já normalizados.
    fn varredura_aleatoria() -> Vec<(f64, f64, f64, f64)> {
        let p = perfil_real_no_vacuo();
        let r = p.radius;
        let mut sorteio = Sorteio(0x9E37_79B9_7F4A_7C15);
        let mut resultados = Vec::new();
        for k in 0..40 {
            let u = sorteio.unitario();
            let perp = u.cross(sorteio.unitario()).normalize_or_zero();
            let b_impacto = sorteio.uniforme(0.0, 0.9) * 2.0 * r;
            let v_rel = sorteio.uniforme(0.2, 4.0);
            let v_a = sorteio.unitario() * sorteio.uniforme(0.0, 1.0);
            let w_a = sorteio.unitario() * sorteio.uniforme(0.0, 60.0);
            let w_b = sorteio.unitario() * sorteio.uniforme(0.0, 60.0);
            let mut cena = BallScene::new(&[], vacuo(), 2);
            let a = cena.add_ball(p, DVec3::ZERO, v_a, w_a, 1 + k);
            let pos_b = u * (2.0 * r + 0.003) + perp * b_impacto;
            let b = cena.add_ball(p, pos_b, v_a - u * v_rel, w_b, 100 + k);
            let centro = pos_b * 0.5;
            let (p0, l0, e0) = (cena.linear_momentum(), cena.angular_momentum(centro), cena.kinetic_energy());
            rodar_ate_separar(&mut cena, a, b, 1.0);
            let escala_p = p.mass * v_rel;
            let escala_l = p.mass * v_rel * 2.0 * r + p.inertia * 60.0;
            resultados.push((
                (cena.linear_momentum() - p0).length() / escala_p,
                (cena.angular_momentum(centro) - l0).length() / escala_l,
                e0,
                cena.kinetic_energy(),
            ));
        }
        resultados
    }

    #[test]
    fn scene_momento_conservado_em_varredura_aleatoria() {
        let resultados = varredura_aleatoria();
        let pior_p = resultados.iter().map(|r| r.0).fold(0.0, f64::max);
        let pior_l = resultados.iter().map(|r| r.1).fold(0.0, f64::max);
        println!("pior erro relativo: momento linear {pior_p:.2e}, angular {pior_l:.2e}");
        assert!(pior_p < 1e-12, "momento linear não se conservou");
        assert!(pior_l < 1e-6, "momento angular não se conservou");
    }

    #[test]
    fn scene_energia_nunca_cresce() {
        for (k, &(_, _, antes, depois)) in varredura_aleatoria().iter().enumerate() {
            assert!(depois <= antes * (1.0 + 1e-9), "impacto {k}: energia cresceu de {antes} para {depois}");
            assert!(depois < antes, "impacto {k}: o contato não dissipou nada");
        }
    }

    #[test]
    fn scene_pendulo_de_newton() {
        let e = 0.96;
        let p = perfil_vacuo(e);
        let r = p.radius;
        let folga = 0.002;
        let mut cena = BallScene::new(&[], vacuo(), 3);
        for k in 0..3 {
            let x = k as f64 * (2.0 * r + folga);
            let v = if k == 0 { 1.0 } else { 0.0 };
            cena.add_ball(p, DVec3::new(x, 0.0, 0.0), DVec3::new(v, 0.0, 0.0), DVec3::ZERO, 1 + k as u64);
        }
        for _ in 0..240 {
            cena.step(DT);
        }
        let v: Vec<f64> = cena.balls.iter().map(|b| b.kin.vel.x).collect();
        println!("velocidades finais {:.4} {:.4} {:.4}", v[0], v[1], v[2]);
        assert!(v[2] >= 0.9 && v[2] <= 1.0, "a terceira bola não levou o impulso");
        assert!(v[0].abs() < 0.05 && v[1].abs() < 0.05, "as primeiras não pararam");
        assert!((cena.linear_momentum().x - p.mass).abs() < 1e-12, "momento linear não se conservou");
    }

    /// Pirâmide de quatro bolas reais no piso de concreto, com gravidade e ar. Devolve a maior
    /// deriva (m) entre o retrato depois de 2 s e o fim, e a cena.
    fn pilha(segundos: f64, dormir: bool) -> (f64, BallScene) {
        let p = CANONICAL_LOTTERY_DRAW;
        let r = p.radius;
        let mut cena = BallScene::new(&CollisionPlane::flat_ground(SURFACE_RIGID_CONCRETE), FluidEnvironment::default(), 4);
        cena.allow_sleep = dormir;
        let raio_base = 2.0 * r / 3f64.sqrt();
        for k in 0..3 {
            let ang = std::f64::consts::FRAC_PI_2 + k as f64 * 2.0 * std::f64::consts::PI / 3.0;
            cena.add_ball(p, DVec3::new(raio_base * ang.cos(), r, raio_base * ang.sin()), DVec3::ZERO, DVec3::ZERO, 1 + k);
        }
        cena.add_ball(p, DVec3::new(0.0, r + 2.0 * r * (2.0f64 / 3.0).sqrt(), 0.0), DVec3::ZERO, DVec3::ZERO, 9);
        for _ in 0..(2.0 / DT) as usize {
            cena.step(DT);
        }
        let retrato: Vec<DVec3> = cena.balls.iter().map(|b| b.kin.pos).collect();
        for _ in 0..((segundos - 2.0) / DT) as usize {
            cena.step(DT);
        }
        let deriva = cena.balls.iter().zip(&retrato).map(|(b, p0)| (b.kin.pos - *p0).length()).fold(0.0, f64::max);
        (deriva, cena)
    }

    #[test]
    fn scene_pilha_em_repouso_60_s() {
        let (deriva, cena) = pilha(60.0, true);
        let r = CANONICAL_LOTTERY_DRAW.radius;
        println!("deriva {:.4} mm, topo a {:.4} m", deriva * 1e3, cena.balls[3].kin.pos.y);
        assert!(cena.balls[3].kin.pos.y > r + 1.5 * r, "a pilha desmoronou");
        assert!(deriva < 0.001, "a pilha derivou {:.3} mm", deriva * 1e3);
        assert!(cena.balls.iter().all(|b| b.kin.is_sleeping), "a pilha parada não dormiu");
    }

    #[test]
    fn scene_pilha_em_repouso_sem_dormir() {
        let (deriva, cena) = pilha(12.0, false);
        let r = CANONICAL_LOTTERY_DRAW.radius;
        println!("deriva {:.4} mm em 10 s, topo a {:.4} m", deriva * 1e3, cena.balls[3].kin.pos.y);
        assert!(cena.balls[3].kin.pos.y > r + 1.5 * r, "a pilha desmoronou");
        assert!(deriva < 0.001, "a pilha derivou {:.3} mm", deriva * 1e3);
    }

    fn caixa_agitada() -> BallScene {
        let p = CANONICAL_LOTTERY_DRAW;
        let mut cena = BallScene::new(&CollisionPlane::room_box(0.4, 0.6, 0.4, SURFACE_RIGID_CONCRETE), FluidEnvironment::default(), 12);
        let mut sorteio = Sorteio(42);
        for k in 0..12 {
            let pos = DVec3::new(-0.12 + 0.08 * (k % 4) as f64, 0.05 + 0.08 * (k / 4) as f64, sorteio.uniforme(-0.1, 0.1));
            let vel = sorteio.unitario() * sorteio.uniforme(0.5, 3.0);
            cena.add_ball(p, pos, vel, sorteio.unitario() * 20.0, 1 + k);
        }
        cena
    }

    #[test]
    fn scene_determinismo_bit_a_bit() {
        let mut c1 = caixa_agitada();
        let mut c2 = caixa_agitada();
        let mut contatos = 0;
        for _ in 0..480 {
            c1.step(DT);
            c2.step(DT);
            contatos += c1.last_stats.pares_em_contato;
        }
        let bits = |c: &BallScene| -> Vec<u64> {
            c.balls
                .iter()
                .flat_map(|b| {
                    [b.kin.pos, b.kin.vel, b.kin.omega].into_iter().flat_map(|v| [v.x, v.y, v.z]).chain([b.kin.rot.x, b.kin.rot.y, b.kin.rot.z, b.kin.rot.w])
                })
                .map(f64::to_bits)
                .collect()
        };
        assert!(contatos > 0, "a caixa não teve contato entre bolas");
        assert_eq!(bits(&c1), bits(&c2), "duas rodadas iguais divergiram");
    }

    #[test]
    fn scene_bola_isolada_igual_ao_passo_de_uma_bola() {
        let p = CANONICAL_LOTTERY_DRAW;
        let planos = CollisionPlane::room_box(3.0, 3.0, 3.0, SURFACE_RIGID_CONCRETE);
        let env = FluidEnvironment::default();
        let partidas = [
            (DVec3::new(0.0, 1.5, 0.0), DVec3::new(1.2, 0.0, 0.7), DVec3::new(5.0, 20.0, -3.0)),
            (DVec3::new(1.0, 0.8, -1.0), DVec3::new(-2.0, 3.0, 0.5), DVec3::new(-30.0, 0.0, 8.0)),
        ];
        let mut cena = BallScene::new(&planos, env, 2);
        for (k, (pos, vel, w)) in partidas.iter().enumerate() {
            cena.add_ball(p, *pos, *vel, *w, 7 + k as u64);
        }
        let mut sozinhas: Vec<SceneBall> = cena.balls.clone();
        for _ in 0..720 {
            cena.step(DT);
            for b in &mut sozinhas {
                step_single_ball(&b.profile, &mut b.kin, &mut b.cond, &mut b.gpu, &planos, &env, DT, true);
            }
        }
        for (b, s) in cena.balls.iter().zip(&sozinhas) {
            for (x, y) in [(b.kin.pos, s.kin.pos), (b.kin.vel, s.kin.vel), (b.kin.omega, s.kin.omega)] {
                assert_eq!([x.x, x.y, x.z].map(f64::to_bits), [y.x, y.y, y.z].map(f64::to_bits));
            }
            assert_eq!(b.kin.rot.w.to_bits(), s.kin.rot.w.to_bits());
        }
        assert_eq!(cena.last_stats.ilhas, 0, "bolas distantes formaram ilha");
    }
}
