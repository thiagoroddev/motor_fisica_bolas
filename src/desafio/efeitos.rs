//! Retorno visual do desafio da falta (TASK-RF-022): prévia parcial, rastro, fantasmas e rede.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::{
    Desafio, Fase, Resumo,
    regras::{self, Cobranca, Simulacao},
};
use crate::physics::{math::DVec3, solver::BallKinematics};

/// Fantasmas que ficam na tela.
const FANTASMAS: usize = 3;
/// Amostras do rastro de uma cobrança: dez segundos de passo fixo.
const AMOSTRAS_DO_RASTRO: usize = 2400;
/// A bola precisa andar isto para o rastro ganhar outra amostra (m).
const PASSO_DO_RASTRO_M: f32 = 0.01;

/// Trecho inicial da trajetória da cobrança ajustada, um ponto por passo fixo.
#[derive(Resource)]
pub struct Previa {
    pub pontos: Vec<DVec3>,
    /// A cobrança que os pontos mostram.
    de: Option<Cobranca>,
    sim: Simulacao,
}

impl Default for Previa {
    fn default() -> Self {
        Self {
            pontos: Vec::with_capacity(regras::PONTOS_DA_PREVIA),
            de: None,
            sim: Simulacao::nova(&Cobranca::INICIAL),
        }
    }
}

/// Refaz a prévia quando o ajuste muda. Usa o mesmo passo fixo do voo.
pub fn atualizar_previa(desafio: Res<Desafio>, mut previa: ResMut<Previa>) {
    if desafio.fase != Fase::Mira || previa.de == Some(desafio.cobranca) {
        return;
    }
    let Previa { pontos, de, sim } = &mut *previa;
    regras::previa(&desafio.cobranca, sim, pontos);
    *de = Some(desafio.cobranca);
}

/// Um ponto do rastro e o giro da bola nele.
#[derive(Debug, Clone, Copy)]
pub struct Amostra {
    pub pos: Vec3,
    pub rpm: f32,
}

/// Uma cobrança anterior: o caminho e o que a regra viu.
#[derive(Debug, Clone)]
pub struct Fantasma {
    pub caminho: Vec<Vec3>,
    pub resumo: Resumo,
}

/// O rastro da cobrança em curso e os fantasmas das anteriores.
#[derive(Resource)]
pub struct Rastro {
    pub atual: Vec<Amostra>,
    pub fantasmas: VecDeque<Fantasma>,
}

impl Default for Rastro {
    fn default() -> Self {
        Self {
            atual: Vec::with_capacity(AMOSTRAS_DO_RASTRO),
            fantasmas: VecDeque::with_capacity(FANTASMAS + 1),
        }
    }
}

impl Rastro {
    pub fn comecar(&mut self) {
        self.atual.clear();
    }

    /// Chamado a cada passo fixo: guarda a posição se a bola andou. Para no limite, sem realocar.
    pub fn registrar(&mut self, kin: &BallKinematics) {
        let pos = Vec3::new(kin.pos.x as f32, kin.pos.y as f32, kin.pos.z as f32);
        let andou = self.atual.last().is_none_or(|ultima| ultima.pos.distance(pos) > PASSO_DO_RASTRO_M);
        if andou && self.atual.len() < AMOSTRAS_DO_RASTRO {
            let rpm = (kin.omega.length() * 60.0 / std::f64::consts::TAU) as f32;
            self.atual.push(Amostra { pos, rpm });
        }
    }

    /// A cobrança decidida vira o fantasma mais novo; a mais antiga sai.
    pub fn arquivar(&mut self, resumo: Option<Resumo>) {
        if let Some(resumo) = resumo {
            self.fantasmas
                .push_front(Fantasma { caminho: self.atual.iter().map(|a| a.pos).collect(), resumo });
            self.fantasmas.truncate(FANTASMAS);
        }
        self.atual.clear();
    }

    pub fn limpar(&mut self) {
        self.atual.clear();
        self.fantasmas.clear();
    }
}

// ============================================================================
// Desenho: prévia, rastros, rede e alvo
// ============================================================================

/// Traços finos da rede, separados dos traços da mira e dos rastros.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct TracosDaRede;

/// Materiais do alvo, para o pulso de luz.
#[derive(Resource)]
pub struct MateriaisDoAlvo {
    pub preenchimento: Handle<StandardMaterial>,
    pub moldura: Handle<StandardMaterial>,
}

/// Vão da malha desenhada (m).
const MALHA_DA_REDE_M: f32 = 0.24;
/// Raio em que a rede acompanha a bola ao ceder (m).
const RAIO_DO_BOJO_M: f32 = 0.55;
const COR_DA_REDE: Color = Color::srgba(1.0, 1.0, 1.0, 0.5);
const COR_DA_PREVIA: LinearRgba = LinearRgba::rgb(2.4, 1.9, 0.5);

pub fn configurar_tracos(mut tracos: ResMut<GizmoConfigStore>) {
    tracos.config_mut::<TracosDaRede>().0.line.width = 1.2;
    tracos.config_mut::<DefaultGizmoConfigGroup>().0.line.width = 3.0;
}

fn ponto(p: DVec3) -> Vec3 {
    Vec3::new(p.x as f32, p.y as f32, p.z as f32)
}

/// Cor do desfecho, para o rastro arquivado e o HUD.
pub fn cor_do_desfecho(desfecho: regras::Desfecho) -> Color {
    use regras::Desfecho::*;
    match desfecho {
        AnguloPorFora => Color::srgb(1.0, 0.82, 0.25),
        AnguloPorCima | Gol => Color::srgb(0.40, 0.95, 0.62),
        Trave => Color::srgb(1.0, 0.62, 0.25),
        Barreira | Fora => Color::srgb(1.0, 0.42, 0.36),
    }
}

/// Do branco, sem giro, ao magenta em 800 rpm, passando pelo ciano. Acima de 1 para o bloom pegar.
fn cor_do_giro(rpm: f32) -> LinearRgba {
    let t = (rpm / regras::Cobranca::EFEITO_MAX_RPM as f32).clamp(0.0, 1.0);
    let (branco, ciano, magenta) =
        (Vec3::new(2.2, 2.2, 2.2), Vec3::new(0.3, 2.2, 2.6), Vec3::new(2.8, 0.4, 2.2));
    let cor = if t < 0.5 { branco.lerp(ciano, t * 2.0) } else { ciano.lerp(magenta, t * 2.0 - 1.0) };
    LinearRgba::rgb(cor.x, cor.y, cor.z)
}

/// A prévia parcial: os primeiros metros do voo, sumindo antes da barreira, e a sombra dela no chão.
pub fn desenhar_previa(desafio: Res<Desafio>, previa: Res<Previa>, mut gizmos: Gizmos) {
    if desafio.fase != Fase::Mira || previa.pontos.len() < 2 {
        return;
    }
    let total = previa.pontos.len() as f32;
    let some = |i: usize| 1.0 - 0.9 * (i as f32 / total).powi(2);
    gizmos.linestrip_gradient(
        previa.pontos.iter().enumerate().map(|(i, p)| (ponto(*p), COR_DA_PREVIA.with_alpha(some(i)))),
    );
    gizmos.linestrip_gradient(previa.pontos.iter().enumerate().map(|(i, p)| {
        (Vec3::new(p.x as f32, 0.02, p.z as f32), LinearRgba::new(0.0, 0.0, 0.0, 0.4 * some(i)))
    }));
}

/// Círculo no plano em `x`, onde a bola o cruzou.
fn marca_de_cruzamento(gizmos: &mut Gizmos, x: f64, cruzamento: Option<regras::Cruzamento>, cor: Color) {
    if let Some(cruzamento) = cruzamento {
        let centro = Vec3::new(x as f32, cruzamento.y as f32, cruzamento.z as f32);
        let de_frente = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        gizmos.circle(Isometry3d::new(centro, de_frente), regras::RAIO as f32, cor);
    }
}

fn marcas_da_cobranca(gizmos: &mut Gizmos, resumo: &Resumo, cor: Color) {
    marca_de_cruzamento(gizmos, regras::BARREIRA_X, resumo.voo.na_barreira, cor);
    marca_de_cruzamento(gizmos, regras::LINHA_DO_GOL_X, resumo.voo.na_linha, cor);
}

/// O rastro da cobrança em curso, colorido pelo giro, e os fantasmas das anteriores com as marcas
/// de onde cruzaram a barreira e a linha.
pub fn desenhar_rastros(desafio: Res<Desafio>, rastro: Res<Rastro>, mut gizmos: Gizmos) {
    for (idade, fantasma) in rastro.fantasmas.iter().enumerate() {
        let cor = cor_do_desfecho(fantasma.resumo.desfecho).with_alpha(0.55 / (idade as f32 + 1.0));
        gizmos.linestrip(fantasma.caminho.iter().copied(), cor);
        marcas_da_cobranca(&mut gizmos, &fantasma.resumo, cor);
    }
    if desafio.fase == Fase::Mira {
        return;
    }
    gizmos.linestrip_gradient(rastro.atual.iter().map(|amostra| (amostra.pos, cor_do_giro(amostra.rpm))));
    if desafio.fase == Fase::Resultado
        && let Some(resumo) = &desafio.ultimo
    {
        marcas_da_cobranca(&mut gizmos, resumo, cor_do_desfecho(resumo.desfecho));
    }
}

/// A rede em grade. Onde a bola a empurra, a malha acompanha o quanto o corpo da rede cedeu, com
/// o bojo centrado no último ponto em que a bola esteve encostada.
pub fn desenhar_rede(
    desafio: Res<Desafio>,
    bola: Query<&Transform, With<crate::ActiveBall>>,
    mut tracos: Gizmos<TracosDaRede>,
    mut bojo: Local<Vec3>,
) {
    let cedida = ponto(desafio.arena.cedimento_da_rede());
    let frente = regras::LINHA_DO_GOL_X as f32;
    let fundo = frente + regras::GOL_PROFUNDIDADE as f32;
    let topo = (regras::GOL_ALTURA + regras::TRAVE_DIAMETRO * 0.5) as f32;
    let meio = regras::GOL_CENTRO_Z as f32;
    let lado = ((regras::GOL_LARGURA + regras::TRAVE_DIAMETRO) * 0.5) as f32;

    if let Ok(bola) = bola.single() {
        let p = bola.translation;
        let encostada = p.x > fundo - 0.5 || (p.x > frente && (p.z - meio).abs() > lado - 0.5);
        if encostada && desafio.arena.tocou(super::campo::CORPO_REDE) {
            *bojo = p;
        }
    }
    let em_repouso = cedida.length() < 0.002;
    let bojo = *bojo;
    // Deslocamento de um ponto do fundo (para trás) ou de um lado (para fora), perto do bojo.
    let no_fundo = |p: Vec3| {
        let d = Vec2::new(p.y - bojo.y, p.z - bojo.z).length();
        p + Vec3::new(cedida.x, 0.0, cedida.z) * (-(d / RAIO_DO_BOJO_M).powi(2)).exp()
    };
    let no_lado = |p: Vec3| {
        let d = Vec3::new(p.x - bojo.x, p.y - bojo.y, p.z - bojo.z).length();
        p + Vec3::new(0.0, 0.0, cedida.z) * (-(d / RAIO_DO_BOJO_M).powi(2)).exp()
    };

    // Uma família de linhas paralelas num painel: `de` e `ate` são as pontas da primeira linha,
    // `passo` leva de uma linha à seguinte e `curva` aplica o bojo.
    let mut painel = |de: Vec3, ate: Vec3, passo: Vec3, linhas: usize, curva: &dyn Fn(Vec3) -> Vec3| {
        let trechos = if em_repouso { 1 } else { ((ate - de).length() / MALHA_DA_REDE_M).ceil() as usize };
        for linha in 0..=linhas {
            let desvio = passo * linha as f32;
            tracos.linestrip(
                (0..=trechos).map(|i| curva(de.lerp(ate, i as f32 / trechos as f32) + desvio)),
                COR_DA_REDE,
            );
        }
    };
    let reta: &dyn Fn(Vec3) -> Vec3 = &|p| p;
    let quantas = |extensao: f32| (extensao / MALHA_DA_REDE_M).round().max(1.0) as usize;
    let (em_z, em_y, em_x) = (quantas(2.0 * lado), quantas(topo), quantas(fundo - frente));
    let (dz, dy, dx) = (2.0 * lado / em_z as f32, topo / em_y as f32, (fundo - frente) / em_x as f32);
    let (esq, dir) = (meio - lado, meio + lado);

    // Fundo: linhas em pé e deitadas.
    painel(Vec3::new(fundo, 0.0, esq), Vec3::new(fundo, topo, esq), Vec3::Z * dz, em_z, &no_fundo);
    painel(Vec3::new(fundo, 0.0, esq), Vec3::new(fundo, 0.0, dir), Vec3::Y * dy, em_y, &no_fundo);
    // Lados.
    for z in [esq, dir] {
        painel(Vec3::new(frente, 0.0, z), Vec3::new(frente, topo, z), Vec3::X * dx, em_x, &no_lado);
        painel(Vec3::new(frente, 0.0, z), Vec3::new(fundo, 0.0, z), Vec3::Y * dy, em_y, &no_lado);
    }
    // Teto, que não cede.
    painel(Vec3::new(frente, topo, esq), Vec3::new(fundo, topo, esq), Vec3::Z * dz, em_z, reta);
    painel(Vec3::new(frente, topo, esq), Vec3::new(frente, topo, dir), Vec3::X * dx, em_x, reta);
}

/// O alvo pulsa enquanto espera a bola e acende de vez quando o objetivo é cumprido.
pub fn pulsar_alvo(
    relogio: Res<Time<Real>>,
    desafio: Res<Desafio>,
    alvo: Res<MateriaisDoAlvo>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cumprido = desafio.fase == Fase::Resultado && desafio.estrelas.is_some();
    let (ritmo, base, amplitude) = if cumprido { (14.0, 5.0, 4.0) } else { (3.2, 1.0, 1.2) };
    let brilho = base + amplitude * (0.5 + 0.5 * (relogio.elapsed_secs() * ritmo).sin());
    let ouro = LinearRgba::rgb(1.0, 0.62, 0.10);
    if let Some(mut material) = materials.get_mut(&alvo.preenchimento) {
        material.emissive = ouro * (brilho * 2.2);
    }
    if let Some(mut material) = materials.get_mut(&alvo.moldura) {
        material.emissive = ouro * (brilho * 5.0);
    }
}
