//! Regras do desafio da falta por fora da barreira (TASK-RF-022), sem Bevy.
//!
//! Referencial do campo: X para o gol, Y para cima e Z lateral, com +Z à direita de quem cobra.
//! A bola parte da origem. O gol oficial fica deslocado para a esquerda, de modo que a trave de
//! perto esteja a 1,66 m da linha reta da bola, e a barreira cobre essa linha com sobra. O objetivo
//! é passar por fora da barreira e cruzar a linha no ângulo da trave de perto.
//!
//! O passo fixo daqui é o único caminho da física do modo: o jogo, a prévia e os testes chamam a
//! mesma função, e por isso a prévia coincide com o voo.

use crate::physics::{
    interactor::{BallLaunchConfig, InteractorTool},
    math::DVec3,
    profile::{BallProfile, CANONICAL_FOOTBALL},
    solver::{
        BallCondition, BallGpuDeformation, BallKinematics, CollisionPlane, FluidEnvironment,
        SURFACE_NATURAL_TURF, step_ball_with_bodies,
    },
};

use super::campo::{self, Arena};

/// A bola do desafio: futebol de campo oficial.
pub const BOLA: &BallProfile = &CANONICAL_FOOTBALL;
pub const RAIO: f64 = CANONICAL_FOOTBALL.radius;

/// A marca da falta: a bola apoiada na origem.
pub const MARCA: DVec3 = DVec3::new(0.0, RAIO, 0.0);

pub const PASSO_FIXO_HZ: f64 = 240.0;
pub const SUBPASSOS: u32 = 4;
const SUBPASSOS_POR_SEGUNDO: f64 = PASSO_FIXO_HZ * SUBPASSOS as f64;
/// Semente do ruído de esteira: toda cobrança parte dela, para a prévia e o voo coincidirem.
const SEMENTE: u64 = 42;

/// Tempo de voo que ainda se assiste depois do evento que decide a cobrança (s).
const ESPERA_DEPOIS_DO_GOL_S: f64 = 0.9;
const ESPERA_DEPOIS_DO_TOQUE_S: f64 = 2.0;
const ESPERA_DEPOIS_DE_SAIR_S: f64 = 0.5;
/// Nenhuma cobrança fica sem decisão além deste tempo (s).
const TEMPO_MAXIMO_S: f64 = 8.0;
/// Abaixo disto, no chão, a bola conta como parada (m/s).
const VELOCIDADE_DE_PARADA_M_S: f64 = 0.25;
/// Pontos que a prévia guarda no máximo: um segundo de voo.
pub const PONTOS_DA_PREVIA: usize = PASSO_FIXO_HZ as usize;

const fn subpassos_em(segundos: f64) -> u32 {
    (segundos * SUBPASSOS_POR_SEGUNDO) as u32
}

/// Plano das traves, no centro da linha do gol (m à frente da bola).
pub const LINHA_DO_GOL_X: f64 = 20.0;
pub const GOL_LARGURA: f64 = 7.32;
pub const GOL_ALTURA: f64 = 2.44;
/// Centro do gol 2 m à esquerda da linha reta da bola.
pub const GOL_CENTRO_Z: f64 = -2.0;
/// Fundo da rede em repouso, a partir da linha do gol.
pub const GOL_PROFUNDIDADE: f64 = 2.0;
/// Diâmetro das traves e do travessão, igual à largura da linha (IFAB, máximo de 12 cm).
pub const TRAVE_DIAMETRO: f64 = 0.12;
/// Face de dentro da trave de perto, à direita de quem cobra.
pub const TRAVE_DE_PERTO_Z: f64 = GOL_CENTRO_Z + GOL_LARGURA * 0.5;

pub const BARREIRA_X: f64 = 9.15;
pub const BARREIRA_Z_MIN: f64 = -1.0;
/// Ponta da barreira do lado da trave de perto: passa 24 cm da linha reta da bola à trave.
pub const BARREIRA_Z_MAX: f64 = 1.0;
pub const BARREIRA_ALTURA: f64 = 1.85;
pub const BONECOS_DA_BARREIRA: usize = 4;

/// O ângulo: o centro da bola cruza a linha a até 1 m da trave de perto e a até 90 cm do travessão.
pub const ALVO_LARGURA: f64 = 1.0;
pub const ALVO_ALTURA: f64 = 0.9;

/// A prévia mostra só este trecho da trajetória; termina antes da barreira.
pub const ALCANCE_DA_PREVIA_M: f64 = 6.0;

/// Os quatro ajustes do batedor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cobranca {
    /// Graus a partir da linha reta ao gol; positiva abre para a direita (+Z).
    pub direcao_graus: f64,
    pub elevacao_graus: f64,
    pub velocidade_m_s: f64,
    /// Efeito lateral em rpm; positivo curva para a direita (+Z), negativo para a esquerda.
    pub efeito_rpm: f64,
}

impl Cobranca {
    pub const DIRECAO_MAX_GRAUS: f64 = 25.0;
    pub const ELEVACAO_MIN_GRAUS: f64 = 2.0;
    pub const ELEVACAO_MAX_GRAUS: f64 = 35.0;
    pub const VELOCIDADE_MIN_M_S: f64 = 18.0;
    pub const VELOCIDADE_MAX_M_S: f64 = 32.0;
    pub const EFEITO_MAX_RPM: f64 = 800.0;

    /// Mira reta no gol, sem efeito: a primeira cobrança bate na barreira e ensina o problema.
    pub const INICIAL: Self =
        Self { direcao_graus: 0.0, elevacao_graus: 12.0, velocidade_m_s: 24.0, efeito_rpm: 0.0 };

    /// A cobrança dentro dos limites do batedor.
    pub fn limitada(self) -> Self {
        Self {
            direcao_graus: self.direcao_graus.clamp(-Self::DIRECAO_MAX_GRAUS, Self::DIRECAO_MAX_GRAUS),
            elevacao_graus: self.elevacao_graus.clamp(Self::ELEVACAO_MIN_GRAUS, Self::ELEVACAO_MAX_GRAUS),
            velocidade_m_s: self.velocidade_m_s.clamp(Self::VELOCIDADE_MIN_M_S, Self::VELOCIDADE_MAX_M_S),
            efeito_rpm: self.efeito_rpm.clamp(-Self::EFEITO_MAX_RPM, Self::EFEITO_MAX_RPM),
        }
    }

    /// O lançamento direto equivalente no lançador do simulador. Lá a guinada 0° aponta para +Z e
    /// o efeito lateral positivo curva para +Z quando a mira aponta para +X.
    pub fn lancamento(&self) -> BallLaunchConfig {
        BallLaunchConfig {
            spawn_pos: MARCA,
            yaw_deg: 90.0 - self.direcao_graus,
            pitch_deg: self.elevacao_graus,
            speed_m_s: self.velocidade_m_s,
            topspin_rpm: 0.0,
            sidespin_rpm: self.efeito_rpm,
            gyrospin_rpm: 0.0,
            tool: InteractorTool::DirectLaunch,
            ..Default::default()
        }
    }

    /// Onde a mira reta, sem curva nem queda, cruzaria o plano em `x` (m, lateral).
    pub fn lateral_em_linha_reta(&self, x: f64) -> f64 {
        x * self.direcao_graus.to_radians().tan()
    }
}

/// Onde o centro da bola cruzou um plano perpendicular ao campo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cruzamento {
    pub z: f64,
    pub y: f64,
}

/// O que a regra observa de uma cobrança, do chute até a decisão.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Voo {
    /// Subpassos de física desde o chute.
    pub subpassos: u32,
    /// Cruzamento do plano da barreira; ausente se a bola parou nela.
    pub na_barreira: Option<Cruzamento>,
    /// Primeiro cruzamento do plano das traves.
    pub na_linha: Option<Cruzamento>,
    pub velocidade_na_linha: f64,
    pub tocou_barreira: bool,
    pub tocou_trave: bool,
    pub tocou_rede: bool,
    /// A bola inteira passou da linha, entre as traves e abaixo do travessão.
    pub entrou: bool,
    pub altura_maxima: f64,
    /// Subpasso em que o voo encerra, marcado pelo primeiro evento que decide a cobrança.
    encerra_em: Option<u32>,
    pub encerrado: bool,
}

impl Voo {
    /// Acompanha um subpasso: cruzamentos dos planos, toques nos corpos, entrada no gol e decisão.
    fn observar(&mut self, anterior: DVec3, kin: &BallKinematics, arena: &Arena) {
        if self.encerrado {
            return;
        }
        self.subpassos += 1;
        let pos = kin.pos;
        self.altura_maxima = self.altura_maxima.max(pos.y);
        if self.na_barreira.is_none() {
            self.na_barreira = cruzamento(anterior, pos, BARREIRA_X);
        }
        if self.na_linha.is_none()
            && let Some(na_linha) = cruzamento(anterior, pos, LINHA_DO_GOL_X)
        {
            self.na_linha = Some(na_linha);
            self.velocidade_na_linha = kin.vel.length();
        }

        // Só contam os toques de antes da entrada: dentro do gol a bola ainda bate em rede e trave.
        let tocava = self.tocou_barreira || self.tocou_trave;
        if !self.entrou {
            self.tocou_barreira |= arena.tocou(campo::CORPO_BARREIRA);
            self.tocou_trave |= arena.tocou(campo::CORPO_GOL);
        }
        self.tocou_rede |= arena.tocou(campo::CORPO_REDE) || arena.tocou(campo::CORPO_TETO_DA_REDE);
        let entrou_agora = !self.entrou && dentro_do_gol(pos);
        self.entrou |= entrou_agora;

        if entrou_agora {
            self.encerra_em = Some(self.subpassos + subpassos_em(ESPERA_DEPOIS_DO_GOL_S));
        } else if self.encerra_em.is_none() {
            if self.na_linha.is_some_and(|c| !na_moldura_do_gol(c)) {
                self.encerra_em = Some(self.subpassos + subpassos_em(ESPERA_DEPOIS_DE_SAIR_S));
            } else if !tocava && (self.tocou_barreira || self.tocou_trave) {
                self.encerra_em = Some(self.subpassos + subpassos_em(ESPERA_DEPOIS_DO_TOQUE_S));
            }
        }
        let parada = kin.vel.length() < VELOCIDADE_DE_PARADA_M_S && pos.y < RAIO + 0.03;
        let longe = pos.x < -8.0 || pos.x > LINHA_DO_GOL_X + 10.0 || pos.z.abs() > 30.0;
        let prazo = self.encerra_em.unwrap_or(subpassos_em(TEMPO_MAXIMO_S));
        self.encerrado = parada || longe || self.subpassos >= prazo;
    }
}

/// Onde o segmento `de`→`ate` cruza, para a frente, o plano em `x`.
fn cruzamento(de: DVec3, ate: DVec3, x: f64) -> Option<Cruzamento> {
    if !(de.x < x && ate.x >= x) {
        return None;
    }
    let t = (x - de.x) / (ate.x - de.x);
    Some(Cruzamento { z: de.z + (ate.z - de.z) * t, y: de.y + (ate.y - de.y) * t })
}

/// A bola inteira passou da linha e está dentro da rede.
fn dentro_do_gol(pos: DVec3) -> bool {
    pos.x - RAIO >= LINHA_DO_GOL_X + TRAVE_DIAMETRO * 0.5
        && pos.x < LINHA_DO_GOL_X + GOL_PROFUNDIDADE
        && (pos.z - GOL_CENTRO_Z).abs() < GOL_LARGURA * 0.5
        && pos.y < GOL_ALTURA
}

/// O cruzamento da linha ainda alcança a boca do gol ou as traves; fora disto a bola saiu.
fn na_moldura_do_gol(na_linha: Cruzamento) -> bool {
    let alcance = TRAVE_DIAMETRO + RAIO;
    (na_linha.z - GOL_CENTRO_Z).abs() < GOL_LARGURA * 0.5 + alcance && na_linha.y < GOL_ALTURA + alcance
}

/// O piso e o ar do desafio, montados uma vez e emprestados a cada passo.
#[derive(Debug, Clone, Copy)]
pub struct Ambiente {
    pub planos: [CollisionPlane; 1],
    pub ar: FluidEnvironment,
}

impl Default for Ambiente {
    fn default() -> Self {
        Self { planos: CollisionPlane::flat_ground(SURFACE_NATURAL_TURF), ar: FluidEnvironment::default() }
    }
}

/// Põe a bola na marca e aplica a cobrança; a arena e a observação do voo recomeçam.
pub fn chutar(
    cobranca: &Cobranca,
    kin: &mut BallKinematics,
    cond: &mut BallCondition,
    gpu: &mut BallGpuDeformation,
    arena: &mut Arena,
    voo: &mut Voo,
) {
    *cond = BallCondition::from_profile(BOLA, SEMENTE);
    cobranca.lancamento().execute_on_ball(BOLA, kin, cond, gpu);
    arena.repor();
    *voo = Voo::default();
}

/// Devolve a bola parada à marca, à espera da próxima cobrança.
pub fn repor_na_marca(
    kin: &mut BallKinematics,
    cond: &mut BallCondition,
    gpu: &mut BallGpuDeformation,
    arena: &mut Arena,
    voo: &mut Voo,
) {
    *kin = BallKinematics::new(MARCA, DVec3::ZERO, DVec3::ZERO);
    *cond = BallCondition::from_profile(BOLA, SEMENTE);
    *gpu = BallGpuDeformation::default();
    arena.repor();
    *voo = Voo::default();
}

/// Um passo fixo de 1/240 s em quatro subpassos, com a observação do voo a cada subpasso.
pub fn passo_fixo(
    ambiente: &Ambiente,
    kin: &mut BallKinematics,
    cond: &mut BallCondition,
    gpu: &mut BallGpuDeformation,
    arena: &mut Arena,
    voo: &mut Voo,
) {
    let dt = 1.0 / SUBPASSOS_POR_SEGUNDO;
    for _ in 0..SUBPASSOS {
        let anterior = kin.pos;
        arena.antes_do_subpasso(kin);
        step_ball_with_bodies(
            BOLA,
            kin,
            cond,
            gpu,
            &ambiente.planos,
            &mut arena.corpos,
            &ambiente.ar,
            dt,
            true,
        );
        arena.depois_do_subpasso(dt);
        voo.observar(anterior, kin, arena);
    }
}

/// Uma cobrança simulada fora do jogo: a prévia, a sonda e os testes.
#[derive(Debug, Clone)]
pub struct Simulacao {
    pub kin: BallKinematics,
    pub cond: BallCondition,
    pub gpu: BallGpuDeformation,
    pub arena: Arena,
    pub voo: Voo,
    ambiente: Ambiente,
}

impl Simulacao {
    pub fn nova(cobranca: &Cobranca) -> Self {
        let mut sim = Self::com_bola(MARCA, DVec3::ZERO, DVec3::ZERO);
        sim.reiniciar(cobranca);
        sim
    }

    /// A arena com a bola solta num estado qualquer, sem cobrança.
    pub fn com_bola(pos: DVec3, vel: DVec3, omega: DVec3) -> Self {
        Self {
            kin: BallKinematics::new(pos, vel, omega),
            cond: BallCondition::from_profile(BOLA, SEMENTE),
            gpu: BallGpuDeformation::default(),
            arena: Arena::default(),
            voo: Voo::default(),
            ambiente: Ambiente::default(),
        }
    }

    /// Recomeça com outra cobrança, sem alocar.
    pub fn reiniciar(&mut self, cobranca: &Cobranca) {
        chutar(cobranca, &mut self.kin, &mut self.cond, &mut self.gpu, &mut self.arena, &mut self.voo);
    }

    pub fn passo(&mut self) {
        passo_fixo(
            &self.ambiente,
            &mut self.kin,
            &mut self.cond,
            &mut self.gpu,
            &mut self.arena,
            &mut self.voo,
        );
    }
}

/// Simula a cobrança até a decisão.
#[cfg(test)]
pub fn simular(cobranca: &Cobranca) -> Voo {
    let mut sim = Simulacao::nova(cobranca);
    while !sim.voo.encerrado {
        sim.passo();
    }
    sim.voo
}

/// Centro da bola a cada passo fixo, do chute até `ALCANCE_DA_PREVIA_M`. Reaproveita `sim` e `pontos`.
pub fn previa(cobranca: &Cobranca, sim: &mut Simulacao, pontos: &mut Vec<DVec3>) {
    sim.reiniciar(cobranca);
    pontos.clear();
    pontos.push(sim.kin.pos);
    while pontos.len() < PONTOS_DA_PREVIA {
        sim.passo();
        let pos = sim.kin.pos;
        if sim.voo.encerrado || pos.x.hypot(pos.z) > ALCANCE_DA_PREVIA_M {
            break;
        }
        pontos.push(pos);
    }
}

/// Resultado de uma cobrança.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desfecho {
    /// O objetivo: por fora da barreira e no ângulo.
    AnguloPorFora,
    /// No ângulo, mas por cima da barreira.
    AnguloPorCima,
    Gol,
    Trave,
    Barreira,
    Fora,
}

impl Desfecho {
    pub fn cumpre_objetivo(self) -> bool {
        self == Self::AnguloPorFora
    }
}

/// O centro da bola passou ao lado da barreira, com a bola inteira além de uma das pontas.
pub fn passou_por_fora(na_barreira: Cruzamento) -> bool {
    na_barreira.z > BARREIRA_Z_MAX + RAIO || na_barreira.z < BARREIRA_Z_MIN - RAIO
}

/// O centro da bola cruzou a linha dentro do ângulo da trave de perto.
pub fn no_alvo(na_linha: Cruzamento) -> bool {
    desvio_do_alvo(na_linha) == (0.0, 0.0)
}

/// Quanto o cruzamento da linha ficou fora do ângulo, em metros: lateral positivo é para a direita
/// (para o lado da trave de perto) e vertical positivo é para cima. Zero dentro do ângulo.
pub fn desvio_do_alvo(na_linha: Cruzamento) -> (f64, f64) {
    let fora_da_faixa = |valor: f64, minimo: f64, maximo: f64| {
        if valor < minimo {
            valor - minimo
        } else if valor > maximo {
            valor - maximo
        } else {
            0.0
        }
    };
    (
        fora_da_faixa(na_linha.z, TRAVE_DE_PERTO_Z - ALVO_LARGURA, TRAVE_DE_PERTO_Z - RAIO),
        fora_da_faixa(na_linha.y, GOL_ALTURA - ALVO_ALTURA, GOL_ALTURA - RAIO),
    )
}

pub fn classificar(voo: &Voo) -> Desfecho {
    if voo.entrou {
        let limpa = !voo.tocou_barreira && !voo.tocou_trave;
        if limpa && voo.na_linha.is_some_and(no_alvo) {
            return if voo.na_barreira.is_some_and(passou_por_fora) {
                Desfecho::AnguloPorFora
            } else {
                Desfecho::AnguloPorCima
            };
        }
        return Desfecho::Gol;
    }
    if voo.tocou_barreira {
        Desfecho::Barreira
    } else if voo.tocou_trave {
        Desfecho::Trave
    } else {
        Desfecho::Fora
    }
}

/// Estrelas pelo número de cobranças até cumprir o objetivo.
pub fn estrelas(tentativas: u32) -> u8 {
    match tentativas {
        0 => 0,
        1..=3 => 3,
        4..=6 => 2,
        _ => 1,
    }
}

/// Cobrança de referência da sonda do planejamento: aberta à direita, curvando para a esquerda.
#[cfg(test)]
pub(crate) const REFERENCIA: Cobranca =
    Cobranca { direcao_graus: 11.9, elevacao_graus: 15.8, velocidade_m_s: 26.0, efeito_rpm: -500.0 };

#[cfg(test)]
mod tests {
    use super::*;

    fn sem_efeito(direcao_graus: f64, elevacao_graus: f64, velocidade_m_s: f64) -> Cobranca {
        Cobranca { direcao_graus, elevacao_graus, velocidade_m_s, efeito_rpm: 0.0 }
    }

    #[test]
    fn sem_efeito_nao_ha_solucao() {
        // Quem passa por fora da barreira sem força lateral segue reto e cruza a linha longe do
        // ângulo. A grade cobre os dois lados da barreira, da ponta até bem aberto, onde a deriva
        // da bola sem rotação poderia compensar.
        let mut por_fora = 0;
        for velocidade in [22.0, 28.0] {
            for lado in [-1.0, 1.0] {
                for i in 0..=12 {
                    for j in 0..=2 {
                        let cobranca = sem_efeito(
                            lado * (5.5 + 0.5 * f64::from(i)),
                            10.0 + 4.0 * f64::from(j),
                            velocidade,
                        );
                        let voo = simular(&cobranca);
                        assert!(voo.encerrado, "{cobranca:?} não chegou a uma decisão");
                        assert!(
                            !classificar(&voo).cumpre_objetivo(),
                            "{cobranca:?} cumpriu o objetivo sem efeito: {voo:?}"
                        );
                        por_fora +=
                            u32::from(!voo.tocou_barreira && voo.na_barreira.is_some_and(passou_por_fora));
                    }
                }
            }
        }
        // A grade exercita mesmo a passagem por fora, e não só bolas na barreira.
        assert!(por_fora > 60, "só {por_fora} cobranças passaram por fora da barreira");
    }

    #[test]
    fn existe_solucao_por_fora_no_angulo() {
        for desvio_direcao in [-0.25, 0.0, 0.25] {
            for desvio_elevacao in [-0.25, 0.0, 0.25] {
                let cobranca = Cobranca {
                    direcao_graus: REFERENCIA.direcao_graus + desvio_direcao,
                    elevacao_graus: REFERENCIA.elevacao_graus + desvio_elevacao,
                    ..REFERENCIA
                };
                let voo = simular(&cobranca);
                assert_eq!(classificar(&voo), Desfecho::AnguloPorFora, "{cobranca:?} -> {voo:?}");
                // Pela ponta do lado da trave de perto, limpa, e com a bola inteira dentro do gol.
                let na_barreira = voo.na_barreira.expect("não cruzou o plano da barreira");
                assert!(na_barreira.z > BARREIRA_Z_MAX + RAIO, "{na_barreira:?}");
                assert!(!voo.tocou_barreira && !voo.tocou_trave && voo.entrou, "{voo:?}");
                let na_linha = voo.na_linha.expect("não cruzou a linha");
                assert!(
                    na_linha.z < TRAVE_DE_PERTO_Z - RAIO && na_linha.z >= TRAVE_DE_PERTO_Z - ALVO_LARGURA
                );
                assert!(na_linha.y < GOL_ALTURA - RAIO && na_linha.y >= GOL_ALTURA - ALVO_ALTURA);
            }
        }
        // O efeito é o que resolve: a mesma mira sem rotação sai pela direita do gol.
        let reta = Cobranca { efeito_rpm: 0.0, ..REFERENCIA };
        assert_eq!(classificar(&simular(&reta)), Desfecho::Fora);
    }

    #[test]
    fn cada_desfecho_tem_um_caso() {
        // Reto no ângulo: a barreira está no caminho.
        let na_barreira = simular(&sem_efeito(3.15, 12.0, 26.0));
        assert_eq!(classificar(&na_barreira), Desfecho::Barreira, "{na_barreira:?}");
        assert!(na_barreira.tocou_barreira && !na_barreira.entrou);

        // Cobertura: sobe por cima da barreira e cai no ângulo.
        let por_cima = simular(&Cobranca {
            direcao_graus: 8.75,
            elevacao_graus: 23.5,
            velocidade_m_s: 20.0,
            efeito_rpm: -200.0,
        });
        assert_eq!(classificar(&por_cima), Desfecho::AnguloPorCima, "{por_cima:?}");
        let sobre_a_barreira = por_cima.na_barreira.expect("não cruzou o plano da barreira");
        assert!(sobre_a_barreira.y > BARREIRA_ALTURA + RAIO && !passou_por_fora(sobre_a_barreira));

        // Lado aberto do gol, longe do ângulo.
        let gol = simular(&sem_efeito(-8.0, 12.0, 26.0));
        assert_eq!(classificar(&gol), Desfecho::Gol, "{gol:?}");
        assert!(gol.entrou && !gol.tocou_trave && !gol.na_linha.is_some_and(no_alvo));

        // Por cima do travessão.
        let fora = simular(&sem_efeito(-8.0, 25.0, 28.0));
        assert_eq!(classificar(&fora), Desfecho::Fora, "{fora:?}");
        assert!(!fora.entrou && !fora.tocou_trave && !fora.tocou_barreira);

        // Travessão: subindo a mira no lado aberto, o desfecho vai de gol a fora passando pela trave.
        let subida: Vec<(Desfecho, Voo)> = (0..=40)
            .map(|i| simular(&sem_efeito(-8.0, 12.0 + 0.1 * f64::from(i), 26.0)))
            .map(|voo| (classificar(&voo), voo))
            .collect();
        assert_eq!(subida.first().map(|d| d.0), Some(Desfecho::Gol));
        assert_eq!(subida.last().map(|d| d.0), Some(Desfecho::Fora));
        let traves: Vec<usize> = (0..subida.len()).filter(|&i| subida[i].0 == Desfecho::Trave).collect();
        assert!(!traves.is_empty(), "nenhuma elevação acertou o travessão");
        for &i in &traves {
            assert!(subida[i].1.tocou_trave && !subida[i].1.entrou, "{:?}", subida[i].1);
        }
        let primeira_fora = subida.iter().position(|d| d.0 == Desfecho::Fora).unwrap_or(usize::MAX);
        let ultimo_gol = subida.iter().rposition(|d| d.0 == Desfecho::Gol).unwrap_or(0);
        assert!(ultimo_gol < primeira_fora, "gol acima de uma bola por cima do travessão");
        assert!(traves.iter().all(|&i| i < primeira_fora), "trave acima de uma bola por cima do travessão");
    }

    #[test]
    fn simulacao_e_deterministica() {
        let bits = |voo: &Voo| {
            let barreira = voo.na_barreira.expect("não cruzou o plano da barreira");
            let linha = voo.na_linha.expect("não cruzou a linha");
            [barreira.z, barreira.y, linha.z, linha.y, voo.velocidade_na_linha].map(f64::to_bits)
        };
        let primeira = simular(&REFERENCIA);
        assert_eq!(bits(&primeira), bits(&simular(&REFERENCIA)));
        assert_eq!(primeira.subpassos, simular(&REFERENCIA).subpassos);

        // Sem vazamento entre cobranças: a mesma simulação, reaproveitada depois de uma bola na
        // barreira, repete o voo bit a bit.
        let mut sim = Simulacao::nova(&sem_efeito(3.15, 12.0, 26.0));
        while !sim.voo.encerrado {
            sim.passo();
        }
        assert!(sim.voo.tocou_barreira);
        sim.reiniciar(&REFERENCIA);
        while !sim.voo.encerrado {
            sim.passo();
        }
        assert_eq!(bits(&primeira), bits(&sim.voo));
        assert!(!sim.voo.tocou_barreira);
    }

    #[test]
    fn previa_coincide_com_o_voo() {
        let mut sim = Simulacao::nova(&Cobranca::INICIAL);
        let mut pontos = Vec::new();
        previa(&REFERENCIA, &mut sim, &mut pontos);

        let distancia = |p: DVec3| p.x.hypot(p.z);
        assert!(pontos.len() > 30, "prévia com {} pontos", pontos.len());
        assert_eq!(pontos[0], MARCA);

        // Ponto a ponto, o voo real da mesma cobrança.
        let mut voo = Simulacao::nova(&REFERENCIA);
        for (passo, ponto) in pontos.iter().enumerate().skip(1) {
            voo.passo();
            assert_eq!(
                [ponto.x, ponto.y, ponto.z].map(f64::to_bits),
                [voo.kin.pos.x, voo.kin.pos.y, voo.kin.pos.z].map(f64::to_bits),
                "passo {passo}"
            );
        }

        // Parcial: para em 6 m, antes da barreira, e o passo seguinte já passaria do alcance.
        let ultimo = pontos[pontos.len() - 1];
        assert!(distancia(ultimo) <= ALCANCE_DA_PREVIA_M);
        assert!(ultimo.x < BARREIRA_X - 2.0);
        voo.passo();
        assert!(distancia(voo.kin.pos) > ALCANCE_DA_PREVIA_M);

        // A prévia acompanha o ajuste: outra cobrança, outra curva.
        let mut outra = Vec::new();
        previa(&Cobranca { efeito_rpm: 500.0, ..REFERENCIA }, &mut sim, &mut outra);
        assert!(outra[outra.len() - 1].z > ultimo.z + 0.05);
    }

    #[test]
    fn rede_segura_a_bola() {
        let frente = LINHA_DO_GOL_X - 1.0;
        let entradas = [
            // No meio do gol, de frente para o fundo da rede.
            (DVec3::new(frente, 1.2, GOL_CENTRO_Z), DVec3::new(25.0, 0.0, 0.0)),
            // No ângulo da trave de perto, vindo de fora para dentro como a cobrança com efeito.
            (DVec3::new(frente, 1.95, TRAVE_DE_PERTO_Z - 0.4), DVec3::new(24.6, -1.5, -4.0)),
            // Rasteira, de lado, contra a rede lateral da trave de longe.
            (DVec3::new(frente, 0.4, GOL_CENTRO_Z - 2.0), DVec3::new(20.0, 1.0, -15.0)),
            // Alta, subindo contra o teto da rede.
            (DVec3::new(frente, 1.9, GOL_CENTRO_Z + 1.0), DVec3::new(24.0, 7.0, 0.0)),
        ];
        for (pos, vel) in entradas {
            let mut sim = Simulacao::com_bola(pos, vel, DVec3::ZERO);
            let mut fundo_maximo = pos.x;
            for _ in 0..(12.0 * PASSO_FIXO_HZ) as usize {
                sim.passo();
                fundo_maximo = fundo_maximo.max(sim.kin.pos.x);
            }
            let fim = sim.kin.pos;
            assert!(sim.voo.entrou && sim.voo.tocou_rede, "{pos:?} {vel:?} -> {:?}", sim.voo);
            assert!(sim.kin.vel.length() < 0.05, "ainda a {:.2} m/s em {fim:?}", sim.kin.vel.length());
            // Parada dentro do gol: além da linha, entre as traves e sem atravessar o fundo.
            assert!(fim.x - RAIO > LINHA_DO_GOL_X, "voltou para o campo: {fim:?}");
            assert!((fim.z - GOL_CENTRO_Z).abs() < GOL_LARGURA * 0.5, "saiu pelo lado: {fim:?}");
            assert!(
                fundo_maximo < LINHA_DO_GOL_X + GOL_PROFUNDIDADE + 0.6,
                "furou a rede: {fundo_maximo:.2}"
            );
        }
    }

    #[test]
    fn estrelas_por_tentativas() {
        assert_eq!([1, 2, 3].map(estrelas), [3, 3, 3]);
        assert_eq!([4, 5, 6].map(estrelas), [2, 2, 2]);
        assert_eq!([7, 20, 500].map(estrelas), [1, 1, 1]);
        // Sem cobrança não há estrela.
        assert_eq!(estrelas(0), 0);
    }
}
