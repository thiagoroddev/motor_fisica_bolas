//! Modo desafio da falta (TASK-RF-022): cobrar por fora da barreira e acertar o ângulo.
//!
//! Bola de futebol de campo a 20 m do gol oficial, barreira de bonecos a 9,15 m cobrindo a trave
//! de perto e um alvo aceso no ângulo. O batedor ajusta direção, altura, força e efeito, vê só os
//! primeiros metros da trajetória e aprende com o rastro das cobranças anteriores.
//!
//! Teclas: `←/→` direção · `↑/↓` altura · `W/S` força · `A/D` efeito · `Shift` ajuste fino ·
//! `Espaço` chuta e volta à mira · `R` repete · `C` câmera · `P` pausa.

pub mod camera;
pub mod campo;
pub mod controle;
pub mod efeitos;
pub mod hud;
pub mod regras;

use bevy::prelude::*;

use crate::{
    ActiveBall, RoomSimulationState,
    physics::{
        interactor::InteractorTool,
        profile::{ALL_BALL_PROFILES, BallCategory},
    },
};

use campo::Arena;
use efeitos::Rastro;
use regras::{Ambiente, Cobranca, Desfecho, Voo};

/// Fases de uma cobrança.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fase {
    /// O batedor ajusta direção, altura, força e efeito; a bola espera na marca.
    Mira,
    /// A bola voa até a regra decidir o desfecho.
    Voo,
    /// O desfecho fica na tela até o batedor pedir outra cobrança.
    Resultado,
}

/// A última cobrança decidida, para o HUD e os fantasmas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resumo {
    pub desfecho: Desfecho,
    pub cobranca: Cobranca,
    pub voo: Voo,
}

/// Estado do desafio.
#[derive(Resource)]
pub struct Desafio {
    pub fase: Fase,
    pub cobranca: Cobranca,
    pub voo: Voo,
    pub arena: Arena,
    pub ambiente: Ambiente,
    /// Cobranças desta rodada, até cumprir o objetivo.
    pub tentativas: u32,
    /// Estrelas da rodada, quando o objetivo foi cumprido.
    pub estrelas: Option<u8>,
    pub ultimo: Option<Resumo>,
}

impl Default for Desafio {
    fn default() -> Self {
        Self {
            fase: Fase::Mira,
            cobranca: Cobranca::INICIAL,
            voo: Voo::default(),
            arena: Arena::default(),
            ambiente: Ambiente::default(),
            tentativas: 0,
            estrelas: None,
            ultimo: None,
        }
    }
}

impl Desafio {
    /// Da mira para o voo: aplica a cobrança ajustada à bola.
    pub fn chutar(&mut self, bola: &mut ActiveBall, rastro: &mut Rastro) {
        if self.fase != Fase::Mira {
            return;
        }
        regras::chutar(
            &self.cobranca,
            &mut bola.kin,
            &mut bola.cond,
            &mut bola.gpu_deform,
            &mut self.arena,
            &mut self.voo,
        );
        rastro.comecar();
        self.tentativas += 1;
        self.fase = Fase::Voo;
    }

    /// De volta à mira, com a bola na marca. A cobrança que saiu vira fantasma; com o objetivo
    /// cumprido começa uma rodada nova, com a mira do começo e sem fantasmas.
    pub fn voltar_a_mira(&mut self, bola: &mut ActiveBall, rastro: &mut Rastro) {
        if self.fase == Fase::Mira {
            return;
        }
        regras::repor_na_marca(
            &mut bola.kin,
            &mut bola.cond,
            &mut bola.gpu_deform,
            &mut self.arena,
            &mut self.voo,
        );
        rastro.arquivar(self.ultimo.filter(|_| self.fase == Fase::Resultado));
        if self.estrelas.is_some() {
            (self.cobranca, self.tentativas, self.estrelas, self.ultimo) = (Cobranca::INICIAL, 0, None, None);
            rastro.limpar();
        }
        self.fase = Fase::Mira;
    }

    /// Do voo para o resultado, quando a regra encerra a observação.
    fn concluir(&mut self) {
        let desfecho = regras::classificar(&self.voo);
        if desfecho.cumpre_objetivo() {
            self.estrelas = Some(regras::estrelas(self.tentativas));
        }
        self.ultimo = Some(Resumo { desfecho, cobranca: self.cobranca, voo: self.voo });
        self.fase = Fase::Resultado;
    }
}

/// A sala do simulador principal só empresta a bola oficial e seus materiais (`spawn_active_ball`).
fn sala_do_desafio() -> RoomSimulationState {
    let mut sala = RoomSimulationState {
        open_sky_mode: true,
        use_turf_floor: true,
        autosave_enabled: false,
        ..default()
    };
    sala.active_ball_index =
        ALL_BALL_PROFILES.iter().position(|p| p.category == BallCategory::FootballField).unwrap_or(0);
    sala.launch.tool = InteractorTool::FreeDrop;
    sala.launch.spawn_pos = regras::MARCA;
    sala.launch.sidespin_rpm = 0.0;
    sala
}

fn montar_bola(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sala: ResMut<RoomSimulationState>,
) {
    crate::spawn_active_ball(&mut commands, &mut meshes, &mut materials, &mut sala);
}

/// Passo fixo de 240 Hz: na mira a bola espera; depois dela a física segue até a próxima cobrança,
/// para a bola terminar de cair na rede ou de rolar com o resultado já na tela.
fn avancar_fisica(
    mut desafio: ResMut<Desafio>,
    mut rastro: ResMut<Rastro>,
    mut bola: Query<&mut ActiveBall>,
) {
    let Ok(mut bola) = bola.single_mut() else {
        return;
    };
    bola.kin.save_previous_step();
    if desafio.fase == Fase::Mira {
        return;
    }
    let Desafio { ambiente, arena, voo, .. } = &mut *desafio;
    let ActiveBall { kin, cond, gpu_deform, .. } = &mut *bola;
    regras::passo_fixo(ambiente, kin, cond, gpu_deform, arena, voo);
    rastro.registrar(kin);
    if desafio.fase == Fase::Voo && desafio.voo.encerrado {
        desafio.concluir();
    }
}

/// Recursos e sistemas da regra do modo, sem janela nem cenário.
pub fn configurar(app: &mut App) {
    app.insert_resource(Time::<Fixed>::from_hz(regras::PASSO_FIXO_HZ))
        .insert_resource(sala_do_desafio())
        .init_resource::<Desafio>()
        .init_resource::<efeitos::Previa>()
        .init_resource::<Rastro>()
        .add_systems(Startup, montar_bola)
        .add_systems(FixedUpdate, avancar_fisica)
        .add_systems(Update, (controle::ler_teclado, efeitos::atualizar_previa).chain());
}

/// Cenário, câmera, HUD e retorno visual.
fn apresentar(app: &mut App) {
    app.insert_resource(ClearColor(campo::COR_DO_CEU))
        .init_gizmo_group::<efeitos::TracosDaRede>()
        .add_systems(
            Startup,
            (campo::montar_cenario, camera::montar_camera, hud::montar_hud, efeitos::configurar_tracos),
        )
        .add_systems(
            Update,
            (
                crate::biomecanica::ui::set_ui_font,
                crate::interpolate_ball_visuals,
                camera::mover_camera,
                efeitos::desenhar_previa,
                efeitos::desenhar_rastros,
                efeitos::desenhar_rede,
                efeitos::pulsar_alvo,
                hud::atualizar_hud,
            )
                .after(efeitos::atualizar_previa),
        );
}

pub fn run() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Desafio da Falta — Por Fora da Barreira, no Ângulo".into(),
            resolution: (1480, 920).into(),
            ..default()
        }),
        ..default()
    }));
    configurar(&mut app);
    apresentar(&mut app);
    app.run();
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::regras::{MARCA, REFERENCIA, SUBPASSOS};
    use super::*;
    use crate::physics::math::DVec3;

    fn app_sem_janela() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
        configurar(&mut app);
        app
    }

    /// Um quadro com a tecla recém-apertada.
    fn apertar(app: &mut App, tecla: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(tecla);
        app.update();
        let mut teclas = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        teclas.release(tecla);
        teclas.clear();
    }

    fn bola(app: &mut App) -> DVec3 {
        let world = app.world_mut();
        world.query::<&ActiveBall>().single(world).expect("o modo não criou a bola").kin.pos
    }

    /// Roda até o resultado, conferindo o voo contra `previa` enquanto ela durar.
    fn voar(app: &mut App, previa: &[DVec3]) -> usize {
        let mut conferidos = 0;
        for _ in 0..1500 {
            app.update();
            let desafio = app.world().resource::<Desafio>();
            if desafio.fase == Fase::Resultado {
                break;
            }
            let passo = (desafio.voo.subpassos / SUBPASSOS) as usize;
            if passo < previa.len() {
                let pos = bola(app);
                assert_eq!(
                    [pos.x, pos.y, pos.z].map(f64::to_bits),
                    [previa[passo].x, previa[passo].y, previa[passo].z].map(f64::to_bits),
                    "passo {passo}"
                );
                conferidos += 1;
            }
        }
        conferidos
    }

    #[test]
    fn modo_roda_sem_janela_e_conclui_a_cobranca_de_referencia() {
        let mut app = app_sem_janela();
        app.update();
        assert_eq!(app.world().resource::<Desafio>().fase, Fase::Mira);
        assert_eq!(bola(&mut app), MARCA);

        // A mira inicial vai reta e bate na barreira; a rodada segue com a mira mantida.
        apertar(&mut app, KeyCode::Space);
        assert_eq!(app.world().resource::<Desafio>().fase, Fase::Voo);
        voar(&mut app, &[]);
        let desafio = app.world().resource::<Desafio>();
        assert_eq!(desafio.fase, Fase::Resultado);
        assert_eq!(desafio.ultimo.map(|r| r.desfecho), Some(Desfecho::Barreira));
        assert_eq!((desafio.tentativas, desafio.estrelas), (1, None));
        apertar(&mut app, KeyCode::Space);
        let desafio = app.world().resource::<Desafio>();
        assert_eq!((desafio.fase, desafio.cobranca), (Fase::Mira, Cobranca::INICIAL));
        assert_eq!(bola(&mut app), MARCA);

        // Com a cobrança de referência, a prévia acompanha o ajuste e o voo passa por ela.
        app.world_mut().resource_mut::<Desafio>().cobranca = REFERENCIA;
        app.update();
        let previa = app.world().resource::<efeitos::Previa>().pontos.clone();
        assert!(previa.len() > 30, "prévia com {} pontos", previa.len());
        apertar(&mut app, KeyCode::Space);
        let conferidos = voar(&mut app, &previa);
        assert!(conferidos > 5, "só {conferidos} quadros conferidos contra a prévia");
        let desafio = app.world().resource::<Desafio>();
        assert_eq!(desafio.fase, Fase::Resultado);
        assert_eq!(desafio.ultimo.map(|r| r.desfecho), Some(Desfecho::AnguloPorFora));
        assert_eq!((desafio.tentativas, desafio.estrelas), (2, Some(3)));

        // Objetivo cumprido: a próxima cobrança abre uma rodada nova, com a mira do começo.
        apertar(&mut app, KeyCode::Space);
        let desafio = app.world().resource::<Desafio>();
        assert_eq!((desafio.fase, desafio.cobranca), (Fase::Mira, Cobranca::INICIAL));
        assert_eq!((desafio.tentativas, desafio.estrelas), (0, None));
    }
}
