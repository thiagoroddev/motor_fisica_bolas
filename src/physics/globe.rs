//! Globo de sorteio inspirado na Stresa da Ryo-Catteau, na versão das loterias da Caixa
//! (TASK-RF-029 e TASK-RF-031).
//!
//! Monta a cena do globo a partir de `assets/sorteio/globo_stresa.json`, a fonte única da
//! geometria (o script do Blender lê o mesmo arquivo):
//! - tambor fixo: perfil abaulado do aro até a emenda, meia esfera atrás e a janela da frente;
//! - roda de pás: 4 pás rentes à parede de trás e ao começo da faixa, que levantam as bolas;
//! - agitador: cubo no fundo e 3 hastes com uma asa na ponta, girando no sentido oposto;
//! - reservatório: 10 tubos verticais com 6 bolas cada (um por final de número) e as travas;
//! - captura: furo no fundo da faixa, gaveta com um bolso do tamanho de uma bola, canal vertical
//!   e comporta no pé do canal;
//! - base: duas rampas em zigue-zague e a bandeja;
//! - 60 bolas de sorteio no passo de cena (DIR-ADR-005-01), com as fronteiras cinemáticas das
//!   DIR-ADR-006-01 e DIR-ADR-007-01, e o ciclo do sorteio de `sorteio.rs`.
//!
//! Referencial do globo: origem no centro da meia esfera de trás, y para cima, eixo de giro ao
//! longo de +z (a frente). A medida de cada número e a incerteza estão em
//! `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/04 - Ajuste do modelo às fotos.md`.

use serde::Deserialize;

use super::body_contact::RoundedBox;
use super::kinematic::{
    FormaId, Fronteiras, FuroVertical, Limite, Movel, PerfilFrontal, Placa, Rotor, Tambor, TuboVertical, ZONA_CAMARA, ZONA_SAIDA, ZONA_TUBOS,
};
use super::math::{DQuat, DVec3};
use super::profile::{BallProfile, CANONICAL_LOTTERY_DRAW};
use super::scene::{BallScene, Sorteio as Gerador};
use super::solver::{FluidEnvironment, SurfaceMaterial};
use super::sorteio::{CicloConfig, CicloSorteio, Comandos, Entradas, EstadoSorteio};

const GEOMETRIA_JSON: &str = include_str!("../../assets/sorteio/globo_stresa.json");

#[derive(Debug, Clone, Deserialize)]
pub struct GlobeConfig {
    pub centro_m: [f64; 3],
    pub camara: CamaraConfig,
    pub aro: AroConfig,
    pub roda_de_pas: RodaConfig,
    pub agitador: AgitadorConfig,
    pub reservatorio: ReservatorioConfig,
    pub captura: CapturaConfig,
    pub base: BaseConfig,
    pub ciclo: CicloConfig,
    pub materiais: MateriaisConfig,
    pub bolas: BolasConfig,
    pub simulacao: SimulacaoConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CamaraConfig {
    pub perfil_frontal: PerfilFrontal,
    pub raio_interno_m: f64,
    pub espessura_parede_m: f64,
    pub comprimento_faixa_m: f64,
    pub parede_de_tras_gira: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AroConfig {
    pub raio_interno_m: f64,
    pub raio_externo_m: f64,
    pub profundidade_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RodaConfig {
    pub rpm: f64,
    pub rpm_lento: f64,
    pub sentido: f64,
    pub cubo: CuboDaRodaConfig,
    pub pas: PasConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CuboDaRodaConfig {
    pub z_m: f64,
    pub raio_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasConfig {
    pub quantidade: usize,
    pub folga_parede_m: f64,
    pub inclinacao_graus: f64,
    pub espessura_m: f64,
    pub trechos_da_calota: Vec<TrechoDaCalota>,
    pub faixa: TrechoDaFaixa,
}

/// Trecho de pá rente à meia esfera, entre dois ângulos contados do plano da emenda para trás.
#[derive(Debug, Clone, Deserialize)]
pub struct TrechoDaCalota {
    pub de_graus: f64,
    pub ate_graus: f64,
    pub altura_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TrechoDaFaixa {
    pub z_frente_m: f64,
    pub altura_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AgitadorConfig {
    pub rpm: f64,
    pub rpm_lento: f64,
    pub sentido: f64,
    pub cubo: CuboConfig,
    pub hastes: HastesConfig,
    pub asa: AsaConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CuboConfig {
    pub z_tras_m: f64,
    pub z_frente_m: f64,
    pub raio_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HastesConfig {
    pub quantidade: usize,
    pub raio_m: f64,
    pub base_raio_m: f64,
    pub base_z_m: f64,
    pub ponta_raio_m: f64,
    pub ponta_z_m: f64,
}

/// Pá da ponta da haste: placa paralela à parede, presa à ponta da haste por um pedestal radial
/// (ou direto quando `ponta_raio_m == asa.raio_m`), com abas opcionais quando `abas_altura_m > 0`.
#[derive(Debug, Clone, Deserialize)]
pub struct AsaConfig {
    pub raio_m: f64,
    #[serde(default)]
    pub z_centro_m: Option<f64>,
    pub largura_m: f64,
    pub comprimento_m: f64,
    pub espessura_m: f64,
    /// Inclinação da pá-concha em graus: > 0 aproxima a borda de ataque da parede e abre a borda
    /// traseira para o interior, formando rampa lisa que levanta as bolas sem abas laterais.
    #[serde(default)]
    pub inclinacao_concha_graus: f64,
    #[serde(default = "pedestal_raio_padrao")]
    pub pedestal_raio_m: f64,
    pub abas_altura_m: f64,
    pub abas_abertura_graus: f64,
}

fn pedestal_raio_padrao() -> f64 {
    0.008
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReservatorioConfig {
    pub tubos: usize,
    pub passo_m: f64,
    pub raio_interno_m: f64,
    pub z_m: f64,
    pub trava_acima_do_centro_m: f64,
    pub altura_m: f64,
    pub folga_entre_bolas_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CapturaConfig {
    pub furo: FuroConfig,
    pub gaveta: GavetaConfig,
    pub canal: CanalConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FuroConfig {
    pub z_m: f64,
    pub raio_m: f64,
    pub altura_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GavetaConfig {
    pub raio_bolso_m: f64,
    pub altura_m: f64,
    pub curso_m: f64,
    pub velocidade_m_s: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CanalConfig {
    pub raio_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BaseConfig {
    pub mesa_abaixo_do_fundo_m: f64,
    pub largura_m: f64,
    pub vao_m: f64,
    pub espessura_m: f64,
    pub rampa_de_cima: RampaConfig,
    pub rampa_de_baixo: RampaConfig,
    pub bandeja: RampaConfig,
    pub altura_m: f64,
}

/// Face de cima de uma rampa, de um ponto a outro, medida a partir do eixo do canal (x) e do
/// tampo da mesa (y).
#[derive(Debug, Clone, Deserialize)]
pub struct RampaConfig {
    pub x_inicio_m: f64,
    pub y_inicio_m: f64,
    pub x_fim_m: f64,
    pub y_fim_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MateriaisConfig {
    pub acrilico: MaterialConfig,
    pub aluminio: MaterialConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MaterialConfig {
    pub cor_retention: f64,
    pub mu_static: f64,
    pub mu_kinetic: f64,
    pub tangential_retention: f64,
    pub rolling_resistance_mult: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BolasConfig {
    pub quantidade: usize,
    pub semente: u64,
    pub espaco_inicial_m: f64,
    pub cores_por_final: std::collections::BTreeMap<String, [f32; 3]>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SimulacaoConfig {
    pub hz: f64,
    pub subpassos: usize,
    pub micro_passos_por_contato: usize,
}

impl MaterialConfig {
    fn material(&self, nome: &'static str) -> SurfaceMaterial {
        SurfaceMaterial {
            name: nome,
            cor_retention: self.cor_retention,
            mu_static: self.mu_static,
            mu_kinetic: self.mu_kinetic,
            tangential_retention: self.tangential_retention,
            rolling_resistance_mult: self.rolling_resistance_mult,
        }
    }
}

/// Geometria do globo lida do JSON embutido no binário.
pub fn carregar_config() -> GlobeConfig {
    serde_json::from_str(GEOMETRIA_JSON).expect("assets/sorteio/globo_stresa.json válido")
}

pub fn rpm_para_rad_s(rpm: f64) -> f64 {
    rpm * std::f64::consts::TAU / 60.0
}

/// Índices dos rotores na cena.
pub const ROTOR_RODA: usize = 0;
pub const ROTOR_AGITADOR: usize = 1;
pub const ROTOR_ESTRUTURA: usize = 2;
/// Placas, na ordem em que entram na cena.
pub const PLACA_TRAVA: usize = 0;
pub const PLACA_GAVETA: usize = 1;
pub const PLACA_TETO: usize = 2;
pub const PLACA_PISO: usize = 3;
pub const PLACA_COMPORTA: usize = 4;
/// Móvel da gaveta.
pub const MOVEL_GAVETA: usize = 0;

/// Alturas e posições do globo no mundo, derivadas da configuração.
#[derive(Debug, Clone, Copy)]
pub struct Medidas {
    pub centro: DVec3,
    pub raio: f64,
    /// Posição axial da janela, a partir do centro
    pub frente_z: f64,
    /// Fundo da faixa por dentro
    pub y_fundo: f64,
    /// Face de cima da gaveta
    pub y_gaveta: f64,
    /// Piso sob a gaveta
    pub y_piso: f64,
    /// Tampo da mesa, com a comporta
    pub y_mesa: f64,
    /// Eixo do furo e eixo do canal (o bolso fechado fica sobre o canal)
    pub z_furo: f64,
    pub z_canal: f64,
    pub y_trava: f64,
    pub y_topo_dos_tubos: f64,
    pub z_tubos: f64,
}

/// Onde uma bola está (estados da ficha, §6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Lugar {
    Reservatorio,
    Camara,
    /// No bolso da gaveta
    Captura,
    /// No canal vertical, sobre a comporta
    Suporte,
    /// Nas rampas
    Canaleta,
    Bandeja,
    Fora,
}

impl GlobeConfig {
    pub fn centro(&self) -> DVec3 {
        DVec3::new(self.centro_m[0], self.centro_m[1], self.centro_m[2])
    }

    /// Passo do modo: 240 Hz com 4 subpassos, como os outros modos.
    pub fn passo_s(&self) -> f64 {
        1.0 / (self.simulacao.hz * self.simulacao.subpassos as f64)
    }

    pub fn medidas(&self) -> Medidas {
        let c = self.centro();
        let r = self.camara.raio_interno_m;
        let y_fundo = c.y - self.camara.perfil_frontal.raio_em(self.captura.furo.z_m);
        let y_gaveta = y_fundo - self.captura.furo.altura_m;
        let z_furo = c.z + self.captura.furo.z_m;
        Medidas {
            centro: c,
            raio: r,
            frente_z: self.camara.comprimento_faixa_m,
            y_fundo,
            y_gaveta,
            y_piso: y_gaveta - self.captura.gaveta.altura_m,
            y_mesa: y_fundo - self.base.mesa_abaixo_do_fundo_m,
            z_furo,
            z_canal: z_furo + self.captura.gaveta.curso_m,
            y_trava: c.y + self.reservatorio.trava_acima_do_centro_m,
            y_topo_dos_tubos: c.y + self.reservatorio.trava_acima_do_centro_m + self.reservatorio.altura_m,
            z_tubos: c.z + self.reservatorio.z_m,
        }
    }

    /// Posição lateral do eixo do tubo `k`, a partir do centro (m).
    pub fn x_do_tubo(&self, k: usize) -> f64 {
        (k as f64 - 0.5 * (self.reservatorio.tubos as f64 - 1.0)) * self.reservatorio.passo_m
    }

    /// Tubo e altura (0 embaixo) da bola de número `numero`: um tubo por final, de 1 a 9 e 0, com
    /// a menor embaixo, como no reservatório da Caixa.
    pub fn tubo_e_fila(&self, numero: usize) -> (usize, usize) {
        let tubos = self.reservatorio.tubos.max(1);
        ((numero + tubos - 1) % tubos, (numero - 1) / tubos)
    }

    /// Cor da bola pelo final do número (sRGB linearizado pelo desenho; aqui só os três valores).
    pub fn cor_da_bola(&self, numero: usize) -> [f32; 3] {
        self.bolas
            .cores_por_final
            .get(&(numero % 10).to_string())
            .copied()
            .unwrap_or([0.93, 0.90, 0.82])
    }

    /// Face de cima da bandeja no ponto `x`, medido do eixo do canal (m, no mundo).
    fn y_da_bandeja(&self, x: f64) -> f64 {
        let b = &self.base.bandeja;
        let t = ((x - b.x_inicio_m) / (b.x_fim_m - b.x_inicio_m)).clamp(0.0, 1.0);
        self.medidas().y_mesa + b.y_inicio_m + t * (b.y_fim_m - b.y_inicio_m)
    }

    /// Placa de uma pá: a beira de fora vai de `a` a `b` (raio, z) rente à parede, de frente para
    /// trás, e a placa entra `altura` na câmara, inclinada para que a beira de fora vá na frente
    /// (a face empurra a bola para a frente e para longe da parede).
    fn placa_da_pa(&self, a: (f64, f64), b: (f64, f64), altura: f64, fi: f64, material: SurfaceMaterial) -> RoundedBox {
        let pas = &self.roda_de_pas.pas;
        let meia = 0.5 * pas.espessura_m;
        // Torção em relação à face meridional (quase frontal), não em relação à aresta.
        let beta = std::f64::consts::FRAC_PI_2 - pas.inclinacao_graus.to_radians();
        let corda = DVec3::new(b.0 - a.0, 0.0, b.1 - a.1);
        let comprimento = corda.length();
        let u = corda * (1.0 / comprimento);
        let psi = u.x.atan2(u.z);
        let local = DQuat::from_axis_angle(u, -self.roda_de_pas.sentido * beta).mul_quat(DQuat::from_rotation_y(psi));
        let para_dentro = local.mul_vec3(DVec3::X);
        let meio = DVec3::new(0.5 * (a.0 + b.0), 0.0, 0.5 * (a.1 + b.1));
        let giro = DQuat::from_rotation_z(fi);
        RoundedBox {
            name: "pa",
            center: giro.mul_vec3(meio + para_dentro * (0.5 * altura)),
            rotation: giro.mul_quat(local),
            half_extents: DVec3::new((0.5 * altura - meia).max(0.0), 0.0, 0.5 * comprimento),
            rounding: meia,
            material,
        }
    }

    /// Rampa da base: caixa fina com a face de cima passando pelos dois pontos dados.
    fn rampa(&self, r: &RampaConfig, material: SurfaceMaterial) -> RoundedBox {
        let meia = 0.5 * self.base.espessura_m;
        let ((x0, y0), (x1, y1)) = if r.x_inicio_m <= r.x_fim_m {
            ((r.x_inicio_m, r.y_inicio_m), (r.x_fim_m, r.y_fim_m))
        } else {
            ((r.x_fim_m, r.y_fim_m), (r.x_inicio_m, r.y_inicio_m))
        };
        let angulo = (y1 - y0).atan2(x1 - x0);
        let comprimento = (x1 - x0).hypot(y1 - y0);
        let normal = DVec3::new(-angulo.sin(), angulo.cos(), 0.0);
        RoundedBox {
            name: "rampa",
            center: DVec3::new(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.0) - normal * meia,
            rotation: DQuat::from_rotation_z(angulo),
            half_extents: DVec3::new(0.5 * comprimento, 0.0, 0.5 * self.base.vao_m),
            rounding: meia,
            material,
        }
    }

    pub fn fronteiras(&self) -> Fronteiras {
        let m = self.medidas();
        let c = m.centro;
        let r = m.raio;
        let acrilico = self.materiais.acrilico.material("acrilico (provisorio)");
        let aluminio = self.materiais.aluminio.material("aluminio");
        let tau = std::f64::consts::TAU;

        // Roda de pás: cubo e, por pá, os trechos da calota e o trecho da faixa.
        let roda = &self.roda_de_pas;
        let pas = &roda.pas;
        let r_pa = r - pas.folga_parede_m;
        let mut formas_roda = vec![RoundedBox {
            name: "cubo da roda",
            center: DVec3::Z * roda.cubo.z_m,
            rotation: DQuat::IDENTITY,
            half_extents: DVec3::ZERO,
            rounding: roda.cubo.raio_m,
            material: aluminio,
        }];
        for k in 0..pas.quantidade {
            let fi = k as f64 * tau / pas.quantidade as f64;
            if pas.faixa.altura_m > 0.0 && pas.faixa.z_frente_m > 0.0 {
                formas_roda.push(self.placa_da_pa((r_pa, pas.faixa.z_frente_m), (r_pa, 0.0), pas.faixa.altura_m, fi, acrilico));
            }
            for t in &pas.trechos_da_calota {
                let (a, b) = (t.de_graus.to_radians(), t.ate_graus.to_radians());
                formas_roda.push(self.placa_da_pa(
                    (r_pa * a.cos(), -r_pa * a.sin()),
                    (r_pa * b.cos(), -r_pa * b.sin()),
                    t.altura_m,
                    fi,
                    acrilico,
                ));
            }
        }

        // Agitador: cubo, hastes e a asa de cada haste (placa e duas abas).
        let ag = &self.agitador;
        let mut formas_agitador = vec![RoundedBox {
            name: "cubo",
            center: DVec3::Z * (0.5 * (ag.cubo.z_tras_m + ag.cubo.z_frente_m)),
            rotation: DQuat::IDENTITY,
            half_extents: DVec3::new(0.0, 0.0, 0.5 * (ag.cubo.z_frente_m - ag.cubo.z_tras_m)),
            rounding: ag.cubo.raio_m,
            material: aluminio,
        }];
        let h = &ag.hastes;
        let asa = &ag.asa;
        let meia_asa = 0.5 * asa.espessura_m;
        let z_asa = asa.z_centro_m.unwrap_or(h.ponta_z_m);
        for k in 0..h.quantidade {
            let fi = k as f64 * tau / h.quantidade as f64;
            let giro = DQuat::from_rotation_z(fi);
            let (dr, dz) = (h.ponta_raio_m - h.base_raio_m, h.ponta_z_m - h.base_z_m);
            let inclinacao = dz.atan2(dr);
            let base = DVec3::new(h.base_raio_m, 0.0, h.base_z_m);
            let ponta_haste = DVec3::new(h.ponta_raio_m, 0.0, h.ponta_z_m);
            let fixacao_asa = DVec3::new(asa.raio_m, 0.0, z_asa);
            formas_agitador.push(RoundedBox {
                name: "haste",
                center: giro.mul_vec3((base + ponta_haste) * 0.5),
                rotation: giro.mul_quat(DQuat::from_rotation_y(-inclinacao)),
                half_extents: DVec3::new(0.5 * dr.hypot(dz), 0.0, 0.0),
                rounding: h.raio_m,
                material: aluminio,
            });
            // Pedestal radial quase perpendicular entre a ponta da haste e a face interna da pá
            // (como no modelo th-2.7): evita cunha aguda onde bolas ficam presas por atrito.
            let v_ped = fixacao_asa - ponta_haste;
            let comp_ped = v_ped.length();
            if comp_ped > 0.005 {
                let inc_ped = v_ped.z.atan2(v_ped.x);
                formas_agitador.push(RoundedBox {
                    name: "pedestal da asa",
                    center: giro.mul_vec3((ponta_haste + fixacao_asa) * 0.5),
                    rotation: giro.mul_quat(DQuat::from_rotation_y(-inc_ped)),
                    half_extents: DVec3::new(0.5 * comp_ped, 0.0, 0.0),
                    rounding: asa.pedestal_raio_m,
                    material: acrilico,
                });
            }
            let z_meio = z_asa + 0.5 * asa.comprimento_m;
            // Giro local em torno da fixação na pá: +z (frente) passa à tangente do movimento.
            // Com `inclinacao_concha_graus > 0`, a borda de ataque aproxima-se da parede enquanto
            // a borda traseira (fixação) fica mais interna, reproduzindo a pá-concha lisa do th-2.7.
            let meia_corda = (0.5 * asa.comprimento_m / asa.raio_m).asin();
            let giro_concha = meia_corda - asa.inclinacao_concha_graus.to_radians();
            let giro_pa = DQuat::from_rotation_z(ag.sentido * giro_concha)
                .mul_quat(DQuat::from_rotation_x(-ag.sentido * std::f64::consts::FRAC_PI_2));
            let perfil = self.camara.perfil_frontal;
            let r_ref_parede = perfil.raio_em(z_asa);
            let orientar_ponto = |p: DVec3| {
                let local = fixacao_asa + giro_pa.mul_vec3(p - fixacao_asa);
                let escala = perfil.raio_em(local.z) / r_ref_parede;
                giro.mul_vec3(DVec3::new(local.x * escala, local.y * escala, local.z))
            };
            let orientacao_em = |z: f64| giro
                .mul_quat(DQuat::from_rotation_z(ag.sentido * giro_concha))
                .mul_quat(DQuat::from_rotation_y(perfil.inclinacao_em(z).atan()))
                .mul_quat(DQuat::from_rotation_x(-ag.sentido * std::f64::consts::FRAC_PI_2));
            // Duas faces acompanham as duas inclinações junto ao ponto mais largo.
            let primeira_placa = formas_agitador.len();
            for lado in [-1.0, 1.0] {
                let z = z_asa + lado * 0.25 * asa.largura_m;
                let inclinacao = perfil.inclinacao_em(z);
                formas_agitador.push(RoundedBox {
                    name: "asa",
                    center: orientar_ponto(DVec3::new(asa.raio_m, -ag.sentido * lado * 0.25 * asa.largura_m, z_meio)),
                    rotation: orientacao_em(z),
                    half_extents: DVec3::new(0.0, 0.25 * asa.largura_m * (1.0 + inclinacao * inclinacao).sqrt() - meia_asa, 0.5 * asa.comprimento_m - meia_asa),
                    rounding: meia_asa,
                    material: acrilico,
                });
            }
            if asa.abas_altura_m > asa.espessura_m {
                for lado in [-1.0, 1.0] {
                    let abertura = asa.abas_abertura_graus.to_radians();
                    let meia_altura = 0.5 * asa.abas_altura_m;
                    let indice_placa = primeira_placa + usize::from(-ag.sentido * lado > 0.0);
                    let placa = &formas_agitador[indice_placa];
                    let fixacao = placa.center + placa.rotation.mul_vec3(DVec3::Y * (lado * (placa.half_extents.y + placa.rounding)));
                    let rotacao = placa.rotation.mul_quat(DQuat::from_rotation_z(-lado * abertura));
                    formas_agitador.push(RoundedBox {
                        name: "aba da asa",
                        center: fixacao - rotacao.mul_vec3(DVec3::X * meia_altura),
                        rotation: rotacao,
                        half_extents: DVec3::new(0.5 * asa.abas_altura_m - meia_asa, 0.0, 0.5 * asa.comprimento_m - meia_asa),
                        rounding: meia_asa,
                        material: acrilico,
                    });
                }
            }
        }

        // Estrutura da base: rampas, bandeja e as paredes da caixa. Origem no pé do canal.
        let b = &self.base;
        let e = b.espessura_m;
        let (meia_largura, meio_vao) = (0.5 * b.largura_m, 0.5 * b.vao_m);
        let parede = |centro: DVec3, meias: DVec3| RoundedBox {
            name: "parede da base",
            center: centro,
            rotation: DQuat::IDENTITY,
            half_extents: meias - DVec3::new(0.001, 0.001, 0.001),
            rounding: 0.001,
            material: acrilico,
        };
        let meia_altura = 0.5 * b.altura_m + 0.02;
        let y_parede = -0.5 * b.altura_m + 0.02;
        let formas_estrutura = vec![
            self.rampa(&b.rampa_de_cima, acrilico),
            self.rampa(&b.rampa_de_baixo, acrilico),
            self.rampa(&b.bandeja, acrilico),
            parede(DVec3::new(0.0, y_parede, meio_vao + 0.5 * e), DVec3::new(meia_largura + e, meia_altura, 0.5 * e)),
            parede(DVec3::new(0.0, y_parede, -meio_vao - 0.5 * e), DVec3::new(meia_largura + e, meia_altura, 0.5 * e)),
            parede(DVec3::new(-meia_largura - 0.5 * e, y_parede, 0.0), DVec3::new(0.5 * e, meia_altura, meio_vao + e)),
            parede(DVec3::new(meia_largura + 0.5 * e, y_parede, 0.0), DVec3::new(0.5 * e, meia_altura, meio_vao + e)),
        ];

        // Furos do tambor: um por tubo de carga, no alto, e a saída, no fundo.
        let res = &self.reservatorio;
        let cap = &self.captura;
        let mut furos: Vec<FuroVertical> = (0..res.tubos)
            .map(|k| FuroVertical { x: self.x_do_tubo(k), z: res.z_m, raio: res.raio_interno_m, lado: 1.0 })
            .collect();
        furos.push(FuroVertical { x: 0.0, z: cap.furo.z_m, raio: cap.furo.raio_m, lado: -1.0 });

        let parede_de_cima = Limite::Perfil { centro: c, perfil: self.camara.perfil_frontal, sinal: 1.0 };
        let parede_de_baixo = Limite::Perfil { centro: c, perfil: self.camara.perfil_frontal, sinal: -1.0 };
        let mut tubos: Vec<TuboVertical> = (0..res.tubos)
            .map(|k| TuboVertical {
                nome: "tubo de carga",
                x: c.x + self.x_do_tubo(k),
                z: m.z_tubos,
                raio: res.raio_interno_m,
                base: parede_de_cima,
                topo: Limite::Fixo(m.y_topo_dos_tubos),
                movel: None,
                zona: ZONA_TUBOS,
                material: acrilico,
            })
            .collect();
        tubos.push(TuboVertical {
            nome: "furo de saida",
            x: c.x,
            z: m.z_furo,
            raio: cap.furo.raio_m,
            base: Limite::Fixo(m.y_gaveta),
            topo: parede_de_baixo,
            movel: None,
            zona: ZONA_SAIDA,
            material: acrilico,
        });
        tubos.push(TuboVertical {
            nome: "bolso da gaveta",
            x: c.x,
            z: m.z_canal,
            raio: cap.gaveta.raio_bolso_m,
            base: Limite::Fixo(m.y_piso),
            topo: Limite::Fixo(m.y_gaveta),
            movel: Some(MOVEL_GAVETA),
            zona: ZONA_SAIDA,
            material: acrilico,
        });
        tubos.push(TuboVertical {
            nome: "canal",
            x: c.x,
            z: m.z_canal,
            raio: cap.canal.raio_m,
            base: Limite::Fixo(m.y_mesa),
            topo: Limite::Fixo(m.y_piso),
            movel: None,
            zona: ZONA_SAIDA,
            material: acrilico,
        });

        let borda = 0.05;
        let placa = |nome: &'static str, y: f64, lado: f64, x: (f64, f64), z: (f64, f64), zona: u8| Placa {
            nome,
            y,
            lado,
            x_min: c.x + x.0,
            x_max: c.x + x.1,
            z_min: z.0,
            z_max: z.1,
            furo: None,
            movel_do_furo: None,
            movel_da_face: None,
            ativa: true,
            dois_lados: false,
            zona,
            material: acrilico,
        };
        let meio_reservatorio = 0.5 * res.tubos as f64 * res.passo_m + 0.01;
        let trava = placa(
            "travas",
            m.y_trava,
            1.0,
            (-meio_reservatorio, meio_reservatorio),
            (m.z_tubos - res.raio_interno_m - 0.006, m.z_tubos + res.raio_interno_m + 0.006),
            ZONA_TUBOS,
        );
        let mut gaveta = placa("gaveta", m.y_gaveta, 1.0, (-borda, borda), (m.z_furo - borda, m.z_furo + borda), ZONA_SAIDA);
        gaveta.furo = Some((c.x, m.z_canal, cap.gaveta.raio_bolso_m));
        gaveta.movel_do_furo = Some(MOVEL_GAVETA);
        gaveta.movel_da_face = Some(MOVEL_GAVETA);
        let (z_min_cap, z_max_cap) = (m.z_canal.min(m.z_furo) - borda, m.z_canal.max(m.z_furo) + borda);
        let mut teto = placa("teto da gaveta", m.y_gaveta, -1.0, (-borda, borda), (z_min_cap, z_max_cap), ZONA_SAIDA);
        teto.furo = Some((c.x, m.z_furo, cap.furo.raio_m));
        let mut piso = placa("piso da gaveta", m.y_piso, 1.0, (-borda, borda), (z_min_cap, z_max_cap), ZONA_SAIDA);
        piso.furo = Some((c.x, m.z_canal, cap.canal.raio_m));
        let alcance = cap.canal.raio_m + 0.006;
        let mut comporta = placa("comporta", m.y_mesa, 1.0, (-alcance, alcance), (m.z_canal - alcance, m.z_canal + alcance), ZONA_SAIDA);
        comporta.dois_lados = true;

        let rotor = |nome: &'static str, origem: DVec3, formas: Vec<RoundedBox>, zona: u8| Rotor {
            nome,
            origem,
            eixo: DVec3::Z,
            angulo: 0.0,
            giro: 0.0,
            formas,
            zona,
        };
        Fronteiras {
            casca: None,
            janelas: Vec::new(),
            rotores: vec![
                rotor("roda de pas", c, formas_roda, ZONA_CAMARA),
                rotor("agitador", c, formas_agitador, ZONA_CAMARA),
                rotor("base", DVec3::new(c.x, m.y_mesa, m.z_canal), formas_estrutura, ZONA_SAIDA),
            ],
            tambor: Some(Tambor {
                perfil: self.camara.perfil_frontal,
                centro: c,
                raio: r,
                frente_z: m.frente_z,
                giro_tras: 0.0,
                furos,
                material: acrilico,
            }),
            tubos,
            placas: vec![trava, gaveta, teto, piso, comporta],
            moveis: vec![Movel::default()],
        }
    }

    /// Onde a bola está, pela posição do centro.
    pub fn lugar(&self, pos: DVec3) -> Lugar {
        let m = self.medidas();
        let d = pos - m.centro;
        let ao_eixo = d.x.hypot(d.y);
        let dentro = if d.z >= 0.0 { ao_eixo <= self.camara.perfil_frontal.raio_em(d.z) && d.z <= m.frente_z } else { d.length() <= m.raio };
        if dentro {
            return Lugar::Camara;
        }
        if d.y > 0.0 {
            let res = &self.reservatorio;
            let k = ((d.x / res.passo_m) + 0.5 * (res.tubos as f64 - 1.0)).round().clamp(0.0, res.tubos as f64 - 1.0) as usize;
            let no_tubo = (d.x - self.x_do_tubo(k)).hypot(pos.z - m.z_tubos) <= res.raio_interno_m;
            return if no_tubo && pos.y <= m.y_topo_dos_tubos + 0.05 { Lugar::Reservatorio } else { Lugar::Fora };
        }
        let raio_bola = CANONICAL_LOTTERY_DRAW.radius;
        if pos.y >= m.y_piso - 0.002 {
            let no_vao = d.x.abs() <= 0.04 && pos.z >= m.z_canal.min(m.z_furo) - 0.04 && pos.z <= m.z_canal.max(m.z_furo) + 0.04;
            return if no_vao { Lugar::Captura } else { Lugar::Fora };
        }
        if pos.y >= m.y_mesa {
            let no_canal = d.x.hypot(pos.z - m.z_canal) <= self.captura.canal.raio_m;
            return if no_canal { Lugar::Suporte } else { Lugar::Fora };
        }
        let b = &self.base;
        let na_caixa = d.x.abs() <= 0.5 * b.largura_m + 0.002
            && (pos.z - m.z_canal).abs() <= 0.5 * b.vao_m + 0.002
            && pos.y >= m.y_mesa - b.altura_m - 0.01;
        if !na_caixa {
            return Lugar::Fora;
        }
        if pos.y - self.y_da_bandeja(d.x) <= raio_bola + 0.012 {
            Lugar::Bandeja
        } else {
            Lugar::Canaleta
        }
    }
}

/// O que o globo mostra num instante.
#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct TelemetriaGlobo {
    /// Entre as bolas da câmara, a fração com o centro acima do eixo
    pub fracao_acima_do_centro: f64,
    pub energia_cinetica_j: f64,
    pub energia_total_j: f64,
    /// Bolas fora de todos os lugares previstos (tubos, câmara, captura, rampas e bandeja)
    pub bolas_fora_da_camara: usize,
    pub maior_penetracao_na_parede_mm: f64,
    pub pares_em_contato: usize,
    pub no_reservatorio: usize,
    pub na_camara: usize,
    pub na_captura: usize,
    pub nas_rampas: usize,
    pub na_bandeja: usize,
}

/// O globo com as bolas: a cena do F4 com as fronteiras do globo e, no sorteio, o ciclo.
pub struct Globe {
    pub config: GlobeConfig,
    pub scene: BallScene,
    /// Presente quando as bolas começam nos tubos e o sorteio corre sozinho
    pub ciclo: Option<CicloSorteio>,
    /// Rotação normal de cada rotor (rpm), mudada pelas teclas do modo
    pub rpm_roda: f64,
    pub rpm_agitador: f64,
    pub tempo: f64,
}

impl Globe {
    /// Mistura contínua, como na F6a: bolas já dentro da câmara e rotores na rotação normal.
    pub fn new(config: GlobeConfig) -> Self {
        Self::with_profile(config, CANONICAL_LOTTERY_DRAW)
    }

    pub fn with_profile(config: GlobeConfig, perfil: BallProfile) -> Self {
        let n = config.bolas.quantidade;
        let mut globo = Self::vazio(config, n);
        let posicoes = posicoes_na_camara(&globo.config, &globo.scene.fronteiras, perfil.radius, n);
        let semente = globo.config.bolas.semente;
        let mut gerador = Gerador(semente.max(1));
        for (k, p) in posicoes.into_iter().enumerate() {
            let vel = DVec3::new(gerador.uniforme(-0.2, 0.2), gerador.uniforme(-0.2, 0.2), gerador.uniforme(-0.2, 0.2));
            globo.scene.add_ball(perfil, p, vel, DVec3::ZERO, semente.wrapping_add(k as u64 + 1));
        }
        let (roda, agitador) = (globo.rpm_roda, globo.rpm_agitador);
        globo.definir_rpm(roda, agitador);
        globo
    }

    /// Sorteio completo: bolas paradas nos tubos, rotores parados e o ciclo em `Loading`. Com
    /// `automatico`, as travas abrem sozinhas depois da espera inicial.
    pub fn novo_sorteio(config: GlobeConfig, automatico: bool) -> Self {
        let perfil = CANONICAL_LOTTERY_DRAW;
        let n = config.bolas.quantidade;
        let mut globo = Self::vazio(config, n);
        let semente = globo.config.bolas.semente;
        for (k, p) in posicoes_nos_tubos(&globo.config, perfil.radius, n).into_iter().enumerate() {
            globo.scene.add_ball(perfil, p, DVec3::ZERO, DVec3::ZERO, semente.wrapping_add(k as u64 + 1));
        }
        globo.ciclo = Some(CicloSorteio::novo(globo.config.ciclo.clone(), automatico));
        globo
    }

    /// Globo sem bolas, com os rotores parados, a gaveta fechada e as travas e a comporta
    /// fechadas. Base das outras formas de montar e dos testes de peça.
    pub fn vazio(config: GlobeConfig, capacidade: usize) -> Self {
        let mut scene = BallScene::new(&[], FluidEnvironment::default(), capacidade.max(1));
        scene.allow_sleep = false;
        scene.micro_passos_por_contato = config.simulacao.micro_passos_por_contato;
        scene.fronteiras = config.fronteiras();
        let (rpm_roda, rpm_agitador) = (config.roda_de_pas.rpm, config.agitador.rpm);
        Self { config, scene, ciclo: None, rpm_roda, rpm_agitador, tempo: 0.0 }
    }

    /// Número da bola de índice `k` (01 a 60).
    pub fn numero(&self, k: usize) -> usize {
        k + 1
    }

    /// Números sorteados até agora, na ordem.
    pub fn numeros_sorteados(&self) -> Vec<usize> {
        self.ciclo.as_ref().map_or(Vec::new(), |c| c.sorteadas.iter().map(|&k| k + 1).collect())
    }

    pub fn estado(&self) -> Option<EstadoSorteio> {
        self.ciclo.as_ref().map(|c| c.estado)
    }

    /// Avança um subpasso do modo: o ciclo lê os sensores e comanda as peças; depois, a física.
    pub fn passo(&mut self, dt: f64) {
        if self.ciclo.is_some() {
            let entradas = self.entradas();
            let comandos = self.ciclo.as_mut().expect("ciclo").passo(&entradas, dt);
            self.comandar(&comandos, dt);
            // Só permitir repouso depois da captura e da chegada à bandeja: durante o
            // sorteio as pás precisam movimentar qualquer bola que pare momentaneamente.
            self.scene.allow_sleep = self.ciclo.as_ref().is_some_and(|c| c.concluido());
        }
        self.scene.step(dt);
        self.tempo += dt;
    }

    /// Aplica os comandos às peças: travas, rotação dos dois rotores, gaveta (com velocidade
    /// limitada, parando exatamente no fim do curso) e comporta.
    pub fn comandar(&mut self, c: &Comandos, dt: f64) {
        let (roda, agitador) = (&self.config.roda_de_pas, &self.config.agitador);
        let rpm = |normal: f64, lento: f64| c.ligado * (lento.min(normal) + (normal - lento.min(normal)) * c.mistura);
        let giro_roda = roda.sentido * rpm_para_rad_s(rpm(self.rpm_roda, roda.rpm_lento));
        let giro_agitador = agitador.sentido * rpm_para_rad_s(rpm(self.rpm_agitador, agitador.rpm_lento));
        let gaveta = &self.config.captura.gaveta;
        let f = &mut self.scene.fronteiras;
        f.rotores[ROTOR_RODA].giro = giro_roda;
        f.rotores[ROTOR_AGITADOR].giro = giro_agitador;
        if let Some(tambor) = f.tambor.as_mut() {
            tambor.giro_tras = if self.config.camara.parede_de_tras_gira { giro_roda } else { 0.0 };
        }
        f.placas[PLACA_TRAVA].ativa = !c.travas_abertas;
        f.placas[PLACA_COMPORTA].ativa = !c.comporta_aberta;
        let alvo = if c.gaveta_aberta { -gaveta.curso_m } else { 0.0 };
        let posicao = f.moveis[MOVEL_GAVETA].deslocamento.z;
        let velocidade = ((alvo - posicao) / dt).clamp(-gaveta.velocidade_m_s, gaveta.velocidade_m_s);
        f.moveis[MOVEL_GAVETA].velocidade = DVec3::Z * velocidade;
    }

    /// Muda a rotação normal dos dois rotores (rpm, com o sentido do JSON). Sem ciclo, vale já.
    pub fn definir_rpm(&mut self, rpm_roda: f64, rpm_agitador: f64) {
        self.rpm_roda = rpm_roda;
        self.rpm_agitador = rpm_agitador;
        if self.ciclo.is_none() {
            let parado = Comandos { travas_abertas: true, ligado: 1.0, mistura: 1.0, gaveta_aberta: false, comporta_aberta: false };
            self.comandar(&parado, self.config.passo_s());
        }
    }

    pub fn angulo_roda(&self) -> f64 {
        self.scene.fronteiras.rotores[ROTOR_RODA].angulo
    }

    pub fn angulo_agitador(&self) -> f64 {
        self.scene.fronteiras.rotores[ROTOR_AGITADOR].angulo
    }

    /// Abertura da gaveta: 0 fechada (bolso sobre o canal), 1 aberta (bolso sob o furo).
    pub fn abertura_da_gaveta(&self) -> f64 {
        -self.scene.fronteiras.moveis[MOVEL_GAVETA].deslocamento.z / self.config.captura.gaveta.curso_m
    }

    pub fn travas_abertas(&self) -> bool {
        !self.scene.fronteiras.placas[PLACA_TRAVA].ativa
    }

    pub fn comporta_aberta(&self) -> bool {
        !self.scene.fronteiras.placas[PLACA_COMPORTA].ativa
    }

    /// Sensores lógicos do ciclo.
    pub fn entradas(&self) -> Entradas {
        let m = self.config.medidas();
        let gaveta = &self.config.captura.gaveta;
        let z_bolso = m.z_canal + self.scene.fronteiras.moveis[MOVEL_GAVETA].deslocamento.z;
        let mut e = Entradas {
            angulo_agitador: self.angulo_agitador(),
            sentido_agitador: self.config.agitador.sentido,
            hastes: self.config.agitador.hastes.quantidade,
            comporta_livre: true,
            gaveta_fechada: self.scene.fronteiras.moveis[MOVEL_GAVETA].deslocamento.z >= -1e-9,
            ..Default::default()
        };
        for (k, b) in self.scene.balls.iter().enumerate() {
            let p = b.kin.pos;
            let r = b.profile.radius;
            // A comporta só fecha sem bola atravessando nem quicando logo abaixo dela.
            let sob_o_canal = (p.x - m.centro.x).hypot(p.z - m.z_canal) < self.config.captura.canal.raio_m + r + 0.005;
            if sob_o_canal && p.y > m.y_mesa - 0.085 && p.y < m.y_mesa + r - 0.004 {
                e.comporta_livre = false;
            }
            match self.config.lugar(p) {
                Lugar::Reservatorio => e.bolas_no_reservatorio += 1,
                Lugar::Captura => {
                    e.bolas_na_passagem += 1;
                    let no_bolso = (p.x - m.centro.x).hypot(p.z - z_bolso) <= gaveta.raio_bolso_m && p.y <= m.y_gaveta - 0.8 * r;
                    if no_bolso && e.bola_no_bolso.is_none() {
                        e.bola_no_bolso = Some(k);
                    }
                }
                Lugar::Suporte => {
                    if p.y - m.y_mesa <= r + 0.006 && b.kin.vel.length() < 0.3 && e.bola_no_suporte.is_none() {
                        e.bola_no_suporte = Some(k);
                    }
                }
                Lugar::Bandeja => {
                    // Parada: devagar e apoiada na bandeja (o alto de um quique não conta).
                    let apoiada = p.y - self.config.y_da_bandeja(p.x - m.centro.x) <= r + 0.003;
                    if apoiada && b.kin.vel.length() < 0.05 {
                        e.bolas_paradas_na_bandeja += 1;
                    }
                }
                Lugar::Camara | Lugar::Canaleta | Lugar::Fora => {}
            }
        }
        e
    }

    pub fn telemetria(&self) -> TelemetriaGlobo {
        let m = self.config.medidas();
        let mut t = TelemetriaGlobo {
            energia_cinetica_j: self.scene.kinetic_energy(),
            energia_total_j: self.scene.total_energy(),
            pares_em_contato: self.scene.last_stats.pares_em_contato,
            ..Default::default()
        };
        let mut acima = 0;
        let mut penetracao: f64 = 0.0;
        for b in &self.scene.balls {
            let d = b.kin.pos - m.centro;
            match self.config.lugar(b.kin.pos) {
                Lugar::Reservatorio => t.no_reservatorio += 1,
                Lugar::Camara => {
                    t.na_camara += 1;
                    if d.y > 0.0 {
                        acima += 1;
                    }
                    let ao_fundo = if d.z >= 0.0 { d.x.hypot(d.y) } else { d.length() };
                    let no_furo = d.z >= 0.0
                        && self.scene.fronteiras.tambor.as_ref().is_some_and(|tambor| {
                            tambor.toque_parede(b.kin.pos, b.profile.radius).profundidade < -1.0
                        });
                    if !no_furo {
                        let raio_local = if d.z >= 0.0 { self.config.camara.perfil_frontal.raio_em(d.z) } else { m.raio };
                        penetracao = penetracao.max(ao_fundo + b.profile.radius - raio_local);
                    }
                    penetracao = penetracao.max(d.z + b.profile.radius - m.frente_z);
                }
                Lugar::Captura | Lugar::Suporte => t.na_captura += 1,
                Lugar::Canaleta => t.nas_rampas += 1,
                Lugar::Bandeja => t.na_bandeja += 1,
                Lugar::Fora => t.bolas_fora_da_camara += 1,
            }
        }
        t.fracao_acima_do_centro = acima as f64 / t.na_camara.max(1) as f64;
        t.maior_penetracao_na_parede_mm = penetracao.max(0.0) * 1e3;
        t
    }
}

/// Posições iniciais numa grade dentro da câmara, de baixo para cima, longe das paredes e dos
/// rotores. Determinístico: a mesma configuração dá as mesmas posições.
fn posicoes_na_camara(config: &GlobeConfig, fronteiras: &Fronteiras, raio_bola: f64, n: usize) -> Vec<DVec3> {
    let m = config.medidas();
    let s = config.bolas.espaco_inicial_m;
    let folga = 0.004;
    let livre_ate = m.raio - raio_bola - folga;
    let passos = ((m.raio + m.frente_z) / s).ceil() as i32;
    let mut candidatos = Vec::new();
    for iy in -passos..=passos {
        for ix in -passos..=passos {
            for iz in -passos..=passos {
                let p = DVec3::new(ix as f64 * s, iy as f64 * s, iz as f64 * s);
                let dentro = if p.z >= 0.0 {
                    p.x.hypot(p.y) <= config.camara.perfil_frontal.raio_em(p.z) - raio_bola - folga && p.z <= m.frente_z - raio_bola - folga
                } else {
                    p.length() <= livre_ate
                };
                if !dentro {
                    continue;
                }
                let mundo = m.centro + p;
                let livre = fronteiras
                    .formas()
                    .filter(|id| matches!(id, FormaId::Rotor(_, _)))
                    .all(|id| fronteiras.toque(id, mundo, raio_bola, 0.0).profundidade < -folga);
                if livre {
                    candidatos.push(mundo);
                }
            }
        }
    }
    candidatos.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)).then(a.z.total_cmp(&b.z)));
    candidatos.truncate(n);
    assert_eq!(candidatos.len(), n, "a grade inicial não coube {n} bolas na câmara");
    candidatos
}

/// Posições iniciais nos tubos: a bola de número `k + 1` no tubo do final dela, a menor embaixo.
/// A semente desloca cada bola até 1,5 mm dentro da folga do tubo; é isso que muda o sorteio.
fn posicoes_nos_tubos(config: &GlobeConfig, raio_bola: f64, n: usize) -> Vec<DVec3> {
    let m = config.medidas();
    let res = &config.reservatorio;
    let mut gerador = Gerador(config.bolas.semente.max(1));
    let folga = (res.raio_interno_m - raio_bola - 0.0005).clamp(0.0, 0.0015);
    (0..n)
        .map(|k| {
            let (tubo, fila) = config.tubo_e_fila(k + 1);
            let (dx, dz) = (gerador.uniforme(-folga, folga) * 0.7, gerador.uniforme(-folga, folga) * 0.7);
            DVec3::new(
                m.centro.x + config.x_do_tubo(tubo) + dx,
                m.y_trava + raio_bola + 0.0005 + fila as f64 * (2.0 * raio_bola + res.folga_entre_bolas_m),
                m.z_tubos + dz,
            )
        })
        .collect()
}

/// Resultado do benchmark de CPU do globo (`--benchmark-globo`).
#[derive(Debug, Clone, serde::Serialize)]
pub struct GlobeBenchmarkReport {
    pub tarefa: &'static str,
    pub bola: &'static str,
    pub bolas: usize,
    pub passo_s: f64,
    pub hz: f64,
    pub subpassos: usize,
    pub micro_passos_por_contato: usize,
    pub tempo_simulado_s: f64,
    pub tempo_cpu_s: f64,
    pub razao_cpu_por_tempo_simulado: f64,
    pub orcamento_razao: f64,
    pub dentro_do_orcamento: bool,
    pub compilacao: &'static str,
    pub rpm_roda_de_pas: f64,
    pub rpm_agitador: f64,
    pub parede_de_tras_gira: bool,
    pub fracao_media_acima_do_centro: f64,
    pub bolas_fora_da_camara: usize,
    pub maior_penetracao_na_parede_mm: f64,
    pub media_de_pares_em_contato: f64,
    pub media_de_bolas_em_ilhas: f64,
    pub micro_passos_por_segundo_simulado: f64,
    pub energia_cinetica_media_j: f64,
    pub observacao: &'static str,
}

/// Benchmark da mistura: 60 bolas de sorteio já dentro da câmara, rotores na rotação normal do
/// JSON, 30 s simulados no passo real do modo (240 Hz × 4 subpassos). Mede só o laço da física;
/// conta as bolas fora da câmara a cada 0,1 s.
pub fn run_globe_benchmark() -> GlobeBenchmarkReport {
    const SEGUNDOS: f64 = 30.0;
    const ORCAMENTO: f64 = 0.5;
    let config = carregar_config();
    let dt = config.passo_s();
    let mut globo = Globe::new(config.clone());
    let passos = (SEGUNDOS / dt).round() as usize;
    let amostra = (0.1 / dt).round() as usize;
    let (mut soma_pares, mut soma_bolas_ilhas, mut micro) = (0usize, 0usize, 0usize);
    let (mut soma_acima, mut soma_energia, mut amostras) = (0.0, 0.0, 0usize);
    let mut fora_max = 0usize;
    let mut penetracao: f64 = 0.0;
    let inicio = std::time::Instant::now();
    for passo in 0..passos {
        globo.passo(dt);
        let s = globo.scene.last_stats;
        soma_pares += s.pares_em_contato;
        soma_bolas_ilhas += s.bolas_em_ilhas;
        micro += s.micro_passos;
        if passo % amostra == 0 {
            let t = globo.telemetria();
            fora_max = fora_max.max(t.bolas_fora_da_camara);
            penetracao = penetracao.max(t.maior_penetracao_na_parede_mm);
            if passo as f64 * dt >= 10.0 {
                soma_acima += t.fracao_acima_do_centro;
                soma_energia += t.energia_cinetica_j;
                amostras += 1;
            }
        }
    }
    let tempo_cpu = inicio.elapsed().as_secs_f64();
    let razao = tempo_cpu / SEGUNDOS;
    let amostras = amostras.max(1) as f64;
    GlobeBenchmarkReport {
        tarefa: "TASK-RF-031",
        bola: CANONICAL_LOTTERY_DRAW.name,
        bolas: globo.scene.balls.len(),
        passo_s: dt,
        hz: config.simulacao.hz,
        subpassos: config.simulacao.subpassos,
        micro_passos_por_contato: config.simulacao.micro_passos_por_contato,
        tempo_simulado_s: SEGUNDOS,
        tempo_cpu_s: tempo_cpu,
        razao_cpu_por_tempo_simulado: razao,
        orcamento_razao: ORCAMENTO,
        dentro_do_orcamento: razao <= ORCAMENTO,
        compilacao: if cfg!(debug_assertions) { "debug" } else { "release" },
        rpm_roda_de_pas: config.roda_de_pas.rpm,
        rpm_agitador: config.agitador.rpm,
        parede_de_tras_gira: config.camara.parede_de_tras_gira,
        fracao_media_acima_do_centro: soma_acima / amostras,
        bolas_fora_da_camara: fora_max,
        maior_penetracao_na_parede_mm: penetracao,
        media_de_pares_em_contato: soma_pares as f64 / passos as f64,
        media_de_bolas_em_ilhas: soma_bolas_ilhas as f64 / passos as f64,
        micro_passos_por_segundo_simulado: micro as f64 / SEGUNDOS,
        energia_cinetica_media_j: soma_energia / amostras,
        observacao: "Mistura contínua, sem o ciclo do sorteio. Tempo de CPU de um núcleo, só o laço da física, no passo real do modo; a fração acima do centro e a energia são médias dos últimos 20 s.",
    }
}

/// Resultado do benchmark do sorteio completo (`--benchmark-sorteio`).
#[derive(Debug, Clone, serde::Serialize)]
pub struct SorteioBenchmarkReport {
    pub tarefa: &'static str,
    pub bola: &'static str,
    pub bolas: usize,
    pub semente: u64,
    pub passo_s: f64,
    pub tempo_simulado_s: f64,
    pub tempo_cpu_s: f64,
    pub razao_cpu_por_tempo_simulado: f64,
    pub orcamento_razao: f64,
    pub dentro_do_orcamento: bool,
    pub compilacao: &'static str,
    pub concluido: bool,
    pub bolas_sorteadas: usize,
    pub numeros: Vec<usize>,
    pub repetidas: usize,
    pub bolas_fora: usize,
    pub capturas_com_mais_de_uma_bola: usize,
    pub capturas_vazias: usize,
    pub instantes_das_capturas_s: Vec<f64>,
    pub intervalo_medio_entre_capturas_s: f64,
    pub bolas_na_bandeja: usize,
    pub bolas_na_camara: usize,
    /// Onde cada bola sorteada terminou, na ordem do sorteio
    pub lugar_das_sorteadas: Vec<Lugar>,
    /// Posição final de cada sorteada: x a partir do eixo do canal e y a partir do tampo da mesa (m)
    pub posicao_das_sorteadas_m: Vec<[f64; 2]>,
    pub fracao_media_acima_do_centro_na_mistura: f64,
    pub rpm_agitador: f64,
    pub rpm_roda_de_pas: f64,
    pub observacao: &'static str,
}

/// Sorteio completo no passo real do modo: carga pelos tubos, mistura e as capturas, até o ciclo
/// terminar (ou `limite_s`). Mede só o laço da física e do ciclo.
pub fn rodar_sorteio(semente: u64, limite_s: f64) -> SorteioBenchmarkReport {
    const ORCAMENTO: f64 = 0.5;
    let mut config = carregar_config();
    config.bolas.semente = semente;
    let dt = config.passo_s();
    let mut globo = Globe::novo_sorteio(config.clone(), true);
    let amostra = (0.1 / dt).round() as usize;
    let mut fora_max = 0usize;
    let (mut soma_acima, mut amostras) = (0.0, 0usize);
    let mut passo = 0usize;
    let inicio = std::time::Instant::now();
    while globo.tempo < limite_s && !globo.ciclo.as_ref().is_some_and(|c| c.concluido()) {
        globo.passo(dt);
        if passo.is_multiple_of(amostra) {
            let t = globo.telemetria();
            fora_max = fora_max.max(t.bolas_fora_da_camara);
            if globo.estado() == Some(EstadoSorteio::Mixing) {
                soma_acima += t.fracao_acima_do_centro;
                amostras += 1;
            }
        }
        passo += 1;
    }
    let tempo_cpu = inicio.elapsed().as_secs_f64();
    let ciclo = globo.ciclo.as_ref().expect("ciclo");
    let numeros = globo.numeros_sorteados();
    let mut unicos = numeros.clone();
    unicos.sort_unstable();
    unicos.dedup();
    let instantes = ciclo.instantes_das_capturas.clone();
    let intervalo = if instantes.len() > 1 {
        (instantes[instantes.len() - 1] - instantes[0]) / (instantes.len() - 1) as f64
    } else {
        0.0
    };
    let t = globo.telemetria();
    let medidas = globo.config.medidas();
    let finais: Vec<DVec3> = ciclo.sorteadas.iter().map(|&k| globo.scene.balls[k].kin.pos).collect();
    let razao = tempo_cpu / globo.tempo.max(1e-9);
    SorteioBenchmarkReport {
        tarefa: "TASK-RF-031",
        bola: CANONICAL_LOTTERY_DRAW.name,
        bolas: globo.scene.balls.len(),
        semente,
        passo_s: dt,
        tempo_simulado_s: globo.tempo,
        tempo_cpu_s: tempo_cpu,
        razao_cpu_por_tempo_simulado: razao,
        orcamento_razao: ORCAMENTO,
        dentro_do_orcamento: razao <= ORCAMENTO,
        compilacao: if cfg!(debug_assertions) { "debug" } else { "release" },
        concluido: ciclo.concluido(),
        bolas_sorteadas: numeros.len(),
        repetidas: numeros.len() - unicos.len(),
        numeros,
        bolas_fora: fora_max,
        capturas_com_mais_de_uma_bola: ciclo.capturas_com_mais_de_uma_bola,
        capturas_vazias: ciclo.capturas_vazias,
        instantes_das_capturas_s: instantes,
        intervalo_medio_entre_capturas_s: intervalo,
        bolas_na_bandeja: t.na_bandeja,
        bolas_na_camara: t.na_camara,
        lugar_das_sorteadas: finais.iter().map(|&p| globo.config.lugar(p)).collect(),
        posicao_das_sorteadas_m: finais.iter().map(|p| [p.x - medidas.centro.x, p.y - medidas.y_mesa]).collect(),
        fracao_media_acima_do_centro_na_mistura: soma_acima / amostras.max(1) as f64,
        rpm_agitador: config.agitador.rpm,
        rpm_roda_de_pas: config.roda_de_pas.rpm,
        observacao: "Sorteio completo: carga, mistura e 6 capturas. Os campos historicamente chamados tempo_cpu_s e razao_cpu_por_tempo_simulado medem tempo de relógio decorrido no laço, não tempo de CPU, e incluem preempções.",
    }
}

/// Benchmark do sorteio com a semente do JSON.
pub fn run_sorteio_benchmark() -> SorteioBenchmarkReport {
    rodar_sorteio(carregar_config().bolas.semente, 150.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::kinematic::{CascaEsferica, JanelaPlana, ZONA_TODAS};
    use crate::physics::profile::SpinDecayModel;
    use crate::physics::solver::{step_single_ball, CollisionPlane, SURFACE_RIGID_CONCRETE};

    fn perfil_vacuo(e: f64) -> BallProfile {
        let mut p = CANONICAL_LOTTERY_DRAW;
        let tabela: &'static [(f64, f64)] = Box::leak(vec![(0.0, e), (100.0, e)].into_boxed_slice());
        p.cor_vs_speed = tabela;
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

    /// Cena com uma bola e só as fronteiras dadas.
    fn cena_com(fronteiras: Fronteiras, env: FluidEnvironment, perfil: BallProfile, pos: DVec3, vel: DVec3) -> BallScene {
        let mut cena = BallScene::new(&[], env, 1);
        cena.allow_sleep = false;
        cena.micro_passos_por_contato = 50;
        cena.fronteiras = fronteiras;
        cena.add_ball(perfil, pos, vel, DVec3::ZERO, 7);
        cena
    }

    /// Comandos com os rotores parados.
    fn pecas(gaveta_aberta: bool, comporta_aberta: bool) -> Comandos {
        Comandos { travas_abertas: true, ligado: 0.0, mistura: 0.0, gaveta_aberta, comporta_aberta }
    }

    /// Avança o globo `segundos` com os comandos dados, sem o ciclo.
    fn avancar(globo: &mut Globe, c: &Comandos, segundos: f64) {
        let dt = globo.config.passo_s();
        for _ in 0..(segundos / dt).round() as usize {
            globo.comandar(c, dt);
            globo.scene.step(dt);
        }
    }

    /// Menor distância, no meio-plano (raio, z), de um ponto ao segmento da haste.
    fn distancia_a_haste(h: &HastesConfig, raio: f64, z: f64) -> f64 {
        let (ax, az, bx, bz) = (h.base_raio_m, h.base_z_m, h.ponta_raio_m, h.ponta_z_m);
        let (ux, uz) = (bx - ax, bz - az);
        let t = (((raio - ax) * ux + (z - az) * uz) / (ux * ux + uz * uz)).clamp(0.0, 1.0);
        (raio - ax - t * ux).hypot(z - az - t * uz)
    }

    #[test]
    fn sorteio_bolas_nao_ficam_presas_nas_pas_do_agitador() {
        let config = carregar_config();
        let mut g = Globe::novo_sorteio(config.clone(), true);
        let dt = g.config.passo_s();
        // Roda 6 s (carga + mistura em velocidade nominal) e depois para os rotores (como no
        // fim do ciclo / desaceleração observada pelo mantenedor).
        for _ in 0..(6.0 / dt) as usize {
            g.passo(dt);
        }
        // Mede se alguma bola gira presa junto ao agitador durante 3 s (~2,8 voltas)
        let ang_ini = g.angulo_agitador();
        let mut acompanha = vec![0usize; g.scene.balls.len()];
        let c = g.config.centro();
        for passo in 0..(3.0 / dt) as usize {
            g.passo(dt);
            if passo % 24 == 0 {
                let d_ang = g.angulo_agitador() - ang_ini;
                for (i, b) in g.scene.balls.iter().enumerate() {
                    let rel = b.kin.pos - c;
                    let r = rel.x.hypot(rel.y);
                    // Bola perto da parede na região frontal das pás (z > 0.06) e velocidade
                    // quase igual à velocidade tangencial do agitador indica arrasto/travamento.
                    if rel.z > 0.06 && r > 0.22 {
                        let w = g.scene.fronteiras.rotores[ROTOR_AGITADOR].giro;
                        let v_pa = DVec3::new(-w * rel.y, w * rel.x, 0.0);
                        if (b.kin.vel - v_pa).length() < 0.15 {
                            acompanha[i] += 1;
                        } else {
                            acompanha[i] = 0;
                        }
                    } else {
                        acompanha[i] = 0;
                    }
                    let _ = d_ang;
                }
            }
        }
        // Agora zera os rotores e deixa a gravidade atuar por 2 s: nenhuma bola pode ficar
        // pendurada acima da pilha no fundo!
        g.ciclo = None;
        g.definir_rpm(0.0, 0.0);
        for _ in 0..(2.0 / dt) as usize {
            g.passo(dt);
        }
        let rot = &g.scene.fronteiras.rotores[ROTOR_AGITADOR];
        let q_inv = DQuat::from_rotation_z(-rot.angulo);
        let mut presas = Vec::new();
        for (i, b) in g.scene.balls.iter().enumerate() {
            let rel = b.kin.pos - c;
            if rel.y > -0.10 && b.kin.vel.length() < 0.05 {
                let p_local = q_inv.mul_vec3(rel);
                let toques: Vec<(&str, f64)> = rot.formas.iter().filter_map(|f| {
                    let (_, dist, _) = super::super::body_contact::rounded_box_hit(f, p_local, b.profile.radius);
                    (dist < 0.005).then_some((f.name, dist * 1e3))
                }).collect();
                println!("BOLA PRESA #{}: rel={rel:?} local={p_local:?} toques={toques:?}", i + 1);
                presas.push((i + 1, rel, acompanha[i]));
            }
        }
        assert!(
            presas.is_empty(),
            "bolas penduradas/presas nas pás após parar os rotores: {presas:?}"
        );
        let max_arrasto = acompanha.iter().copied().max().unwrap_or(0);
        assert!(
            max_arrasto < 35,
            "bola acompanhou a pá presa durante {:.2} s consecutivos",
            max_arrasto as f64 * 24.0 * dt
        );
    }

    #[test]
    fn sorteio_pa_avanca_no_sentido_do_giro_sem_mover_fixacao() {
        let config = carregar_config();
        let f = config.fronteiras();
        let ag = &config.agitador;
        let formas = &f.rotores[ROTOR_AGITADOR].formas;
        let suportes: Vec<&RoundedBox> = formas.iter().filter(|p| p.name == "pedestal da asa").collect();
        let pontas = if suportes.is_empty() {
            formas.iter().filter(|p| p.name == "haste").collect::<Vec<_>>()
        } else {
            suportes
        };
        for suporte in pontas {
            let ponta = suporte.center + suporte.rotation.mul_vec3(DVec3::X * suporte.half_extents.x);
            let distancia = formas.iter().filter(|p| p.name == "asa")
                .map(|p| super::super::body_contact::rounded_box_hit(p, ponta, 0.0).1.abs())
                .fold(f64::INFINITY, f64::min);
            assert!(distancia < 0.002, "fixação fora da pá: {distancia}");
        }
        for pa in formas.iter().filter(|p| p.name == "asa") {
            let radial = DVec3::new(pa.center.x, pa.center.y, 0.0).normalize_or_zero();
            let tangente = DVec3::Z.cross(radial) * ag.sentido;
            assert!(pa.rotation.mul_vec3(DVec3::Z).dot(tangente) > 0.94);
        }
    }

    #[test]
    fn sorteio_abas_das_hastes_abrem_para_fora_sem_soltar_da_placa() {
        let config = carregar_config();
        let f = config.fronteiras();
        let formas = &f.rotores[ROTOR_AGITADOR].formas;
        for aba in formas.iter().filter(|p| p.name == "aba da asa") {
            let fixacao = aba.center + aba.rotation.mul_vec3(DVec3::X) * (aba.half_extents.x + aba.rounding);
            let distancia = formas.iter().filter(|p| p.name == "asa")
                .map(|p| super::super::body_contact::rounded_box_hit(p, fixacao, 0.0).1.abs())
                .fold(f64::INFINITY, f64::min);
            assert!(distancia < 0.003, "aba solta da placa: {distancia}");
        }
    }

    #[test]
    fn sorteio_perfil_conduz_para_saida_e_boca_e_menor() {
        let config = carregar_config();
        let f = config.fronteiras();
        let tambor = f.tambor.as_ref().unwrap();
        let perfil = config.camara.perfil_frontal;
        let z_saida = config.captura.furo.z_m;
        assert!(config.reservatorio.z_m > 0.0 && z_saida > 0.0, "tubos e furo devem ficar à frente da divisão traseira");
        assert!(perfil.raio_em(z_saida) > perfil.raio_em(0.0) + 0.004);
        assert!(perfil.raio_em(z_saida) > perfil.raio_em(config.camara.comprimento_faixa_m) + 0.030);
        // Perfil suave de taça sem vinco no pico nem rampa reta de inclinação constante.
        let salto_pico = (perfil.inclinacao_em(z_saida - 1e-4) - perfil.inclinacao_em(z_saida + 1e-4)).abs();
        assert!(salto_pico < 0.01, "vinco brusco no maior diâmetro: salto de inclinação {salto_pico}");
        let curvatura_frente = (perfil.inclinacao_em(z_saida + 0.04) - perfil.inclinacao_em(config.camara.comprimento_faixa_m - 0.02)).abs();
        assert!(curvatura_frente > 0.10, "rampa frontal reta sem curvatura de taça: {curvatura_frente}");
        for z in [0.0005, 0.15, 0.25] {
            // Fora do recorte da saída: a normal deve conduzir para o maior raio.
            let p = config.centro() + DVec3::new(0.0, -perfil.raio_em(z) + 0.02, z);
            let t = tambor.toque_parede(p, 0.025);
            assert!(t.normal.y > 0.9 && t.profundidade > 0.0);
            assert!(t.normal.z * (z_saida - z) > 0.0, "normal em z={z} aponta para longe da saída ({:?})", t.normal);
            assert!((t.ponto.y - config.centro().y).abs() <= perfil.raio_em(t.ponto.z - config.centro().z) + 1e-9);
        }
    }

    #[test]
    fn sorteio_bola_na_frente_escoa_pela_parede_sem_rotores() {
        let config = carregar_config();
        let mut g = Globe::vazio(config, 1);
        for indice in [ROTOR_RODA, ROTOR_AGITADOR] { g.scene.fronteiras.rotores[indice].formas.clear(); }
        let z = 0.238;
        let r = CANONICAL_LOTTERY_DRAW.radius;
        let perfil = g.config.camara.perfil_frontal;
        let inclinacao = perfil.inclinacao_em(z);
        let normal = DVec3::new(0.0, 1.0, inclinacao).normalize_or_zero();
        let parede = g.config.centro() + DVec3::new(0.0, -perfil.raio_em(z), z);
        g.scene.add_ball(CANONICAL_LOTTERY_DRAW, parede + normal * (r + 0.001), DVec3::ZERO, DVec3::ZERO, 7);
        let inicio = g.scene.balls[0].kin.pos.z;
        let dt = g.config.passo_s();
        for _ in 0..(1.0 / dt) as usize { g.passo(dt); }
        assert!(g.scene.balls[0].kin.pos.z < inicio - 0.01, "bola não escoou em direção à saída");
    }

    #[test]
    fn globo_geometria_bate_com_o_json() {
        let config = carregar_config();
        let f = config.fronteiras();
        let m = config.medidas();
        let h = &config.agitador.hastes;
        let bola = CANONICAL_LOTTERY_DRAW.radius;
        // A ponta da haste 0 no ângulo zero fica onde o JSON diz.
        let agitador = &f.rotores[ROTOR_AGITADOR];
        let haste = &agitador.formas[1];
        assert_eq!(haste.name, "haste");
        let ponta = haste.center + haste.rotation.mul_vec3(DVec3::X * haste.half_extents.x);
        assert!((ponta - DVec3::new(h.ponta_raio_m, 0.0, h.ponta_z_m)).length() < 1e-9, "ponta da haste em {ponta:?}");
        // Folga pequena na borda de ataque (a pá varre a parede sem deixar bola passar por baixo)
        // e todas as quinas estritamente dentro da câmara.
        let folga_max_asa = if config.agitador.asa.inclinacao_concha_graus > 0.0 { 0.032 } else { 0.015 };
        for forma in agitador.formas.iter().filter(|s| s.name == "asa" || s.name == "aba da asa") {
            let mut menor_folga_asa = f64::INFINITY;
            for sx in [-1.0, 1.0] {
                for sy in [-1.0, 1.0] {
                    for sz in [-1.0, 1.0] {
                        let local = DVec3::new(sx * forma.half_extents.x, sy * forma.half_extents.y, sz * forma.half_extents.z);
                        let p = forma.center + forma.rotation.mul_vec3(local);
                        let folga = config.camara.perfil_frontal.raio_em(p.z) - p.x.hypot(p.y) - forma.rounding;
                        assert!(folga > 0.001, "a pá atravessa a parede: folga={folga:.4}");
                        menor_folga_asa = menor_folga_asa.min(folga);
                        if forma.name == "asa" {
                            assert!(folga < folga_max_asa, "há espaço demais sob a pá: {folga}");
                        }
                        assert!(p.z + forma.rounding < m.frente_z - 0.005, "a pá encosta na janela");
                    }
                }
            }
            if forma.name == "asa" {
                assert!(menor_folga_asa < 0.012, "borda de ataque longe demais da parede: {menor_folga_asa}");
            }
        }
        // As pás ficam rentes à parede (a bola encosta na face, não na beira) e longe da haste que
        // cruza por elas no sentido contrário.
        let roda = &f.rotores[ROTOR_RODA];
        let (mut maior_folga, mut menor_folga, mut menor_distancia): (f64, f64, f64) = (0.0, 1.0, 1.0);
        let mut frente_roda = f64::NEG_INFINITY;
        for forma in roda.formas.iter().filter(|s| s.name == "pa") {
            for i in 0..=10 {
                for j in 0..=10 {
                    let local = DVec3::new(
                        forma.half_extents.x * (i as f64 / 5.0 - 1.0),
                        0.0,
                        forma.half_extents.z * (j as f64 / 5.0 - 1.0),
                    );
                    let p = forma.center + forma.rotation.mul_vec3(local);
                    let (raio, z) = (p.x.hypot(p.y), p.z);
                    let parede = if z >= 0.0 { config.camara.perfil_frontal.raio_em(z) - raio } else { m.raio - raio.hypot(z) };
                    menor_folga = menor_folga.min(parede - forma.rounding);
                    if i == 0 {
                        maior_folga = maior_folga.max(parede - forma.rounding);
                    }
                    menor_distancia = menor_distancia.min(distancia_a_haste(h, raio, z) - forma.rounding - h.raio_m);
                    frente_roda = frente_roda.max(z + forma.rounding);
                }
            }
        }
        let (mut tras_asa, mut frente_asa) = (f64::INFINITY, f64::NEG_INFINITY);
        for forma in agitador.formas.iter().filter(|s| s.name == "asa") {
            for sy in [-1.0, 1.0] {
                for sz in [-1.0, 1.0] {
                    let p = forma.center + forma.rotation.mul_vec3(DVec3::new(0.0, sy * forma.half_extents.y, sz * forma.half_extents.z));
                    tras_asa = tras_asa.min(p.z - forma.rounding);
                    frente_asa = frente_asa.max(p.z + forma.rounding);
                }
            }
        }
        let z_centro = config.captura.furo.z_m;
        let r_furo = config.captura.furo.raio_m;
        assert!(frente_roda < z_centro - r_furo, "hélices traseiras alcançam o furo de saída: frente={frente_roda:.3}, furo={z_centro:.3}");
        assert!(tras_asa > z_centro + r_furo, "pás das hastes alcançam o furo de saída: tras={tras_asa:.3}, furo={z_centro:.3}");
        let z_tubos = config.reservatorio.z_m;
        let r_tubo = config.reservatorio.raio_interno_m;
        assert!(frente_roda < z_tubos - r_tubo, "hélices traseiras passam sob os tubos: frente={frente_roda:.3}, tubos={z_tubos:.3}");
        assert!(tras_asa > z_tubos + r_tubo + 0.008, "pás das hastes passam sob os tubos: tras={tras_asa:.3}, frente_tubo={:.3}", z_tubos + r_tubo);
        let vao_central = tras_asa - frente_roda;
        assert!(vao_central > 2.0 * bola && vao_central < 4.0 * bola, "vão livre entre pás ({vao_central:.3} m) fora da faixa para abrigar o furo sem sobreposição");
        assert!(frente_asa < m.frente_z - 0.010, "pás das hastes próximas demais da boca: frente={frente_asa:.3}, boca={:.3}", m.frente_z);
        println!(
            "pás: folga na parede de {:.1} a {:.1} mm; distância mínima à haste {:.1} mm",
            menor_folga * 1e3,
            maior_folga * 1e3,
            menor_distancia * 1e3
        );
        assert!(menor_folga > 0.001, "a pá entra na parede");
        assert!(maior_folga < 0.8 * bola, "a beira da pá passa alto demais sobre a parede");
        assert!(menor_distancia >= 0.045, "a pá passa a {:.1} mm da haste", menor_distancia * 1e3);
        // O bolso da gaveta é do tamanho de uma bola, com folga pequena.
        let gaveta = &config.captura.gaveta;
        assert!(gaveta.altura_m > 2.0 * bola && gaveta.altura_m < 2.0 * bola + 0.004);
        assert!(gaveta.curso_m > config.captura.furo.raio_m + gaveta.raio_bolso_m, "o bolso fechado ainda cruza o furo");
        // As 60 bolas cabem na câmara e nos tubos, sem tocar em nada e sem nenhuma fora.
        let globo = Globe::new(config.clone());
        assert_eq!(globo.scene.balls.len(), 60);
        assert_eq!(globo.telemetria().na_camara, 60);
        let sorteio = Globe::novo_sorteio(config.clone(), false);
        let t = sorteio.telemetria();
        assert_eq!((t.no_reservatorio, t.bolas_fora_da_camara), (60, 0));
        // Um tubo por final de número, a menor embaixo.
        assert_eq!(config.tubo_e_fila(1), (0, 0));
        assert_eq!(config.tubo_e_fila(51), (0, 5));
        assert_eq!(config.tubo_e_fila(9), (8, 0));
        assert_eq!(config.tubo_e_fila(10), (9, 0));
        assert_eq!(config.tubo_e_fila(60), (9, 5));
    }

    #[test]
    fn globo_beira_do_furo_e_continua_entre_o_tambor_e_o_tubo() {
        let config = carregar_config();
        let f = config.fronteiras();
        let m = config.medidas();
        let r = CANONICAL_LOTTERY_DRAW.radius;
        let furo = &config.captura.furo;
        let tubo_do_furo = FormaId::Tubo(config.reservatorio.tubos);
        // Sobre o furo, a parede do tambor se cala; fora dele, apoia a bola.
        let sobre = DVec3::new(m.centro.x, m.y_fundo + r - 0.001, m.z_furo);
        assert!(f.toque(FormaId::Tambor, sobre, r, 0.0).profundidade < -1.0);
        let z_lado = config.captura.furo.z_m + furo.raio_m + 0.02;
        let perfil = config.camara.perfil_frontal;
        let normal = DVec3::new(0.0, 1.0, perfil.inclinacao_em(z_lado)).normalize_or_zero();
        let ao_lado = m.centro + DVec3::new(0.0, -perfil.raio_em(z_lado), z_lado) + normal * (r - 0.001);
        let t = f.toque(FormaId::Tambor, ao_lado, r, 0.0);
        assert!((t.profundidade - 0.001).abs() < 5e-6 && t.normal.dot(normal) > 0.999);
        // A bola que entra no furo encostada na aresta: a aresta do tubo dá a mesma profundidade
        // que a parede dele logo abaixo.
        let deslocada = furo.raio_m - r + 0.0005;
        let acima = DVec3::new(m.centro.x, m.y_fundo + 0.0004, m.z_furo + deslocada);
        let abaixo = acima - DVec3::Y * 0.004;
        let (ta, tb) = (f.toque(tubo_do_furo, acima, r, 0.0), f.toque(tubo_do_furo, abaixo, r, 0.0));
        assert!((ta.profundidade - tb.profundidade).abs() < 1e-4, "aresta {:.6}, parede {:.6}", ta.profundidade, tb.profundidade);
        assert!((tb.profundidade - 0.0005).abs() < 1e-9);
        // A janela da frente só vale dentro do tambor: a bola no canal, sob o aro, não a sente.
        let no_canal = DVec3::new(m.centro.x, m.y_mesa + r, m.z_canal);
        assert!(f.toque(FormaId::TamborFrente, no_canal, r, 0.0).profundidade < -1.0);
        assert!(f.toque(FormaId::Tambor, no_canal, r, 0.0).profundidade < -1.0);
        // A bola no tubo de carga do canto, bem acima do tambor, também não.
        let no_tubo = DVec3::new(m.centro.x + config.x_do_tubo(0), m.y_trava + 0.1, m.z_tubos);
        assert!(f.toque(FormaId::Tambor, no_tubo, r, 0.0).profundidade < -1.0);
        assert_eq!(config.lugar(no_tubo), Lugar::Reservatorio);
        assert_eq!(config.lugar(no_canal), Lugar::Suporte);
        assert_eq!(config.lugar(sobre), Lugar::Camara);
    }

    #[test]
    #[ignore = "diagnóstico após o sorteio completo"]
    fn diagnostico_repouso_apos_sorteio() {
        let mut g = Globe::novo_sorteio(carregar_config(), true);
        let dt = g.config.passo_s();
        while g.tempo < 150.0 && !g.ciclo.as_ref().unwrap().concluido() { g.passo(dt); }
        assert!(g.ciclo.as_ref().unwrap().concluido());
        let inicio = std::time::Instant::now();
        for _ in 0..(10.0 / dt) as usize { g.passo(dt); }
        let dormindo = g.scene.balls.iter().filter(|b| b.kin.is_sleeping).count();
        println!("após 10 s: {dormindo} bolas dormindo; {:.2} s decorridos", inicio.elapsed().as_secs_f64());
        assert!(dormindo > 0, "nenhuma bola entrou em repouso");
    }

    #[test]
    fn sorteio_so_permite_repouso_depois_de_terminar() {
        let config = carregar_config();
        let mut globo = Globe::vazio(config, 1);
        globo.ciclo = Some(CicloSorteio::novo(globo.config.ciclo.clone(), false));
        let dt = globo.config.passo_s();
        globo.passo(dt);
        assert!(!globo.scene.allow_sleep);
        globo.ciclo.as_mut().unwrap().estado = EstadoSorteio::Finished;
        globo.passo(dt);
        assert!(globo.scene.allow_sleep);
    }

    #[test]
    fn globo_bola_assenta_no_fundo_do_tambor() {
        let mut config = carregar_config();
        config.roda_de_pas.rpm = 0.0;
        config.agitador.rpm = 0.0;
        let m = config.medidas();
        let p = CANONICAL_LOTTERY_DRAW;
        // Solta sobre o fundo da faixa, entre as pás e o furo: a bola quica, rola em vaivém pela
        // curva da parede e para na linha mais baixa.
        let mut globo = Globe::vazio(config, 1);
        let z = m.centro.z + 0.12;
        globo.scene.add_ball(p, DVec3::new(m.centro.x + 0.02, m.y_fundo + 0.15, z), DVec3::ZERO, DVec3::ZERO, 7);
        let dt = globo.config.passo_s();
        let mut penetracao: f64 = 0.0;
        for k in 0..(8.0 / dt) as usize {
            globo.scene.step(dt);
            if k as f64 * dt > 2.0 {
                penetracao = penetracao.max(globo.telemetria().maior_penetracao_na_parede_mm);
            }
        }
        let b = &globo.scene.balls[0];
        // Com o perfil inclinado, a bola escoa até o furo e apoia na gaveta fechada.
        let fundo = m.y_gaveta + p.radius;
        println!("y {:.5} (fundo {:.5}), penetração {:.3} mm, v {:.4}", b.kin.pos.y, fundo, penetracao, b.kin.vel.length());
        assert!(penetracao <= 1.0, "a bola entrou {penetracao:.3} mm na parede");
        assert!((b.kin.pos.y - fundo).abs() < 0.003, "a bola não assentou no fundo");
        assert!((b.kin.pos.z - m.z_furo).abs() < globo.config.captura.furo.raio_m);
        assert!(b.kin.vel.length() < 0.01, "a bola não parou");
    }

    /// Bola parada no fundo de uma casca esférica girando a `giro` rad/s em torno de +z, depois de
    /// 1 s: devolve o giro da bola em torno de +z e o escorregamento médio do ponto de contato em
    /// relação à parede no último 0,5 s.
    fn bola_no_fundo_da_casca(giro: f64) -> (f64, f64, f64) {
        let config = carregar_config();
        let c = config.centro();
        let r = config.camara.raio_interno_m;
        let casca = CascaEsferica {
            centro: c,
            raio: r,
            eixo: DVec3::Z,
            emenda: 1.0, // a casca inteira gira neste teste
            giro_tras: giro,
            material: config.materiais.acrilico.material("acrilico (provisorio)"),
        };
        let f = Fronteiras { casca: Some(casca), ..Default::default() };
        let dt = config.passo_s();
        let p = CANONICAL_LOTTERY_DRAW;
        let mut cena = cena_com(f, FluidEnvironment::default(), p, c + DVec3::new(0.0, -r + p.radius + 0.001, 0.0), DVec3::ZERO);
        let (mut soma, mut n) = (0.0, 0);
        for k in 0..(1.0 / dt) as usize {
            cena.step(dt);
            if k as f64 * dt >= 0.5 {
                let b = &cena.balls[0];
                let d = b.kin.pos - c;
                let normal = -d * (1.0 / d.length());
                let ponto = c + d * (r / d.length());
                let v_parede = DVec3::Z.cross(ponto - c) * giro;
                let v_ponto = b.kin.vel + b.kin.omega.cross(-normal * p.radius);
                soma += (v_ponto - v_parede).length();
                n += 1;
            }
        }
        let b = &cena.balls[0];
        (b.kin.omega.z, soma / n as f64, giro * r)
    }

    #[test]
    fn globo_casca_girando_arrasta_a_bola() {
        // No fundo, a parede girando a +3 rad/s em torno de +z anda para +x a ~1 m/s. O atrito
        // arrasta a superfície da bola junto: ela passa a girar em torno de +z e o ponto de
        // contato acompanha a parede (rolamento sem escorregar). Parada, a casca não faz isso.
        let (giro_bola, escorregamento, v_parede) = bola_no_fundo_da_casca(3.0);
        let (giro_parada, _, _) = bola_no_fundo_da_casca(0.0);
        let p = CANONICAL_LOTTERY_DRAW;
        println!(
            "giro da bola {giro_bola:.2} rad/s (parede/raio = {:.1}), escorregamento médio {escorregamento:.4} m/s, casca parada {giro_parada:.3}",
            v_parede / p.radius
        );
        assert!(giro_bola > 0.5 * v_parede / p.radius, "a casca girando não arrastou a bola");
        assert!(escorregamento < 0.1 * v_parede, "o ponto de contato não acompanhou a parede");
        assert!(giro_parada.abs() < 0.5, "a casca parada fez a bola girar");
    }

    #[test]
    fn globo_haste_lanca_a_bola() {
        let e = 0.85;
        let p = perfil_vacuo(e);
        let giro = 2.0;
        let raio_bola_no_eixo = 0.25;
        let rotor = Rotor {
            nome: "haste de teste",
            origem: DVec3::ZERO,
            eixo: DVec3::Z,
            angulo: 0.0,
            giro,
            formas: vec![RoundedBox {
                name: "haste",
                center: DVec3::new(0.2, 0.0, 0.0),
                rotation: DQuat::IDENTITY,
                half_extents: DVec3::new(0.15, 0.0, 0.0),
                rounding: 0.004,
                material: crate::physics::body_contact::SURFACE_GOAL_POST,
            }],
            zona: ZONA_TODAS,
        };
        let fronteiras = Fronteiras { rotores: vec![rotor], ..Default::default() };
        // Bola parada logo à frente da haste, no sentido do giro.
        let ang = 0.03 + (p.radius + 0.004) / raio_bola_no_eixo;
        let pos = DVec3::new(ang.cos(), ang.sin(), 0.0) * raio_bola_no_eixo;
        let mut cena = cena_com(fronteiras, vacuo(), p, pos, DVec3::ZERO);
        let dt = 1.0 / 960.0;
        for _ in 0..240 {
            cena.step(dt);
        }
        let tangente = DVec3::new(-ang.sin(), ang.cos(), 0.0);
        let v = cena.balls[0].kin.vel.dot(tangente);
        let esperado = (1.0 + e) * giro * raio_bola_no_eixo;
        println!("v tangencial {v:.4} m/s (esperado {esperado:.4})");
        assert!((v - esperado).abs() / esperado < 0.05, "a haste não lançou a (1 + e) vezes a velocidade da ponta");
    }

    fn apice_do_primeiro_rebote(passo: &mut dyn FnMut() -> DVec3, dt: f64) -> f64 {
        let mut subiu = false;
        let mut apice: f64 = 0.0;
        let mut y_anterior = f64::INFINITY;
        for _ in 0..(4.0 / dt) as usize {
            let pos = passo();
            if !subiu && pos.y > y_anterior + 1e-7 {
                subiu = true;
            }
            if subiu {
                if pos.y < apice {
                    break;
                }
                apice = pos.y;
            }
            y_anterior = pos.y;
        }
        apice
    }

    #[test]
    fn globo_micro_passo_reproduz_o_rebote_do_passo_de_uma_bola() {
        let p = CANONICAL_LOTTERY_DRAW;
        let dt = 1.0 / 960.0;
        let altura = 2.0 + p.radius;
        let env = FluidEnvironment::default();
        // Referência: o passo de uma bola contra o piso de concreto.
        let planos = CollisionPlane::flat_ground(SURFACE_RIGID_CONCRETE);
        let mut kin = crate::physics::solver::BallKinematics::new(DVec3::new(0.0, altura, 0.0), DVec3::ZERO, DVec3::ZERO);
        let mut cond = crate::physics::solver::BallCondition::from_profile(&p, 7);
        let mut gpu = crate::physics::solver::BallGpuDeformation::default();
        let ref_apice = apice_do_primeiro_rebote(
            &mut || {
                step_single_ball(&p, &mut kin, &mut cond, &mut gpu, &planos, &env, dt, true);
                kin.pos
            },
            dt,
        );
        // Cena: o mesmo piso como fronteira (plano fixo), integrado em ilha com o micro-passo novo.
        let piso = JanelaPlana { ponto: DVec3::ZERO, normal: DVec3::Y, material: SURFACE_RIGID_CONCRETE };
        let mut cena = cena_com(Fronteiras { janelas: vec![piso], ..Default::default() }, env, p, DVec3::new(0.0, altura, 0.0), DVec3::ZERO);
        let cena_apice = apice_do_primeiro_rebote(
            &mut || {
                cena.step(dt);
                cena.balls[0].kin.pos
            },
            dt,
        );
        println!("ápice: passo de uma bola {ref_apice:.4} m, ilha {cena_apice:.4} m");
        assert!(ref_apice > 1.0, "a referência não quicou");
        assert!((cena_apice - ref_apice).abs() / ref_apice < 0.02, "o rebote na ilha difere mais de 2%");
    }

    #[test]
    fn globo_60_bolas_contidas_e_energia_em_patamar() {
        let config = carregar_config();
        let dt = config.passo_s();
        let mut globo = Globe::new(config);
        let amostra = (0.25 / dt).round() as usize;
        let (mut e_1, mut e_2, mut n_1, mut n_2) = (0.0, 0.0, 0, 0);
        let (mut fora, mut soma_acima, mut n_acima) = (0, 0.0, 0);
        for k in 0..(30.0 / dt).round() as usize {
            globo.passo(dt);
            if k % amostra == 0 {
                let t = globo.telemetria();
                fora = fora.max(t.bolas_fora_da_camara);
                let tempo = k as f64 * dt;
                if (10.0..20.0).contains(&tempo) {
                    e_1 += t.energia_cinetica_j;
                    n_1 += 1;
                } else if tempo >= 20.0 {
                    e_2 += t.energia_cinetica_j;
                    n_2 += 1;
                }
                if tempo >= 5.0 {
                    soma_acima += t.fracao_acima_do_centro;
                    n_acima += 1;
                }
            }
        }
        let (m1, m2) = (e_1 / n_1.max(1) as f64, e_2 / n_2.max(1) as f64);
        let acima = soma_acima / n_acima.max(1) as f64;
        println!("fora {fora}; energia cinética média 10–20 s {m1:.4} J, 20–30 s {m2:.4} J; acima do centro {:.2}%", 100.0 * acima);
        assert_eq!(fora, 0, "bola saiu da câmara");
        assert!(m1 > 1e-3 && m2 > 1e-3, "os rotores não movem as bolas");
        assert!((m2 - m1).abs() / m1 < 0.20, "a energia cinética não ficou num patamar");
        // No vídeo da Caixa as bolas ocupam o globo inteiro durante a mistura.
        assert!(acima > 0.15, "só {:.2}% das bolas acima do centro: a mistura não levanta as bolas", 100.0 * acima);
    }

    #[test]
    fn globo_rotores_parados_energia_so_cai() {
        let mut config = carregar_config();
        config.roda_de_pas.rpm = 0.0;
        config.agitador.rpm = 0.0;
        let dt = config.passo_s();
        let mut globo = Globe::new(config);
        let e0 = globo.telemetria().energia_total_j;
        let amostra = (0.1 / dt).round() as usize;
        let mut anterior = e0;
        let mut maior_subida: f64 = 0.0;
        for k in 0..(5.0 / dt).round() as usize {
            globo.passo(dt);
            if k % amostra == 0 {
                let e = globo.telemetria().energia_total_j;
                maior_subida = maior_subida.max(e - anterior);
                anterior = e;
            }
        }
        let e_fim = globo.telemetria().energia_total_j;
        println!("energia {e0:.4} J -> {e_fim:.4} J; maior subida entre amostras {maior_subida:.2e} J");
        assert!(e_fim < e0, "a energia não caiu");
        assert!(maior_subida <= 0.01 * e0.abs().max(1e-3), "a energia subiu mais que 1% entre amostras");
        assert_eq!(globo.telemetria().bolas_fora_da_camara, 0);
    }

    fn bits(g: &Globe) -> Vec<u64> {
        g.scene
            .balls
            .iter()
            .flat_map(|b| [b.kin.pos, b.kin.vel, b.kin.omega].into_iter().flat_map(|v| [v.x, v.y, v.z]))
            .map(f64::to_bits)
            .collect()
    }

    #[test]
    fn globo_determinismo_bit_a_bit() {
        let config = carregar_config();
        let dt = config.passo_s();
        let mut g1 = Globe::new(config.clone());
        let mut g2 = Globe::new(config);
        for _ in 0..(1.0 / dt) as usize {
            g1.passo(dt);
            g2.passo(dt);
        }
        assert!(g1.telemetria().pares_em_contato > 0, "as bolas não se tocaram");
        assert_eq!(bits(&g1), bits(&g2));
    }

    #[test]
    fn sorteio_bolas_assentam_nos_tubos_e_entram_todas_na_camara() {
        let config = carregar_config();
        let dt = config.passo_s();
        let m = config.medidas();
        let mut globo = Globe::novo_sorteio(config, false);
        // Sem a ordem de iniciar, as travas seguram as 60 bolas paradas nos tubos.
        for _ in 0..(1.5 / dt) as usize {
            globo.passo(dt);
        }
        let t = globo.telemetria();
        let mais_rapida = globo.scene.balls.iter().map(|b| b.kin.vel.length()).fold(0.0, f64::max);
        let mais_baixa = globo.scene.balls.iter().map(|b| b.kin.pos.y - b.profile.radius).fold(f64::INFINITY, f64::min);
        println!("nos tubos: {} bolas, a mais rápida a {mais_rapida:.4} m/s, a mais baixa {:.2} mm acima da trava", t.no_reservatorio, (mais_baixa - m.y_trava) * 1e3);
        assert_eq!((t.no_reservatorio, t.bolas_fora_da_camara), (60, 0));
        assert!(mais_rapida < 0.05, "as bolas não assentaram nos tubos");
        assert!((mais_baixa - m.y_trava).abs() < 0.002, "a trava não segura a coluna");
        // A bola 01 está embaixo no primeiro tubo e a 51 no alto dele.
        let (b1, b51) = (&globo.scene.balls[0], &globo.scene.balls[50]);
        assert!((b1.kin.pos.x - b51.kin.pos.x).abs() < 0.004 && b51.kin.pos.y > b1.kin.pos.y + 0.24);
        // Com as travas abertas, todas caem na câmara, nenhuma fica presa e nenhuma sai.
        globo.ciclo.as_mut().expect("ciclo").iniciar();
        let (mut fora, mut vazio_em) = (0, None);
        for k in 0..(6.0 / dt) as usize {
            globo.passo(dt);
            if k % 96 == 0 {
                let t = globo.telemetria();
                fora = fora.max(t.bolas_fora_da_camara);
                if t.no_reservatorio == 0 && vazio_em.is_none() {
                    vazio_em = Some(globo.tempo);
                }
            }
        }
        let t = globo.telemetria();
        println!("tubos vazios em {vazio_em:?} s; na câmara {}, fora {fora}", t.na_camara);
        for (k, b) in globo.scene.balls.iter().enumerate().filter(|(_, b)| globo.config.lugar(b.kin.pos) != Lugar::Camara) {
            let d = b.kin.pos - m.centro;
            println!("  bola {:02} presa em x {:.3} y {:.3} z {:.3} (v {:.3})", k + 1, d.x, d.y, d.z, b.kin.vel.length());
        }
        assert_eq!(fora, 0, "bola fora dos lugares previstos durante a carga");
        assert_eq!(t.na_camara, 60, "nem todas as bolas entraram na câmara");
        // No vídeo, as 60 entram em pouco mais de 1 s depois de as travas abrirem (aqui, em 2,5 s).
        assert!(vazio_em.is_some_and(|v| v < 2.5 + 1.0 + 2.5), "os tubos demoraram a esvaziar");
    }

    #[test]
    fn sorteio_gaveta_fechada_segura_a_bola_e_aberta_deixa_cair() {
        let config = carregar_config();
        let m = config.medidas();
        let p = CANONICAL_LOTTERY_DRAW;
        let mut globo = Globe::vazio(config, 1);
        globo.scene.add_ball(p, DVec3::new(m.centro.x, m.y_fundo + p.radius + 0.03, m.z_furo), DVec3::ZERO, DVec3::ZERO, 7);
        // Fechada: a bola afunda no furo, apoia na face da gaveta e continua na câmara.
        avancar(&mut globo, &pecas(false, false), 2.0);
        let y = globo.scene.balls[0].kin.pos.y;
        println!("gaveta fechada: bola {:.2} mm acima da face", (y - p.radius - m.y_gaveta) * 1e3);
        assert!((y - p.radius - m.y_gaveta).abs() < 0.0015, "a gaveta fechada não segura a bola");
        assert_eq!(globo.config.lugar(globo.scene.balls[0].kin.pos), Lugar::Camara);
        assert_eq!(globo.entradas().bola_no_bolso, None);
        // Aberta: a bola cai no bolso e para no piso sob a gaveta.
        avancar(&mut globo, &pecas(true, false), 1.5);
        let pos = globo.scene.balls[0].kin.pos;
        println!("gaveta aberta: bola {:.2} mm acima do piso, abertura {:.2}", (pos.y - p.radius - m.y_piso) * 1e3, globo.abertura_da_gaveta());
        assert_eq!(globo.config.lugar(pos), Lugar::Captura);
        assert_eq!(globo.entradas().bola_no_bolso, Some(0));
        assert!((pos.y - p.radius - m.y_piso).abs() < 0.0015, "a bola não assentou no piso do bolso");
    }

    #[test]
    fn sorteio_uma_bola_por_ciclo() {
        let config = carregar_config();
        let m = config.medidas();
        let p = CANONICAL_LOTTERY_DRAW;
        let mut globo = Globe::vazio(config, 5);
        // Teste isolado da gaveta: o monte é reposicionado artificialmente sobre o furo.
        // Uma pá parada nessa posição pode sustentar o monte, sem ser defeito da captura.
        // O teste de sorteio completo cobre a alimentação real, com os rotores presentes.
        for indice in [ROTOR_RODA, ROTOR_AGITADOR] {
            globo.scene.fronteiras.rotores[indice].formas.clear();
        }
        // Cinco bolas amontoadas sobre o furo.
        for (k, (dx, dy, dz)) in [(0.0, 0.03, 0.0), (0.056, 0.035, 0.0), (-0.056, 0.035, 0.0), (0.0, 0.035, -0.058), (0.02, 0.09, -0.02)]
            .into_iter()
            .enumerate()
        {
            let pos = DVec3::new(m.centro.x + dx, m.y_fundo + p.radius + dy, m.z_furo + dz);
            globo.scene.add_ball(p, pos, DVec3::ZERO, DVec3::ZERO, 7 + k as u64);
        }
        avancar(&mut globo, &pecas(false, false), 1.5);
        let abaixo = |g: &Globe| g.scene.balls.iter().filter(|b| b.kin.pos.y < m.y_gaveta - 0.005).count();
        assert_eq!(abaixo(&globo), 0, "bola passou com a gaveta fechada");
        for ciclo in 1..=3 {
            // Amontoa de novo sobre o furo as bolas que sobraram (na máquina, a mistura lenta faz
            // isso) e espera assentarem.
            let mut monte = [(0.0, 0.03, 0.0), (0.056, 0.035, 0.0), (-0.056, 0.035, 0.0), (0.0, 0.035, -0.058), (0.02, 0.09, -0.02)].into_iter();
            for b in globo.scene.balls.iter_mut().filter(|b| b.kin.pos.y > m.y_gaveta) {
                let (dx, dy, dz) = monte.next().expect("monte");
                b.kin.pos = DVec3::new(m.centro.x + dx, m.y_fundo + p.radius + dy, m.z_furo + dz);
                b.kin.vel = DVec3::ZERO;
                b.kin.omega = DVec3::ZERO;
            }
            avancar(&mut globo, &pecas(false, false), 1.0);
            assert_eq!(abaixo(&globo), ciclo - 1, "bola passou com a gaveta fechada");
            // Abre: uma bola cai no bolso; as outras ficam por cima.
            avancar(&mut globo, &pecas(true, false), 1.2);
            let e = globo.entradas();
            assert!(e.bola_no_bolso.is_some(), "ciclo {ciclo}: nenhuma bola caiu no bolso");
            assert_eq!(e.bolas_na_passagem, 1, "ciclo {ciclo}: mais de uma bola no bolso");
            // Fecha: a bola do bolso desce o canal até a comporta; nenhuma outra passa.
            avancar(&mut globo, &pecas(false, false), 2.5);
            let e = globo.entradas();
            assert!(e.bola_no_suporte.is_some(), "ciclo {ciclo}: a bola não chegou ao pé do canal");
            assert_eq!(e.bolas_na_passagem, 0, "ciclo {ciclo}: bola presa na gaveta");
            // Solta a bola para as rampas e fecha a comporta de novo.
            avancar(&mut globo, &pecas(false, true), 0.6);
            avancar(&mut globo, &pecas(false, false), 0.2);
            assert_eq!(abaixo(&globo), ciclo, "ciclo {ciclo}: passaram {} bolas", abaixo(&globo));
        }
        let t = globo.telemetria();
        println!("depois de 3 ciclos: {} na câmara, {} nas rampas ou na bandeja, {} fora", t.na_camara, t.nas_rampas + t.na_bandeja, t.bolas_fora_da_camara);
        assert_eq!((t.na_camara, t.bolas_fora_da_camara), (2, 0));
    }

    #[test]
    fn sorteio_bola_desce_as_rampas_e_para_na_bandeja() {
        let config = carregar_config();
        let m = config.medidas();
        let p = CANONICAL_LOTTERY_DRAW;
        let dt = config.passo_s();
        let mut globo = Globe::vazio(config, 2);
        let no_bolso = DVec3::new(m.centro.x, m.y_piso + p.radius + 0.001, m.z_canal);
        globo.scene.add_ball(p, no_bolso, DVec3::ZERO, DVec3::ZERO, 7);
        // Com a gaveta fechada, o bolso está sobre o canal: a bola desce e para na comporta.
        avancar(&mut globo, &pecas(false, false), 2.5);
        assert_eq!(globo.entradas().bola_no_suporte, Some(0), "a bola não parou na comporta");
        // Aberta a comporta, ela desce as duas rampas e chega à bandeja.
        avancar(&mut globo, &pecas(false, true), 0.5);
        let mut lugares = vec![globo.config.lugar(globo.scene.balls[0].kin.pos)];
        let mut segunda_solta = false;
        let mut chegou_em = None;
        for k in 0..(25.0 / dt) as usize {
            let tempo = k as f64 * dt;
            // A captura seguinte acontece com a anterior ainda rolando.
            if !segunda_solta && tempo >= 3.0 {
                assert!(globo.scene.balls[0].kin.vel.length() > 0.05, "a primeira bola já parou aos 3 s");
                globo.scene.add_ball(p, no_bolso, DVec3::ZERO, DVec3::ZERO, 8);
                segunda_solta = true;
            }
            globo.comandar(&pecas(false, true), dt);
            globo.scene.step(dt);
            let lugar = globo.config.lugar(globo.scene.balls[0].kin.pos);
            if lugares.last() != Some(&lugar) {
                lugares.push(lugar);
            }
            if chegou_em.is_none() && lugar == Lugar::Bandeja {
                chegou_em = Some(tempo);
            }
        }
        let (a, b) = (&globo.scene.balls[0], &globo.scene.balls[1]);
        let meia = 0.5 * globo.config.base.largura_m;
        println!(
            "lugares da primeira: {lugares:?}; na bandeja em {chegou_em:?} s; x final {:.3} e {:.3} m (parede em {meia:.3}); v {:.4} e {:.4}",
            a.kin.pos.x - m.centro.x,
            b.kin.pos.x - m.centro.x,
            a.kin.vel.length(),
            b.kin.vel.length()
        );
        assert!(lugares.contains(&Lugar::Canaleta), "a bola não passou pelas rampas");
        assert_eq!(globo.config.lugar(a.kin.pos), Lugar::Bandeja);
        assert_eq!(globo.config.lugar(b.kin.pos), Lugar::Bandeja);
        assert!(a.kin.vel.length() < 0.02 && b.kin.vel.length() < 0.02, "as bolas não pararam na bandeja");
        // A primeira encosta no batente da direita e a segunda para encostada nela.
        assert!((a.kin.pos.x - m.centro.x - (meia - p.radius)).abs() < 0.004, "a primeira não encostou no batente");
        assert!((a.kin.pos.x - b.kin.pos.x - 2.0 * p.radius).abs() < 0.004, "a segunda não encostou na primeira");
        assert!(chegou_em.is_some_and(|t| t < 6.0), "a descida demorou mais que 6 s");
    }

    #[test]
    fn sorteio_completo_da_mega_sena_sem_repeticao() {
        let r = rodar_sorteio(2026, 150.0);
        println!(
            "números {:?} em {:.1} s; capturas em {:?}; intervalo médio {:.2} s; acima do centro na mistura {:.0}%; vazias {}; fora {}",
            r.numeros,
            r.tempo_simulado_s,
            r.instantes_das_capturas_s.iter().map(|t| (t * 10.0).round() / 10.0).collect::<Vec<_>>(),
            r.intervalo_medio_entre_capturas_s,
            100.0 * r.fracao_media_acima_do_centro_na_mistura,
            r.capturas_vazias,
            r.bolas_fora
        );
        println!("lugares {:?}; posições {:?}", r.lugar_das_sorteadas, r.posicao_das_sorteadas_m.iter().map(|p| [(p[0] * 1e3).round(), (p[1] * 1e3).round()]).collect::<Vec<_>>());
        assert!(r.concluido, "o sorteio não terminou em {:.0} s", r.tempo_simulado_s);
        assert_eq!(r.bolas_sorteadas, 6);
        assert_eq!(r.repetidas, 0);
        assert!(r.numeros.iter().all(|&n| (1..=60).contains(&n)));
        assert_eq!(r.bolas_fora, 0, "bola fora dos lugares previstos");
        assert_eq!(r.capturas_com_mais_de_uma_bola, 0);
        assert_eq!((r.bolas_na_bandeja, r.bolas_na_camara), (6, 54));
        // Na Mega-Sena da Caixa, de 7 a 9 s entre capturas.
        assert!((6.0..=11.0).contains(&r.intervalo_medio_entre_capturas_s), "intervalo médio de {:.2} s", r.intervalo_medio_entre_capturas_s);
    }

    #[test]
    fn sorteio_determinismo_bit_a_bit_por_semente() {
        let config = carregar_config();
        let dt = config.passo_s();
        let mut outra = config.clone();
        outra.bolas.semente += 1;
        let mut g1 = Globe::novo_sorteio(config.clone(), true);
        let mut g2 = Globe::novo_sorteio(config, true);
        let mut g3 = Globe::novo_sorteio(outra, true);
        for _ in 0..(12.0 / dt) as usize {
            g1.passo(dt);
            g2.passo(dt);
            g3.passo(dt);
        }
        println!("aos 12 s: estado {:?}, sorteadas {:?} e {:?} (outra semente)", g1.estado(), g1.numeros_sorteados(), g3.numeros_sorteados());
        assert!(g1.telemetria().na_camara >= 59, "as bolas não entraram na câmara");
        assert_eq!(bits(&g1), bits(&g2));
        assert_eq!(g1.numeros_sorteados(), g2.numeros_sorteados());
        assert_eq!(g1.estado(), g2.estado());
        assert_ne!(bits(&g1), bits(&g3), "a semente não mudou o sorteio");
    }
}
