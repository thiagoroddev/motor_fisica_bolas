//! Lei de contato entre duas bolas (TASK-RF-027, DIR-ADR-005-01).
//!
//! Penalidade viscoelástica contínua, como o contato da bola com planos e corpos (D3 do épico
//! TASK-RF-023):
//! - força normal: a mola de duas fases do solver, com as duas bolas compostas como dois corpos
//!   de Hertz (cada uma deforma na proporção da própria flexibilidade);
//! - força tangencial: mola incremental com histórico por par (Mindlin linearizado), limitada por
//!   Coulomb;
//! - torques de rolamento e de pivô, que freiam o giro relativo sem nunca invertê-lo.
//!
//! Fundamento: `docs/Pesquisas/pesquisas-estruturadas/pesquisa-fisica-geral/Pesquisa 12. Contato
//! entre bolas/`.

use super::math::{det, DVec3};
use super::profile::BallProfile;
use super::solver::{return_restitution, BallCondition, BallKinematics, ContactSpring, SURFACE_RIGID_CONCRETE};

/// Razão entre a rigidez tangencial e a normal linearizada (Mindlin, coeficiente de Poisson 0,5).
pub(crate) const KT_SOBRE_KN: f64 = 2.0 / 3.0;
/// Fração do amortecimento crítico da mola tangencial: tira a vibração do agarramento sem frear o
/// deslizamento.
const AMORTECIMENTO_TANGENCIAL: f64 = 0.5;
/// Teto de ω·dt da mola tangencial: acima disso o integrador explícito do micro-passo perde a
/// estabilidade, e a rigidez é limitada a esse valor.
const ESTABILIDADE_TANGENCIAL: f64 = 0.3;

/// Mola tangencial incremental com histórico (Mindlin linearizado, limite de Coulomb).
///
/// A força elástica guardada é girada para o plano tangente atual e cresce com o deslizamento do
/// micro-passo. A rigidez acompanha a maior compressão do contato e não desce na descarga: com
/// rigidez constante, a mola incremental devolve só o que recebeu, sem criar energia. Escalar a
/// força quando a rigidez cai (Thornton) também não cria energia, mas na pilha em repouso a
/// vibração mínima da força normal fazia a mola perder força a cada micro-passo, e a pilha
/// escorregava mais de 1 mm em 10 s. Acima de `mu_fn`, a força é cortada no limite de Coulomb e a
/// mola guarda só o que sustenta o deslizamento. Devolve a força tangencial no corpo cujo ponto de
/// contato desliza a `v_t` (o outro corpo recebe a oposta).
#[expect(
    clippy::too_many_arguments,
    reason = "estado da mola, geometria do contato e constantes do micro-passo"
)]
pub(crate) fn tangential_spring_force(
    forca_elastica: &mut DVec3,
    rigidez_anterior: &mut f64,
    n: DVec3,
    v_t: DVec3,
    k_t: f64,
    massa_tangencial: f64,
    mu_fn: f64,
    dt_micro: f64,
) -> DVec3 {
    let k_max = massa_tangencial * det::powi(ESTABILIDADE_TANGENCIAL / dt_micro, 2);
    let k_t = k_t.max(*rigidez_anterior).min(k_max).max(0.0);
    let anterior = forca_elastica.length();
    let mut f_el = *forca_elastica - n * forca_elastica.dot(n);
    let projetada = f_el.length();
    if projetada > 1e-15 {
        f_el *= anterior / projetada;
    }
    f_el -= v_t * (k_t * dt_micro);
    let c_t = 2.0 * AMORTECIMENTO_TANGENCIAL * (massa_tangencial * k_t).sqrt();
    let mut f_t = f_el - v_t * c_t;
    let limite = mu_fn.max(0.0);
    let modulo = f_t.length();
    if modulo > limite {
        f_t = if modulo > 1e-15 { f_t * (limite / modulo) } else { DVec3::ZERO };
        f_el = f_t;
    }
    *forca_elastica = f_el;
    *rigidez_anterior = k_t;
    f_t
}

/// Torque de resistência ao rolamento (tipo A de Ai et al. 2011, `c_rr·F·R`) e de pivô
/// (`3π/16·μ·F·a`, com `a` o raio da área de contato) sobre o giro relativo `w_rel`, no corpo que
/// gira a `w_rel` em relação ao outro. Cada parcela é limitada ao que zera o giro num micro-passo,
/// para nunca inverter o sentido.
#[expect(
    clippy::too_many_arguments,
    reason = "giro relativo, carga, coeficientes e constantes do micro-passo"
)]
pub(crate) fn rolling_and_pivot_torque(
    w_rel: DVec3,
    n: DVec3,
    f_n: f64,
    c_rr: f64,
    r_efetivo: f64,
    mu: f64,
    raio_contato: f64,
    inercia_efetiva: f64,
    dt_micro: f64,
) -> DVec3 {
    if f_n <= 0.0 {
        return DVec3::ZERO;
    }
    let w_pivo = n * w_rel.dot(n);
    let w_rol = w_rel - w_pivo;
    let freio = |w: DVec3, torque_max: f64| {
        let modulo = w.length();
        if modulo < 1e-12 {
            return DVec3::ZERO;
        }
        let torque = torque_max.min(inercia_efetiva * modulo / dt_micro);
        -w * (torque / modulo)
    };
    freio(w_rol, c_rr * f_n * r_efetivo)
        + freio(w_pivo, 3.0 * std::f64::consts::PI / 16.0 * mu * f_n * raio_contato)
}

/// Mola normal do par: força elástica em função da sobreposição total δ = R₁ + R₂ − d.
///
/// Cada bola tem a lei calibrada contra plano rígido, `F = k δⁿ (1 + 1,6 s + 4,5 s²)`. Em Hertz,
/// a indentação de cada corpo é proporcional à flexibilidade dele, `cᵢ = Rᵢ^(nᵢ−1)/kᵢ` (para
/// n = 1,5 é 3/(4E*ᵢ)), e o par vale `K = R*^(n−1)/(c₁ + c₂)`. Duas bolas iguais dão
/// `K = k/2ⁿ`, o mesmo que dividir δ ao meio; uma bola contra corpo rígido volta à lei do plano.
#[derive(Debug, Clone, Copy, Default)]
pub struct PairSpring {
    k: f64,
    n: f64,
    /// Fração de δ que fica na bola 1
    fracao_1: f64,
    /// s = a·δ, o amassamento relativo médio ponderado pela flexibilidade
    a_amassamento: f64,
}

impl PairSpring {
    pub fn new(p1: &BallProfile, c1: &BallCondition, p2: &BallProfile, c2: &BallCondition) -> Self {
        let s1 = ContactSpring::of(p1, c1);
        let s2 = ContactSpring::of(p2, c2);
        let flex_1 = det::powf(p1.radius, s1.exponent - 1.0) / s1.k_eff;
        let flex_2 = det::powf(p2.radius, s2.exponent - 1.0) / s2.k_eff;
        let n = 0.5 * (s1.exponent + s2.exponent);
        let r_estrela = p1.radius * p2.radius / (p1.radius + p2.radius);
        let fracao_1 = flex_1 / (flex_1 + flex_2);
        let fracao_2 = 1.0 - fracao_1;
        Self {
            k: det::powf(r_estrela, n - 1.0) / (flex_1 + flex_2),
            n,
            fracao_1,
            a_amassamento: fracao_1 * fracao_1 / p1.radius + fracao_2 * fracao_2 / p2.radius,
        }
    }

    /// Deformação de cada bola na sobreposição total `delta`.
    pub fn deformacoes(&self, delta: f64) -> (f64, f64) {
        let d = delta.max(0.0);
        (d * self.fracao_1, d * (1.0 - self.fracao_1))
    }

    /// Força elástica e rigidez dF/dδ na sobreposição total `delta`.
    pub fn forca_e_rigidez(&self, delta: f64) -> (f64, f64) {
        if delta <= 0.0 {
            return (0.0, 0.0);
        }
        let s_livre = self.a_amassamento * delta;
        let s = s_livre.min(0.65);
        let p = 1.0 + 1.6 * s + 4.5 * s * s;
        let dp = if s_livre < 0.65 { (1.6 + 9.0 * s) * self.a_amassamento } else { 0.0 };
        let d_n1 = if (self.n - 1.5).abs() < 1e-12 {
            delta.sqrt()
        } else {
            det::powf(delta, self.n - 1.0)
        };
        (self.k * d_n1 * delta * p, self.k * d_n1 * (self.n * p + delta * dp))
    }

    /// Constante K e expoente n da lei do par, para comparar com Hertz.
    pub fn constante_e_expoente(&self) -> (f64, f64) {
        (self.k, self.n)
    }

    /// Fração de δ que fica na bola 1, que pondera a restituição do par.
    pub fn fracao_da_bola_1(&self) -> f64 {
        self.fracao_1
    }
}

/// Registro do último contato concluído entre as duas bolas (telemetria e testes).
#[derive(Debug, Clone, Copy, Default)]
pub struct PairRecord {
    pub duracao: f64,
    pub sobreposicao_maxima: f64,
    pub velocidade_de_aproximacao: f64,
    pub velocidade_de_separacao: f64,
    pub forca_normal_maxima: f64,
}

/// Estado de um par de bolas, guardado em memória fixa da cena.
#[derive(Debug, Clone, Copy, Default)]
pub struct PairState {
    pub ativo: bool,
    pub mola: PairSpring,
    /// Força elástica da mola tangencial (histórico do agarramento)
    pub forca_elastica_tangencial: DVec3,
    /// Maior rigidez tangencial do contato (a mola não amolece na descarga)
    pub rigidez_tangencial_anterior: f64,
    /// Força tangencial da primeira metade do micro-passo, reaproveitada na segunda (como nos planos)
    pub forca_tangencial: DVec3,
    pub velocidade_de_aproximacao: f64,
    pub sobreposicao_maxima: f64,
    pub forca_normal_maxima: f64,
    pub duracao: f64,
    /// Restituição de retorno do par, fixada no primeiro micro-passo da fase de retorno
    pub restituicao: Option<f64>,
    pub ultimo: Option<PairRecord>,
    pub contatos_concluidos: u32,
}

impl PairState {
    /// Começa um contato novo, guardando o registro e a contagem dos anteriores.
    pub fn iniciar(&mut self, mola: PairSpring) {
        *self = Self {
            ativo: true,
            mola,
            ultimo: self.ultimo,
            contatos_concluidos: self.contatos_concluidos,
            ..Default::default()
        };
    }

    /// Encerra o contato com a velocidade normal de separação medida.
    pub fn encerrar(&mut self, velocidade_de_separacao: f64) {
        self.ultimo = Some(PairRecord {
            duracao: self.duracao,
            sobreposicao_maxima: self.sobreposicao_maxima,
            velocidade_de_aproximacao: self.velocidade_de_aproximacao,
            velocidade_de_separacao,
            forca_normal_maxima: self.forca_normal_maxima,
        });
        self.contatos_concluidos += 1;
        self.ativo = false;
    }
}

/// Bola vista pelo par: perfil, cinemática e condição.
pub struct BallRef<'a> {
    pub profile: &'a BallProfile,
    pub kin: &'a BallKinematics,
    pub cond: &'a BallCondition,
}

/// O que um par aplica nas duas bolas em meio micro-passo.
///
/// O torque da força no ponto de contato (alavanca) entra no giro em duas metades, como a força
/// entra na velocidade (Velocity-Verlet também no giro): com as duas metades, o momento angular
/// orbital mais o de giro se conserva até a terceira ordem do micro-passo. Com só a primeira
/// metade, o erro ficava em 3·10⁻⁴ do momento trocado num impacto rápido. O freio de rolamento e
/// de pivô é um binário puro (igual e oposto) e entra inteiro na primeira metade.
#[derive(Debug, Clone, Copy, Default)]
pub struct PairForces {
    /// Força na bola 1 (a bola 2 recebe a oposta)
    pub forca_na_1: DVec3,
    /// Torque da força na bola 1 e na bola 2, para meio micro-passo
    pub alavanca_1: DVec3,
    pub alavanca_2: DVec3,
    /// Binário de rolamento e pivô na bola 1 (a bola 2 recebe o oposto), para o micro-passo inteiro
    pub freio_na_1: DVec3,
    /// Normal unitária da bola 1 para a 2 e deformação de cada bola (deformação visual)
    pub normal: DVec3,
    pub deformacao_1: f64,
    pub deformacao_2: f64,
}

/// Braços do centro de cada bola até o ponto de contato comum (raio menos a deformação).
fn bracos(a: &BallRef, b: &BallRef, mola: &PairSpring, n: DVec3, delta: f64) -> (DVec3, DVec3, f64, f64) {
    let (d1, d2) = mola.deformacoes(delta);
    (n * (a.profile.radius - d1), -n * (b.profile.radius - d2), d1, d2)
}

/// Restituição de retorno do par: cada bola devolve a fração e² da energia que guardou, e a
/// energia se divide como a deformação (forças iguais nas duas). Cada bola usa a própria regra do
/// contato com plano (`return_restitution`, superfície neutra), com o ganho por amassamento da sua
/// parte da deformação. Para perfis diferentes é hipótese declarada (Pesquisa 12, G5).
fn restituicao_do_par(a: &BallRef, b: &BallRef, estado: &PairState) -> f64 {
    let v_imp = estado.velocidade_de_aproximacao.max(0.1);
    let (d1, d2) = estado.mola.deformacoes(estado.sobreposicao_maxima);
    let e1 = return_restitution(a.profile, a.cond, &SURFACE_RIGID_CONCRETE, v_imp, d1);
    let e2 = return_restitution(b.profile, b.cond, &SURFACE_RIGID_CONCRETE, v_imp, d2);
    if e1 == e2 {
        return e1;
    }
    let f1 = estado.mola.fracao_da_bola_1();
    (f1 * e1 * e1 + (1.0 - f1) * e2 * e2).sqrt()
}

/// Força normal de duas fases: a elástica na compressão, e² dela no retorno.
fn forca_normal(a: &BallRef, b: &BallRef, estado: &mut PairState, f_elastica: f64, v_n: f64) -> f64 {
    if v_n < 0.0 {
        return f_elastica;
    }
    let e = match estado.restituicao {
        Some(e) => e,
        None => {
            let e = restituicao_do_par(a, b, estado);
            estado.restituicao = Some(e);
            e
        }
    };
    e * e * f_elastica
}

/// Geometria do par: normal unitária da bola 1 para a 2 e a sobreposição total.
pub fn geometria(a: &BallRef, b: &BallRef) -> Option<(DVec3, f64)> {
    let d = b.kin.pos - a.kin.pos;
    let dist = d.length();
    if dist < 1e-12 {
        return None;
    }
    Some((d * (1.0 / dist), a.profile.radius + b.profile.radius - dist))
}

/// Primeira metade do micro-passo de um par em contato: força normal de duas fases, mola
/// tangencial (o histórico avança aqui) e torques de rolamento e de pivô. Devolve `None` se as
/// bolas não se sobrepõem.
pub fn pair_forces_first_half(a: &BallRef, b: &BallRef, estado: &mut PairState, dt_micro: f64) -> Option<PairForces> {
    let (n, delta) = geometria(a, b)?;
    pair_forces_first_half_com_geometria(a, b, estado, n, delta, dt_micro)
}

/// Igual a `pair_forces_first_half`, reaproveitando `(n, delta)` já calculados no mesmo micro-passo.
pub fn pair_forces_first_half_com_geometria(
    a: &BallRef,
    b: &BallRef,
    estado: &mut PairState,
    n: DVec3,
    delta: f64,
    dt_micro: f64,
) -> Option<PairForces> {
    if delta <= 0.0 {
        return None;
    }
    let v_n = (b.kin.vel - a.kin.vel).dot(n); // < 0: aproximando
    if v_n < 0.0 {
        estado.velocidade_de_aproximacao = estado.velocidade_de_aproximacao.max(-v_n);
    }
    estado.sobreposicao_maxima = estado.sobreposicao_maxima.max(delta);
    let (f_elastica, rigidez) = estado.mola.forca_e_rigidez(delta);
    let f_n = forca_normal(a, b, estado, f_elastica, v_n);
    estado.forca_normal_maxima = estado.forca_normal_maxima.max(f_n);
    estado.duracao += dt_micro;

    // Ponto de contato comum: cada bola o alcança pelo próprio braço (raio menos a deformação).
    let (braco_1, braco_2, d1, d2) = bracos(a, b, &estado.mola, n, delta);
    let v_c = (a.kin.vel + a.kin.omega.cross(braco_1)) - (b.kin.vel + b.kin.omega.cross(braco_2));
    let v_t = v_c - n * v_c.dot(n);

    let inv_m_t = 1.0 / a.profile.mass
        + 1.0 / b.profile.mass
        + a.profile.radius * a.profile.radius / a.profile.inertia
        + b.profile.radius * b.profile.radius / b.profile.inertia;
    let mu = 0.5 * (a.profile.kinetic_friction_base + b.profile.kinetic_friction_base);
    let f_t = tangential_spring_force(
        &mut estado.forca_elastica_tangencial,
        &mut estado.rigidez_tangencial_anterior,
        n,
        v_t,
        KT_SOBRE_KN * rigidez,
        1.0 / inv_m_t,
        mu * f_n,
        dt_micro,
    );
    estado.forca_tangencial = f_t;

    let forca_na_1 = -n * f_n + f_t;
    let r_efetivo = a.profile.radius * b.profile.radius / (a.profile.radius + b.profile.radius);
    let freio = rolling_and_pivot_torque(
        a.kin.omega - b.kin.omega,
        n,
        f_n,
        0.5 * (a.profile.rolling_resistance_base + b.profile.rolling_resistance_base),
        r_efetivo,
        mu,
        (r_efetivo * delta).sqrt(),
        1.0 / (1.0 / a.profile.inertia + 1.0 / b.profile.inertia),
        dt_micro,
    );
    Some(PairForces {
        forca_na_1,
        alavanca_1: braco_1.cross(forca_na_1),
        alavanca_2: braco_2.cross(-forca_na_1),
        freio_na_1: freio,
        normal: n,
        deformacao_1: d1,
        deformacao_2: d2,
    })
}

/// Segunda metade do micro-passo: força normal reavaliada na nova posição com a velocidade de
/// meio passo, tangencial reaproveitada da primeira metade, e o torque dela nos braços novos.
/// O freio não entra aqui (`freio_na_1` sai zero).
pub fn pair_force_second_half(
    a: &BallRef,
    b: &BallRef,
    estado: &mut PairState,
    v_meia_1: DVec3,
    v_meia_2: DVec3,
) -> PairForces {
    let Some((n, delta_bruto)) = geometria(a, b) else {
        return PairForces::default();
    };
    let delta = delta_bruto.max(0.0);
    estado.sobreposicao_maxima = estado.sobreposicao_maxima.max(delta);
    let (f_elastica, _) = estado.mola.forca_e_rigidez(delta);
    let f_n = forca_normal(a, b, estado, f_elastica, (v_meia_2 - v_meia_1).dot(n));
    estado.forca_normal_maxima = estado.forca_normal_maxima.max(f_n);
    let (braco_1, braco_2, d1, d2) = bracos(a, b, &estado.mola, n, delta);
    let forca_na_1 = -n * f_n + estado.forca_tangencial;
    PairForces {
        forca_na_1,
        alavanca_1: braco_1.cross(forca_na_1),
        alavanca_2: braco_2.cross(-forca_na_1),
        freio_na_1: DVec3::ZERO,
        normal: n,
        deformacao_1: d1,
        deformacao_2: d2,
    }
}
