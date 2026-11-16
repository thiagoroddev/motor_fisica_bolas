//! Globo de sorteio inspirado na Stresa da Ryo-Catteau (TASK-RF-029, F6a).
//!
//! Monta a cena do globo a partir de `assets/sorteio/globo_stresa.json`, a fonte única da
//! geometria (o script do Blender lê o mesmo arquivo):
//! - câmara: interior de esfera, com a faixa da frente fixa e a calota de trás girando;
//! - janela plana que fecha a frente;
//! - rotor da calota: 4 pás (placas planas na física, curvas no modelo), girando com a calota;
//! - rotor do agitador: cubo, eixo e 3 hastes inclinadas, girando no sentido oposto;
//! - 60 bolas de sorteio no passo de cena (DIR-ADR-005-01), com as fronteiras cinemáticas da
//!   DIR-ADR-006-01.
//!
//! Referencial do globo: origem no centro da esfera, y para cima, eixo de giro ao longo de +z
//! (a frente). A medida de cada número e a incerteza estão em
//! `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/02 - Geometria da Stresa medida em fotos.md`.

use serde::Deserialize;

use super::body_contact::RoundedBox;
use super::kinematic::{CascaEsferica, FormaId, Fronteiras, JanelaPlana, Rotor};
use super::math::{DQuat, DVec3};
use super::profile::{BallProfile, CANONICAL_LOTTERY_DRAW};
use super::scene::{BallScene, Sorteio};
use super::solver::{FluidEnvironment, SurfaceMaterial};

const GEOMETRIA_JSON: &str = include_str!("../../assets/sorteio/globo_stresa.json");

#[derive(Debug, Clone, Deserialize)]
pub struct GlobeConfig {
    pub centro_m: [f64; 3],
    pub camara: CamaraConfig,
    pub aro: AroConfig,
    pub calota: CalotaConfig,
    pub agitador: AgitadorConfig,
    pub materiais: MateriaisConfig,
    pub bolas: BolasConfig,
    pub simulacao: SimulacaoConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CamaraConfig {
    pub raio_interno_m: f64,
    pub espessura_parede_m: f64,
    pub janela_z_m: f64,
    pub emenda_z_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AroConfig {
    pub raio_interno_m: f64,
    pub raio_externo_m: f64,
    pub profundidade_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CalotaConfig {
    pub rpm: f64,
    pub sentido: f64,
    pub parede_gira: bool,
    pub pas: PasConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasConfig {
    pub quantidade: usize,
    pub raio_interno_m: f64,
    pub z_tras_m: f64,
    pub z_frente_m: f64,
    pub espessura_m: f64,
    pub curvatura_graus: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AgitadorConfig {
    pub rpm: f64,
    pub sentido: f64,
    pub cubo: CuboConfig,
    pub eixo: EixoConfig,
    pub hastes: HastesConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CuboConfig {
    pub z_m: f64,
    pub raio_m: f64,
    pub espessura_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EixoConfig {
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
pub const ROTOR_CALOTA: usize = 0;
pub const ROTOR_AGITADOR: usize = 1;

impl GlobeConfig {
    pub fn centro(&self) -> DVec3 {
        DVec3::new(self.centro_m[0], self.centro_m[1], self.centro_m[2])
    }

    /// Passo do modo: 240 Hz com 4 subpassos, como os outros modos.
    pub fn passo_s(&self) -> f64 {
        1.0 / (self.simulacao.hz * self.simulacao.subpassos as f64)
    }

    pub fn fronteiras(&self) -> Fronteiras {
        let c = self.centro();
        let acrilico = self.materiais.acrilico.material("acrilico (provisorio)");
        let aluminio = self.materiais.aluminio.material("aluminio");
        let r = self.camara.raio_interno_m;
        let giro_calota = self.calota.sentido * rpm_para_rad_s(self.calota.rpm);
        let giro_agitador = self.agitador.sentido * rpm_para_rad_s(self.agitador.rpm);

        let pas = &self.calota.pas;
        let mut formas_calota = Vec::with_capacity(pas.quantidade);
        for k in 0..pas.quantidade {
            let fi = k as f64 * std::f64::consts::TAU / pas.quantidade as f64;
            let radial = DVec3::new(fi.cos(), fi.sin(), 0.0);
            formas_calota.push(RoundedBox {
                name: "pa",
                center: radial * (0.5 * (pas.raio_interno_m + r))
                    + DVec3::Z * (0.5 * (pas.z_tras_m + pas.z_frente_m)),
                rotation: DQuat::from_rotation_z(fi),
                half_extents: DVec3::new(0.5 * (r - pas.raio_interno_m), 0.0, 0.5 * (pas.z_frente_m - pas.z_tras_m)),
                rounding: 0.5 * pas.espessura_m,
                material: acrilico,
            });
        }

        let a = &self.agitador;
        let mut formas_agitador = vec![
            RoundedBox {
                name: "cubo",
                center: DVec3::Z * a.cubo.z_m,
                rotation: DQuat::IDENTITY,
                half_extents: DVec3::new(0.0, 0.0, 0.5 * a.cubo.espessura_m),
                rounding: a.cubo.raio_m,
                material: aluminio,
            },
            RoundedBox {
                name: "eixo",
                center: DVec3::Z * (0.5 * (a.cubo.z_m - r)),
                rotation: DQuat::IDENTITY,
                half_extents: DVec3::new(0.0, 0.0, 0.5 * (a.cubo.z_m + r)),
                rounding: a.eixo.raio_m,
                material: aluminio,
            },
        ];
        let h = &a.hastes;
        for k in 0..h.quantidade {
            let fi = k as f64 * std::f64::consts::TAU / h.quantidade as f64;
            let (dr, dz) = (h.ponta_raio_m - h.base_raio_m, h.ponta_z_m - h.base_z_m);
            let comprimento = dr.hypot(dz);
            let inclinacao = dz.atan2(dr);
            let radial = DVec3::new(fi.cos(), fi.sin(), 0.0);
            let base = radial * h.base_raio_m + DVec3::Z * h.base_z_m;
            let ponta = radial * h.ponta_raio_m + DVec3::Z * h.ponta_z_m;
            formas_agitador.push(RoundedBox {
                name: "haste",
                center: (base + ponta) * 0.5,
                rotation: DQuat::from_rotation_z(fi).mul_quat(DQuat::from_rotation_y(-inclinacao)),
                half_extents: DVec3::new(0.5 * comprimento, 0.0, 0.0),
                rounding: h.raio_m,
                material: aluminio,
            });
        }

        Fronteiras {
            casca: Some(CascaEsferica {
                centro: c,
                raio: r,
                eixo: DVec3::Z,
                emenda: self.camara.emenda_z_m,
                giro_tras: if self.calota.parede_gira { giro_calota } else { 0.0 },
                material: acrilico,
            }),
            janelas: vec![JanelaPlana {
                ponto: c + DVec3::Z * self.camara.janela_z_m,
                normal: -DVec3::Z,
                material: acrilico,
            }],
            rotores: vec![
                Rotor { nome: "calota", origem: c, eixo: DVec3::Z, angulo: 0.0, giro: giro_calota, formas: formas_calota },
                Rotor { nome: "agitador", origem: c, eixo: DVec3::Z, angulo: 0.0, giro: giro_agitador, formas: formas_agitador },
            ],
        }
    }
}

/// O que o globo mostra num instante.
#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct TelemetriaGlobo {
    pub fracao_acima_do_centro: f64,
    pub energia_cinetica_j: f64,
    pub energia_total_j: f64,
    pub bolas_fora_da_camara: usize,
    pub maior_penetracao_na_parede_mm: f64,
    pub pares_em_contato: usize,
}

/// O globo com as bolas: a cena do F4 com as fronteiras do globo.
pub struct Globe {
    pub config: GlobeConfig,
    pub scene: BallScene,
}

impl Globe {
    pub fn new(config: GlobeConfig) -> Self {
        Self::with_profile(config, CANONICAL_LOTTERY_DRAW)
    }

    pub fn with_profile(config: GlobeConfig, perfil: BallProfile) -> Self {
        let n = config.bolas.quantidade;
        let mut scene = BallScene::new(&[], FluidEnvironment::default(), n.max(1));
        scene.allow_sleep = false;
        scene.micro_passos_por_contato = config.simulacao.micro_passos_por_contato;
        scene.fronteiras = config.fronteiras();
        let posicoes = posicoes_iniciais(&config, &scene.fronteiras, perfil.radius, n);
        let mut sorteio = Sorteio(config.bolas.semente.max(1));
        for (k, p) in posicoes.into_iter().enumerate() {
            let vel = DVec3::new(sorteio.uniforme(-0.2, 0.2), sorteio.uniforme(-0.2, 0.2), sorteio.uniforme(-0.2, 0.2));
            scene.add_ball(perfil, p, vel, DVec3::ZERO, config.bolas.semente.wrapping_add(k as u64 + 1));
        }
        Self { config, scene }
    }

    /// Avança um subpasso do modo.
    pub fn passo(&mut self, dt: f64) {
        self.scene.step(dt);
    }

    /// Muda a rotação dos dois rotores (rpm, com o sentido do JSON).
    pub fn definir_rpm(&mut self, rpm_calota: f64, rpm_agitador: f64) {
        let giro_calota = self.config.calota.sentido * rpm_para_rad_s(rpm_calota);
        let giro_agitador = self.config.agitador.sentido * rpm_para_rad_s(rpm_agitador);
        let f = &mut self.scene.fronteiras;
        if let Some(casca) = f.casca.as_mut() {
            casca.giro_tras = if self.config.calota.parede_gira { giro_calota } else { 0.0 };
        }
        f.rotores[ROTOR_CALOTA].giro = giro_calota;
        f.rotores[ROTOR_AGITADOR].giro = giro_agitador;
    }

    pub fn angulo_calota(&self) -> f64 {
        self.scene.fronteiras.rotores[ROTOR_CALOTA].angulo
    }

    pub fn angulo_agitador(&self) -> f64 {
        self.scene.fronteiras.rotores[ROTOR_AGITADOR].angulo
    }

    pub fn telemetria(&self) -> TelemetriaGlobo {
        let c = self.config.centro();
        let r_camara = self.config.camara.raio_interno_m;
        let janela = self.config.camara.janela_z_m;
        let mut acima = 0;
        let mut fora = 0;
        let mut penetracao: f64 = 0.0;
        for b in &self.scene.balls {
            let d = b.kin.pos - c;
            if d.y > 0.0 {
                acima += 1;
            }
            if d.length() > r_camara || d.z > janela {
                fora += 1;
            }
            penetracao = penetracao
                .max(d.length() + b.profile.radius - r_camara)
                .max(d.z + b.profile.radius - janela);
        }
        let n = self.scene.balls.len().max(1) as f64;
        TelemetriaGlobo {
            fracao_acima_do_centro: acima as f64 / n,
            energia_cinetica_j: self.scene.kinetic_energy(),
            energia_total_j: self.scene.total_energy(),
            bolas_fora_da_camara: fora,
            maior_penetracao_na_parede_mm: penetracao.max(0.0) * 1e3,
            pares_em_contato: self.scene.last_stats.pares_em_contato,
        }
    }
}

/// Posições iniciais numa grade dentro da câmara, de baixo para cima, longe das paredes e dos
/// rotores. Determinístico: a mesma configuração dá as mesmas posições.
fn posicoes_iniciais(config: &GlobeConfig, fronteiras: &Fronteiras, raio_bola: f64, n: usize) -> Vec<DVec3> {
    let c = config.centro();
    let r = config.camara.raio_interno_m;
    let s = config.bolas.espaco_inicial_m;
    let folga = 0.004;
    let passos = (r / s).ceil() as i32;
    let mut candidatos = Vec::new();
    for iy in -passos..=passos {
        for ix in -passos..=passos {
            for iz in -passos..=passos {
                let p = DVec3::new(ix as f64 * s, iy as f64 * s, iz as f64 * s);
                if p.length() > r - raio_bola - folga || p.z > config.camara.janela_z_m - raio_bola - folga {
                    continue;
                }
                let mundo = c + p;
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
    pub rpm_calota: f64,
    pub rpm_agitador: f64,
    pub parede_gira: bool,
    pub fracao_media_acima_do_centro: f64,
    pub bolas_fora_da_camara: usize,
    pub maior_penetracao_na_parede_mm: f64,
    pub media_de_pares_em_contato: f64,
    pub media_de_bolas_em_ilhas: f64,
    pub micro_passos_por_segundo_simulado: f64,
    pub energia_cinetica_media_j: f64,
    pub observacao: &'static str,
}

/// Benchmark do globo: 60 bolas de sorteio, rotores na rotação do JSON, 30 s simulados no passo
/// real do modo (240 Hz × 4 subpassos). Mede só o laço da física; conta as bolas fora da câmara a
/// cada 0,1 s.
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
        tarefa: "TASK-RF-029",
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
        rpm_calota: config.calota.rpm,
        rpm_agitador: config.agitador.rpm,
        parede_gira: config.calota.parede_gira,
        fracao_media_acima_do_centro: soma_acima / amostras,
        bolas_fora_da_camara: fora_max,
        maior_penetracao_na_parede_mm: penetracao,
        media_de_pares_em_contato: soma_pares as f64 / passos as f64,
        media_de_bolas_em_ilhas: soma_bolas_ilhas as f64 / passos as f64,
        micro_passos_por_segundo_simulado: micro as f64 / SEGUNDOS,
        energia_cinetica_media_j: soma_energia / amostras,
        observacao: "Tempo de CPU de um núcleo, só o laço da física, no passo real do modo; a fração acima do centro e a energia são médias dos últimos 20 s.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn globo_geometria_bate_com_o_json() {
        let config = carregar_config();
        let f = config.fronteiras();
        let c = config.centro();
        let h = &config.agitador.hastes;
        // A ponta da haste 0 no ângulo zero fica onde o JSON diz.
        let agitador = &f.rotores[ROTOR_AGITADOR];
        let haste = &agitador.formas[2];
        let ponta_local = haste.center + haste.rotation.mul_vec3(DVec3::X * haste.half_extents.x);
        let esperado = DVec3::new(h.ponta_raio_m, 0.0, h.ponta_z_m);
        assert!((ponta_local - esperado).length() < 1e-9, "ponta da haste em {ponta_local:?}");
        // A ponta fica dentro da câmara, com folga para a parede.
        let ponta = c + ponta_local;
        assert!((ponta - c).length() + h.raio_m < config.camara.raio_interno_m - 0.02);
        // Pás e cubo não se cruzam: as pás ficam atrás do cubo.
        let pas = &config.calota.pas;
        assert!(pas.z_frente_m < config.agitador.cubo.z_m - 0.5 * config.agitador.cubo.espessura_m);
        // As 60 bolas cabem na grade inicial, sem tocar em nada.
        let globo = Globe::new(config);
        assert_eq!(globo.scene.balls.len(), 60);
        let t = globo.telemetria();
        assert_eq!(t.bolas_fora_da_camara, 0);
    }

    #[test]
    fn globo_bola_assenta_na_casca_parada() {
        let mut config = carregar_config();
        config.calota.rpm = 0.0;
        config.agitador.rpm = 0.0;
        let c = config.centro();
        let r = config.camara.raio_interno_m;
        let dt = config.passo_s();
        let p = CANONICAL_LOTTERY_DRAW;
        // Solta 2 cm à frente do ponto mais baixo: a bola quica, assenta e rola em vaivém no fundo
        // até a resistência ao rolamento pará-la (poucos segundos na borracha).
        let mut cena = cena_com(config.fronteiras(), FluidEnvironment::default(), p, c + DVec3::new(0.0, -0.15, 0.02), DVec3::ZERO);
        let mut penetracao: f64 = 0.0;
        for k in 0..(8.0 / dt) as usize {
            cena.step(dt);
            if k as f64 * dt > 2.0 {
                let d = cena.balls[0].kin.pos - c;
                penetracao = penetracao.max(d.length() + p.radius - r);
            }
        }
        let b = &cena.balls[0];
        let fundo = c.y - r + p.radius;
        println!("y {:.5} (fundo {:.5}), penetração {:.3} mm, v {:.4}", b.kin.pos.y, fundo, penetracao * 1e3, b.kin.vel.length());
        assert!(penetracao <= 0.001, "a bola entrou {:.3} mm na casca", penetracao * 1e3);
        assert!((b.kin.pos.y - fundo).abs() < 0.003, "a bola não assentou no fundo");
        assert!(b.kin.vel.length() < 0.01, "a bola não parou");
    }

    /// Bola parada no fundo da casca girando a `giro` rad/s em torno de +z, depois de 1 s: devolve
    /// o giro da bola em torno de +z e o escorregamento médio do ponto de contato em relação à
    /// parede no último 0,5 s.
    fn bola_no_fundo_da_casca(giro: f64) -> (f64, f64, f64) {
        let config = carregar_config();
        let c = config.centro();
        let mut f = config.fronteiras();
        f.rotores.clear();
        let casca = f.casca.as_mut().expect("casca");
        casca.emenda = 1.0; // a casca inteira gira neste teste
        casca.giro_tras = giro;
        let dt = config.passo_s();
        let p = CANONICAL_LOTTERY_DRAW;
        let r = config.camara.raio_interno_m;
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
        let (mut e_40_50, mut e_50_60, mut n_40_50, mut n_50_60) = (0.0, 0.0, 0, 0);
        let mut fora = 0;
        for k in 0..(60.0 / dt).round() as usize {
            globo.passo(dt);
            if k % amostra == 0 {
                let t = globo.telemetria();
                fora = fora.max(t.bolas_fora_da_camara);
                let tempo = k as f64 * dt;
                if (40.0..50.0).contains(&tempo) {
                    e_40_50 += t.energia_cinetica_j;
                    n_40_50 += 1;
                } else if tempo >= 50.0 {
                    e_50_60 += t.energia_cinetica_j;
                    n_50_60 += 1;
                }
            }
        }
        let (m1, m2) = (e_40_50 / n_40_50.max(1) as f64, e_50_60 / n_50_60.max(1) as f64);
        println!("fora {fora}; energia cinética média 40–50 s {m1:.4} J, 50–60 s {m2:.4} J");
        assert_eq!(fora, 0, "bola saiu da câmara");
        assert!(m1 > 1e-3 && m2 > 1e-3, "os rotores não movem as bolas");
        assert!((m2 - m1).abs() / m1 < 0.20, "a energia cinética não ficou num patamar");
    }

    #[test]
    fn globo_rotores_parados_energia_so_cai() {
        let mut config = carregar_config();
        config.calota.rpm = 0.0;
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
        let bits = |g: &Globe| -> Vec<u64> {
            g.scene
                .balls
                .iter()
                .flat_map(|b| [b.kin.pos, b.kin.vel, b.kin.omega].into_iter().flat_map(|v| [v.x, v.y, v.z]))
                .map(f64::to_bits)
                .collect()
        };
        assert!(g1.telemetria().pares_em_contato > 0, "as bolas não se tocaram");
        assert_eq!(bits(&g1), bits(&g2));
    }
}
