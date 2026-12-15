//! Controle multi-globo (1 a 7 máquinas em linha reta; anel e arco por `--arranjo`), placar lateral direito com bolas 2D
//! coloridas, quadrado animado de destaque pré-caixa e auditoria estatística de aleatoriedade
//! (`TASK-RF-039` / `TASK-RF-040`).
//!
//! Arquitetura Data-Oriented (Bevy ECS):
//! - Cada globo possui `GloboId(usize)` independente, semente própria e deslocamento horizontal `X`.
//! - **Em 1 globo:** barra inferior compacta colada logo acima do placar clássico (`Quantidade de
//!   Globos  Aumentar [Q] : Diminuir [E]`), com controles extras ocultos via `Display::None`.
//! - **Em 2..7 globos:** barra única de controle e auditoria no rodapé + pilha vertical de cards
//!   coloridos na lateral direita (abaixo do card `[F]` de FPS), cada um com:
//!   1. **Quadrado animado de destaque** à esquerda (antes das 6 bolinhas): expande suavemente
//!      quando uma bola sai do globo (catraca/calha) e retrai suavemente quando ela cai na caixa.
//!   2. **6 esferas 2D HD coloridas** (mesmo visual do placar principal, em tamanho compacto),
//!      recebendo cada bola com animação pop-in somente depois que ela cai na caixa coletora.

use std::collections::HashSet;

use bevy::{picking::hover::Hovered, prelude::*};

use crate::physics::sorteio::EstadoSorteio as FaseSorteio;

/// Quantidade máxima de globos do modo de simulação: 7, com a interface de cada um (mais que isso, os
/// resultados não cabem na tela). Em linha reta por padrão; anel e arco só pela opção `--arranjo`,
/// guardados para o estúdio dinâmico (TASK-RF-060, TASK-RF-061).
pub(super) const MAX_GLOBOS: usize = 7;
/// A partir de quantos globos o anel e o arco valem (com 1 ou 2, é sempre a linha).
pub(super) const MIN_GLOBOS_ARRANJO: usize = 3;
/// Quantidade de dezenas por sorteio exibidas nos cards laterais.
const TOTAL_SLOTS: usize = 6;
/// Espaçamento centro-a-centro (m) entre globos lado a lado (cada mesa tem 0,82 m de largura).
pub(super) const ESPACAMENTO_GLOBOS_M: f32 = 1.02;

/// Caixa de uma mesa com globo nas coordenadas do globo (+Z é a frente, onde ficam a TV e a câmera
/// da mesa), medida no `globo_stresa_th.glb` com a hierarquia de nós (TASK-RF-060).
pub(super) const MESA_MIN: Vec3 = Vec3::new(-0.41, 0.0, -0.70);
pub(super) const MESA_MAX: Vec3 = Vec3::new(0.41, 2.07, 0.40);
/// Vão mínimo entre duas mesas vizinhas: o mesmo da linha de hoje (1,02 m entre centros − 0,82 m).
pub(super) const FOLGA_ENTRE_MESAS_M: f32 = 0.20;
/// Abertura máxima do arco com `MAX_GLOBOS`: mais que isso, as pontas ficam de lado para a câmera.
const ABERTURA_MAXIMA_ARCO_RAD: f32 = 150.0 * std::f32::consts::PI / 180.0;
/// Quanto a câmera do arco vai para cada lado, a partir da frente.
const AMPLITUDE_CAMERA_ARCO_RAD: f32 = 20.0 * std::f32::consts::PI / 180.0;
/// Altura do ponto para onde a câmera do arranjo olha (meio dos globos).
const ALTURA_ALVO_ARRANJO_M: f32 = 0.95;
/// FOV vertical (graus) no anel e no arco.
const FOV_ARRANJO_GRAUS: f32 = 50.0;
/// Proporção da janela do sorteio (1480 × 920).
pub(super) const ASPECTO_JANELA: f32 = 1480.0 / 920.0;
/// Parte da tela (NDC) onde os globos podem aparecer: à direita fica a coluna de placares (~300 px),
/// em cima a barra pública e embaixo a barra de controle.
pub(super) const JANELA_UTIL_NDC: (Vec2, Vec2) = (Vec2::new(-0.97, -0.78), Vec2::new(0.58, 0.85));
/// Pontos do caminho da câmera conferidos (um a cada 5°).
pub(super) const AMOSTRAS_DO_CAMINHO: usize = 72;

/// Forma do arranjo dos globos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FormaArranjo {
    /// A linha reta de sempre, 1,02 m entre centros (padrão).
    Linha,
    /// Globos num círculo virados para fora; a câmera dá a volta por fora.
    Anel,
    /// Globos num arco virados para o centro (anfiteatro); a câmera vai e volta num arco na frente.
    Arco,
}

/// Arranjo dos globos e o caminho da câmera (`--arranjo` e afins).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Arranjo {
    pub forma: FormaArranjo,
    /// Raio do anel ou do arco (m); `None` é o menor que deixa a folga entre as mesas.
    pub raio_m: Option<f32>,
    /// Distância horizontal da câmera ao alvo (m); `None` é a menor com todos os globos no quadro.
    pub camera_raio_m: Option<f32>,
    /// Altura da câmera (m).
    pub camera_altura_m: f32,
    /// Velocidade da câmera (rad/s): no anel, da volta; no arco, da fase do vai e vem.
    pub camera_vel_rad_s: f32,
    /// Onde a câmera começa no caminho (rad), para as capturas.
    pub camera_fase_inicial_rad: f32,
}

impl Default for Arranjo {
    fn default() -> Self {
        Self::da_forma(FormaArranjo::Linha)
    }
}

impl Arranjo {
    /// Arranjo pedido na linha de comando, para o teste da TASK-RF-060: `--arranjo anel|arco`, e
    /// `--arranjo-raio`, `--camera-raio`, `--camera-altura` (m), `--camera-vel` (rad/s) e
    /// `--camera-fase` (graus). Sem `--arranjo`, a linha.
    pub(super) fn da_linha_de_comando(args: &[String]) -> Result<Self, String> {
        let valor = |nome: &str| args.iter().position(|a| a == nome).and_then(|i| args.get(i + 1));
        let numero = |nome: &str| -> Result<Option<f32>, String> {
            valor(nome)
                .map(|v| v.parse::<f32>().map_err(|_| format!("{nome} {v}: número inválido")))
                .transpose()
        };
        let forma = match valor("--arranjo").map(String::as_str) {
            None | Some("linha") => FormaArranjo::Linha,
            Some("anel") => FormaArranjo::Anel,
            Some("arco") => FormaArranjo::Arco,
            Some(outro) => return Err(format!("--arranjo {outro}: use linha, anel ou arco")),
        };
        let mut arranjo = Self::da_forma(forma);
        arranjo.raio_m = numero("--arranjo-raio")?;
        arranjo.camera_raio_m = numero("--camera-raio")?;
        if let Some(h) = numero("--camera-altura")? {
            arranjo.camera_altura_m = h;
        }
        if let Some(v) = numero("--camera-vel")? {
            arranjo.camera_vel_rad_s = v;
        }
        if let Some(graus) = numero("--camera-fase")? {
            arranjo.camera_fase_inicial_rad = graus.to_radians();
        }
        Ok(arranjo)
    }

    /// Com `n` globos, eles ficam em anel ou arco e a câmera segue o caminho.
    pub(super) fn usa_caminho(&self, n: usize) -> bool {
        self.forma != FormaArranjo::Linha && n >= MIN_GLOBOS_ARRANJO
    }

    pub(super) fn da_forma(forma: FormaArranjo) -> Self {
        let camera_altura_m = match forma {
            FormaArranjo::Linha | FormaArranjo::Anel => 2.6,
            FormaArranjo::Arco => 2.0,
        };
        // Uma volta (ou um vai e vem) por minuto.
        Self {
            forma,
            raio_m: None,
            camera_raio_m: None,
            camera_altura_m,
            camera_vel_rad_s: std::f32::consts::TAU / 60.0,
            camera_fase_inicial_rad: 0.0,
        }
    }
}

/// Geometria do arranjo com `n` globos, calculada uma vez a cada mudança (as buscas custam).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct GeometriaArranjo {
    pub poses: Vec<Transform>,
    /// Raio do anel ou do arco (m); 0 na linha.
    pub raio: f32,
    /// Para onde a câmera do arranjo olha (antes do desvio para a esquerda da tela).
    pub centro: Vec3,
    /// Distância horizontal da câmera ao centro (m).
    pub camera_raio: f32,
}

/// Poses, raio, centro e distância da câmera do arranjo com `quantidade` globos.
pub(super) fn geometria_do_arranjo(arranjo: &Arranjo, quantidade: usize) -> GeometriaArranjo {
    let poses = poses_dos_globos(quantidade, arranjo);
    let n = poses.len();
    let raio = if arranjo.usa_caminho(n) { raio_do_arranjo(arranjo, n) } else { 0.0 };
    let z_medio = poses.iter().map(|p| p.translation.z).sum::<f32>() / n as f32;
    let centro = Vec3::new(0.0, ALTURA_ALVO_ARRANJO_M, z_medio);
    let camera_raio = arranjo
        .camera_raio_m
        .unwrap_or_else(|| distancia_minima_da_camera(arranjo, &poses, centro).unwrap_or(15.0));
    GeometriaArranjo { poses, raio, centro, camera_raio }
}

fn raio_do_arranjo(arranjo: &Arranjo, n: usize) -> f32 {
    arranjo.raio_m.unwrap_or_else(|| match arranjo.forma {
        FormaArranjo::Linha => 0.0,
        FormaArranjo::Anel => raio_minimo_anel(n),
        FormaArranjo::Arco => raio_do_arco(),
    })
}

/// Menor `x` em `[lo, hi]` com `vale(x)`, supondo `vale` falso abaixo e verdadeiro acima.
fn bissecao(mut lo: f32, mut hi: f32, vale: impl Fn(f32) -> bool) -> f32 {
    for _ in 0..40 {
        let meio = 0.5 * (lo + hi);
        if vale(meio) {
            hi = meio;
        } else {
            lo = meio;
        }
    }
    hi
}

/// Pose (posição e giro) de cada globo. Só o desenho usa a pose: a física roda nas coordenadas do
/// globo (ADR-011). A linha reta de sempre, ou o anel ou o arco pedidos por `--arranjo`.
pub(super) fn poses_dos_globos(quantidade: usize, arranjo: &Arranjo) -> Vec<Transform> {
    let n = quantidade.clamp(1, MAX_GLOBOS);
    if !arranjo.usa_caminho(n) {
        let metade = (n as f32 - 1.0) * 0.5;
        return (0..n).map(|i| Transform::from_xyz((i as f32 - metade) * ESPACAMENTO_GLOBOS_M, 0.0, 0.0)).collect();
    }
    let raio = raio_do_arranjo(arranjo, n);
    match arranjo.forma {
        FormaArranjo::Arco => poses_em_arco(n, raio, passo_minimo_arco(raio)),
        FormaArranjo::Linha | FormaArranjo::Anel => poses_em_anel(n, raio),
    }
}

/// Globo `i` no ângulo `TAU·i/n` a partir da frente (+Z), virado para fora; o globo 2 fica à
/// direita do 1 para quem olha da frente.
fn poses_em_anel(n: usize, raio: f32) -> Vec<Transform> {
    (0..n)
        .map(|i| {
            let ang = std::f32::consts::TAU * i as f32 / n as f32;
            Transform::from_xyz(raio * ang.sin(), 0.0, raio * ang.cos()).with_rotation(Quat::from_rotation_y(ang))
        })
        .collect()
}

/// Globos num arco de centro na origem, atrás dela (-Z), virados para o centro, da esquerda para a
/// direita de quem olha da frente.
fn poses_em_arco(n: usize, raio: f32, passo: f32) -> Vec<Transform> {
    let metade = (n as f32 - 1.0) * 0.5;
    (0..n)
        .map(|i| {
            let ang = (i as f32 - metade) * passo;
            Transform::from_xyz(raio * ang.sin(), 0.0, -raio * ang.cos()).with_rotation(Quat::from_rotation_y(-ang))
        })
        .collect()
}

/// Cantos da mesa no chão (plano XZ do mundo), na pose dada.
fn contorno_da_mesa(pose: &Transform) -> [Vec2; 4] {
    [(MESA_MIN.x, MESA_MIN.z), (MESA_MAX.x, MESA_MIN.z), (MESA_MAX.x, MESA_MAX.z), (MESA_MIN.x, MESA_MAX.z)].map(|(x, z)| {
        let p = pose.transform_point(Vec3::new(x, 0.0, z));
        Vec2::new(p.x, p.z)
    })
}

fn distancia_ponto_segmento(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Os dois retângulos se cruzam (teste dos eixos separadores).
fn retangulos_se_cruzam(a: &[Vec2; 4], b: &[Vec2; 4]) -> bool {
    for poligono in [a, b] {
        for i in 0..4 {
            let aresta = poligono[(i + 1) % 4] - poligono[i];
            let eixo = Vec2::new(-aresta.y, aresta.x);
            let (min_a, max_a) = a.iter().map(|p| p.dot(eixo)).fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
            let (min_b, max_b) = b.iter().map(|p| p.dot(eixo)).fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
            if max_a < min_b || max_b < min_a {
                return false;
            }
        }
    }
    true
}

/// Vão entre duas mesas no chão (m); 0 quando se cruzam.
pub(super) fn distancia_entre_mesas(a: &Transform, b: &Transform) -> f32 {
    let (pa, pb) = (contorno_da_mesa(a), contorno_da_mesa(b));
    if retangulos_se_cruzam(&pa, &pb) {
        return 0.0;
    }
    let mut menor = f32::MAX;
    for (p, q) in [(&pa, &pb), (&pb, &pa)] {
        for v in p {
            for i in 0..4 {
                menor = menor.min(distancia_ponto_segmento(*v, q[i], q[(i + 1) % 4]));
            }
        }
    }
    menor
}

/// Menor vão entre quaisquer duas mesas das poses.
pub(super) fn menor_vao_entre_mesas(poses: &[Transform]) -> f32 {
    let mut menor = f32::MAX;
    for i in 0..poses.len() {
        for j in (i + 1)..poses.len() {
            menor = menor.min(distancia_entre_mesas(&poses[i], &poses[j]));
        }
    }
    menor
}

/// Menor raio do anel de `n` globos com a folga entre as mesas.
pub(super) fn raio_minimo_anel(n: usize) -> f32 {
    bissecao(0.3, 15.0, |r| menor_vao_entre_mesas(&poses_em_anel(n, r)) >= FOLGA_ENTRE_MESAS_M)
}

/// Menor passo angular entre dois globos vizinhos do arco de raio `raio` com a folga entre as mesas.
pub(super) fn passo_minimo_arco(raio: f32) -> f32 {
    bissecao(0.0, std::f32::consts::FRAC_PI_2, |passo| {
        menor_vao_entre_mesas(&poses_em_arco(2, raio, passo)) >= FOLGA_ENTRE_MESAS_M
    })
}

/// Raio do arco: o menor em que `MAX_GLOBOS` cabem na abertura máxima. O mesmo raio vale para
/// qualquer quantidade (com menos globos o arco só fecha menos).
pub(super) fn raio_do_arco() -> f32 {
    bissecao(0.5, 30.0, |r| (MAX_GLOBOS as f32 - 1.0) * passo_minimo_arco(r) <= ABERTURA_MAXIMA_ARCO_RAD)
}

/// Câmera em órbita: `(alvo, yaw, pitch, distancia)`, como em `OrbitaGlobo`.
pub(super) type VistaOrbita = (Vec3, f32, f32, f32);

/// Onde a câmera do arranjo está na `fase` do caminho, a `camera_raio` do `centro` na horizontal.
/// O alvo anda para a direita da câmera para os globos ficarem à esquerda da coluna de placares.
pub(super) fn vista_no_caminho(arranjo: &Arranjo, centro: Vec3, camera_raio: f32, fase: f32) -> VistaOrbita {
    let yaw = match arranjo.forma {
        FormaArranjo::Linha | FormaArranjo::Anel => fase,
        FormaArranjo::Arco => AMPLITUDE_CAMERA_ARCO_RAD * fase.sin(),
    };
    let subida = arranjo.camera_altura_m - centro.y;
    let pitch = subida.atan2(camera_raio);
    let distancia = camera_raio.hypot(subida);
    // Centro dos globos no meio da janela útil, em NDC.
    let x_ndc = 0.5 * (JANELA_UTIL_NDC.0.x + JANELA_UTIL_NDC.1.x);
    let meia_largura = (FOV_ARRANJO_GRAUS.to_radians() * 0.5).tan() * ASPECTO_JANELA;
    let direita = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let alvo = centro - direita * (x_ndc * meia_largura * distancia);
    (alvo, yaw, pitch, distancia)
}

/// Posição da câmera de uma órbita (a mesma conta de `orbitar_camera`, sem as paredes).
pub(super) fn posicao_da_orbita((alvo, yaw, pitch, distancia): VistaOrbita) -> Vec3 {
    alvo + Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()) * distancia
}

/// Todas as mesas inteiras dentro da janela útil, vistas da órbita com o FOV vertical dado.
pub(super) fn mesas_no_quadro(poses: &[Transform], vista: VistaOrbita, fov_vertical_graus: f32) -> bool {
    let camera = Transform::from_translation(posicao_da_orbita(vista)).looking_at(vista.0, Vec3::Y);
    let vista_do_mundo = camera.to_matrix().inverse();
    let meia_altura = (fov_vertical_graus.to_radians() * 0.5).tan();
    let meia_largura = meia_altura * ASPECTO_JANELA;
    let (min, max) = JANELA_UTIL_NDC;
    poses.iter().all(|pose| {
        (0..8).all(|c| {
            let local = Vec3::new(
                if c & 1 == 0 { MESA_MIN.x } else { MESA_MAX.x },
                if c & 2 == 0 { MESA_MIN.y } else { MESA_MAX.y },
                if c & 4 == 0 { MESA_MIN.z } else { MESA_MAX.z },
            );
            // A câmera olha para -Z: a profundidade é -z.
            let v = vista_do_mundo.transform_point3(pose.transform_point(local));
            if -v.z <= 0.05 {
                return false;
            }
            let ndc = Vec2::new(v.x / (-v.z * meia_largura), v.y / (-v.z * meia_altura));
            ndc.x >= min.x && ndc.x <= max.x && ndc.y >= min.y && ndc.y <= max.y
        })
    })
}

/// Todas as mesas no quadro nos `AMOSTRAS_DO_CAMINHO` pontos do caminho da câmera.
pub(super) fn caminho_mantem_todos_no_quadro(arranjo: &Arranjo, poses: &[Transform], centro: Vec3, camera_raio: f32) -> bool {
    (0..AMOSTRAS_DO_CAMINHO).all(|k| {
        let fase = std::f32::consts::TAU * k as f32 / AMOSTRAS_DO_CAMINHO as f32;
        mesas_no_quadro(poses, vista_no_caminho(arranjo, centro, camera_raio, fase), FOV_ARRANJO_GRAUS)
    })
}

/// Menor distância horizontal da câmera (de 5 em 5 cm, de 2 a 15 m) com todos os globos no quadro
/// em todo o caminho; `None` se nenhuma serve.
pub(super) fn distancia_minima_da_camera(arranjo: &Arranjo, poses: &[Transform], centro: Vec3) -> Option<f32> {
    (40..300).map(|k| k as f32 * 0.05).find(|&d| caminho_mantem_todos_no_quadro(arranjo, poses, centro, d))
}

/// Enquadramento `(alvo, yaw, pitch, distancia)` que mantém todos os `1..=7` globos visíveis
/// em linha reta, reservando folga à direita para a pilha vertical de placares coloridos quando
/// há 2..7 globos. No anel e no arco, quem enquadra é o caminho da câmera (`vista_no_caminho`).
pub(super) fn enquadramento_camera_para_globos(quantidade: usize) -> (Vec3, f32, f32, f32) {
    match quantidade.clamp(1, MAX_GLOBOS) {
        1 => (Vec3::new(0.0, 0.98, 0.05), -0.35, 0.10, 2.15),
        2 => (Vec3::new(0.28, 1.02, 0.0), 0.0, 0.07, 3.05),
        3 => (Vec3::new(0.36, 1.02, 0.0), 0.0, 0.07, 3.90),
        4 => (Vec3::new(0.46, 1.02, 0.0), 0.0, 0.06, 4.70),
        5 => (Vec3::new(0.56, 1.02, 0.0), 0.0, 0.06, 5.25),
        6 => (Vec3::new(0.68, 1.02, 0.0), 0.0, 0.06, 5.56),
        // Achado pela mesma conta do teste `enquadramento_da_linha_mostra_todos_os_globos`, com a
        // câmera dentro da parede de hoje (5,65 m).
        _ => (Vec3::new(0.90, 1.02, 0.0), 0.0, 0.04, 5.50),
    }
}

/// Vista 3/4 (F1) que mostra todos os globos da linha: a câmera à frente e à esquerda do primeiro
/// globo, olhando a fileira em diagonal (o primeiro perto, à esquerda; o último ao fundo, à direita).
/// Procura o giro e a menor distância em que todas as mesas cabem na parte útil da tela
/// (`mesas_no_quadro`) com a câmera dentro da parede. Com 1 globo, a vista 3/4 de sempre.
pub(super) fn enquadramento_3_4_para_globos(quantidade: usize, arranjo: &Arranjo) -> VistaOrbita {
    let n = quantidade.clamp(1, MAX_GLOBOS);
    if n == 1 || arranjo.usa_caminho(n) {
        return (Vec3::new(0.0, 0.98, 0.05), -0.35, 0.10, 2.15);
    }
    let poses = poses_dos_globos(n, arranjo);
    let fov = fov_vertical_para_globos(n, arranjo);
    let alvo = Vec3::new(0.0, 1.0, 0.0);
    let pitch = 0.14;
    let mut melhor: Option<VistaOrbita> = None;
    for passo_yaw in 0..=16 {
        let yaw = -0.35 - passo_yaw as f32 * 0.05;
        for passo_d in 0..=140 {
            let vista = (alvo, yaw, pitch, 1.5 + passo_d as f32 * 0.05);
            let camera = posicao_da_orbita(vista);
            if camera.x.hypot(camera.z) > PAREDE_M {
                break;
            }
            if mesas_no_quadro(&poses, vista, fov) {
                if melhor.is_none_or(|m| vista.3 < m.3) {
                    melhor = Some(vista);
                }
                break;
            }
        }
    }
    // Sem solução dentro da parede, a vista de frente da linha, que sempre cabe.
    melhor.unwrap_or_else(|| enquadramento_camera_para_globos(n))
}

/// Raio da parede do estúdio (m): a câmera não passa dela.
const PAREDE_M: f32 = 5.65;

/// FOV vertical (graus): na linha, 45° para 1–4 globos e mais aberto (51°–58°) para 5–7, deixando
/// os globos livres à esquerda da coluna de placares; no anel e no arco, o FOV do caminho da câmera.
pub(super) fn fov_vertical_para_globos(quantidade: usize, arranjo: &Arranjo) -> f32 {
    let n = quantidade.clamp(1, MAX_GLOBOS);
    if arranjo.usa_caminho(n) {
        return FOV_ARRANJO_GRAUS;
    }
    match n {
        1..=4 => 45.0,
        5 => 51.0,
        _ => 58.0,
    }
}

/// Snapshot puro de métricas de aleatoriedade calculadas sobre os globos ativos e o histórico.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct ResumoAleatoriedade {
    pub total_sorteadas_ativas: usize,
    pub distintas_ativas: usize,
    pub divergencia_pct: f32,
    pub pares_identicos: usize,
    pub sorteios_concluidos: usize,
    pub cobertura_universo: usize,
}

/// Auditoria cumulativa de aleatoriedade dos sorteios executados na sessão.
#[derive(Debug, Default, Clone)]
pub(super) struct AuditoriaAleatoriedade {
    pub jogos_concluidos: Vec<Vec<usize>>,
    pub dezenas_vistas: HashSet<usize>,
}

impl AuditoriaAleatoriedade {
    pub fn registrar_jogo_concluido(&mut self, mut numeros: Vec<usize>) {
        if numeros.is_empty() {
            return;
        }
        for &n in &numeros {
            self.dezenas_vistas.insert(n);
        }
        numeros.sort_unstable();
        self.jogos_concluidos.push(numeros);
    }

    /// Calcula divergência entre os resultados atualmente confirmados nos globos ativos + histórico.
    pub fn resumir(&self, resultados_ativos: &[Vec<usize>]) -> ResumoAleatoriedade {
        let mut total = 0usize;
        let mut distintas = HashSet::new();
        let mut completos: Vec<Vec<usize>> = Vec::new();

        for r in resultados_ativos {
            total += r.len();
            for &n in r {
                distintas.insert(n);
            }
            if r.len() >= TOTAL_SLOTS {
                let mut ord = r.clone();
                ord.sort_unstable();
                completos.push(ord);
            }
        }

        // Conta pares de jogos completos (nos ativos ou no histórico) com combinação idêntica.
        let base_jogos: &[Vec<usize>] = if self.jogos_concluidos.len() >= completos.len() {
            &self.jogos_concluidos
        } else {
            &completos
        };
        let mut pares_identicos = 0usize;
        for i in 0..base_jogos.len() {
            for j in (i + 1)..base_jogos.len() {
                if base_jogos[i] == base_jogos[j] {
                    pares_identicos += 1;
                }
            }
        }

        let divergencia_pct = if total == 0 {
            100.0
        } else {
            100.0 * (distintas.len() as f32 / total as f32)
        };

        let mut cobertura = self.dezenas_vistas.clone();
        for &n in &distintas {
            cobertura.insert(n);
        }

        ResumoAleatoriedade {
            total_sorteadas_ativas: total,
            distintas_ativas: distintas.len(),
            divergencia_pct,
            pares_identicos,
            sorteios_concluidos: self.jogos_concluidos.len(),
            cobertura_universo: cobertura.len(),
        }
    }
}

/// Marcador ECS ligando cada nó/entidade 3D ao índice de seu globo (`0..6`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GloboId(pub usize);

/// Raiz da cena glTF `globo_stresa_th.glb` de uma instância específica.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct RaizGlobo3d {
    pub indice: usize,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AcaoMultiGlobo {
    RemoverGlobo,
    AdicionarGlobo,
    IniciarTodos,
    ReiniciarTodos,
    DispararGlobo(usize),
}

#[derive(Component)]
pub(super) struct RaizDeckMultiGlobo;

/// Coluna lateral direita com os placares coloridos empilhados (`G1..G7`) quando há 2..7 globos.
#[derive(Component)]
pub(super) struct FaixaCardsMultiGlobo;

/// Itens da barra inferior exibidos apenas quando há 2..7 globos (`Display::None` em 1 globo).
#[derive(Component)]
pub(super) struct SomenteMultiGloboUi;

#[derive(Component)]
pub(super) struct TextoResumoMultiGlobo;

#[derive(Component)]
pub(super) struct TextoQtdGlobos;

#[derive(Component)]
pub(super) struct CardGloboUi {
    pub indice: usize,
}

#[derive(Component)]
pub(super) struct BotaoDisparoGlobo {
    pub indice: usize,
}

#[derive(Component)]
pub(super) struct TextoBotaoGlobo {
    pub indice: usize,
}

#[derive(Component)]
pub(super) struct TextoStatusGlobo {
    pub indice: usize,
}

/// Quadrado animado de destaque (posicionado antes das 6 bolinhas) que aparece enquanto a bola
/// está em exibição na catraca/calha e some suavemente ao cair na caixa coletora.
#[derive(Component)]
pub(super) struct DestaqueGloboUi {
    pub indice: usize,
}

/// Traço vertical dourado separando o quadrado de destaque das 6 esferas no card lateral.
#[derive(Component)]
pub(super) struct SeparadorDestaqueGlobo {
    pub indice: usize,
}

#[derive(Component)]
pub(super) struct ImagemDestaqueGlobo {
    pub indice: usize,
}

/// Imagem da esfera 2D HD colorida (ou slot vazio numerado) dentro da moldura circular.
#[derive(Component)]
pub(super) struct ImagemSlotMultiGlobo {
    pub globo: usize,
    pub slot: usize,
}

const DECK_BG: Color = Color::srgba(0.038, 0.062, 0.125, 0.90);
const DECK_BORDA: Color = Color::srgba(0.86, 0.72, 0.44, 0.48);
const CARD_BG: Color = Color::srgba(0.038, 0.072, 0.152, 0.92);
const CARD_BORDA: Color = Color::srgba(0.36, 0.56, 0.82, 0.46);
const BTN_NORMAL: Color = Color::srgb(0.14, 0.21, 0.34);
const BTN_HOVER: Color = Color::srgb(0.22, 0.33, 0.50);
const BTN_ACAO: Color = Color::srgb(0.12, 0.54, 0.34);
const BTN_ATIVO: Color = Color::srgb(0.86, 0.46, 0.12);
const BTN_CONCLUIDO: Color = Color::srgb(0.14, 0.48, 0.76);
const TXT_CLARO: Color = Color::srgb(0.95, 0.97, 1.0);
const TXT_SUAVE: Color = Color::srgb(0.75, 0.82, 0.92);
const TXT_OURO: Color = Color::srgb(0.94, 0.79, 0.45);

/// Monta a barra inferior de controle multi-globo e a coluna lateral direita com até 7 placares
/// coloridos empilhados (cada um com quadrado de destaque animado à esquerda das 6 esferas 2D).
pub(super) fn montar_ui_multi_globo(
    commands: &mut Commands,
    fonte: Handle<Font>,
    slots_vazios: [Handle<Image>; TOTAL_SLOTS],
) {
    // 1. Barra inferior centralizada (compacta em 1 globo; expande em linha única em 2..7 globos)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(112.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            RaizDeckMultiGlobo,
        ))
        .with_children(|raiz| {
            raiz.spawn((
                Node {
                    height: Val::Px(34.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(0.0)),
                    column_gap: Val::Px(6.0),
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(DECK_BG),
                BorderColor::all(DECK_BORDA),
                Hovered::default(),
            ))
            .with_children(|barra| {
                barra.spawn((
                    Text::new("Quantidade de Globos"),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 11.5.into(),
                        ..default()
                    },
                    TextColor(TXT_OURO),
                ));
                botao_acao(barra, &fonte, "Aumentar [Q]", AcaoMultiGlobo::AdicionarGlobo, 88.0, BTN_NORMAL, false);
                barra.spawn((
                    Text::new(":"),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 12.0.into(),
                        ..default()
                    },
                    TextColor(TXT_SUAVE),
                ));
                botao_acao(barra, &fonte, "Diminuir [E]", AcaoMultiGlobo::RemoverGlobo, 84.0, BTN_NORMAL, false);
                barra.spawn((
                    Node {
                        display: Display::None,
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                    Text::new("1 / 6"),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 12.0.into(),
                        ..default()
                    },
                    TextColor(TXT_CLARO),
                    TextoQtdGlobos,
                    SomenteMultiGloboUi,
                ));
                botao_acao(barra, &fonte, "Iniciar Todos", AcaoMultiGlobo::IniciarTodos, 94.0, BTN_ACAO, true);
                botao_acao(barra, &fonte, "Reiniciar", AcaoMultiGlobo::ReiniciarTodos, 70.0, BTN_NORMAL, true);
                barra.spawn((
                    Node {
                        display: Display::None,
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                    Text::new(""),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 11.5.into(),
                        ..default()
                    },
                    TextColor(TXT_SUAVE),
                    TextoResumoMultiGlobo,
                    SomenteMultiGloboUi,
                ));
            });
        });

    // 2. Coluna lateral direita com até 7 placares coloridos empilhados (`Display::None` em 1 globo)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(182.0),
                right: Val::Px(16.0),
                display: Display::None,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(6.0),
                ..default()
            },
            Visibility::Hidden,
            FaixaCardsMultiGlobo,
        ))
        .with_children(|coluna| {
            for idx in 0..MAX_GLOBOS {
                coluna
                    .spawn((
                        Node {
                            display: Display::None,
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(CARD_BG),
                        BorderColor::all(CARD_BORDA),
                        Visibility::Hidden,
                        CardGloboUi { indice: idx },
                    ))
                    .with_children(|card| {
                        // Cabeçalho compacto: botão individual G1..G7 + status/semente
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn((
                                Node {
                                    height: Val::Px(20.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(0.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(BTN_ACAO),
                                Hovered::default(),
                                AcaoMultiGlobo::DispararGlobo(idx),
                                BotaoDisparoGlobo { indice: idx },
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(format!("G{} [{}]", idx + 1, idx + 1)),
                                    TextFont {
                                        font: fonte.clone().into(),
                                        font_size: 11.0.into(),
                                        ..default()
                                    },
                                    TextColor(TXT_CLARO),
                                    TextoBotaoGlobo { indice: idx },
                                ));
                            });

                            top.spawn((
                                Text::new("Pronto"),
                                TextFont {
                                    font: fonte.clone().into(),
                                    font_size: 10.5.into(),
                                    ..default()
                                },
                                TextColor(TXT_SUAVE),
                                TextoStatusGlobo { indice: idx },
                            ));
                        });

                        // Linha das esferas 2D: [Quadrado de destaque animado (antes das 6)] + [6 esferas coloridas]
                        card.spawn(Node {
                            height: Val::Px(48.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|linha| {
                            // Quadrado de destaque (aparece suavemente à esquerda só enquanto a bola está na calha)
                            linha
                                .spawn((
                                    Node {
                                        display: Display::None,
                                        width: Val::Px(0.0),
                                        height: Val::Px(46.0),
                                        margin: UiRect::right(Val::Px(0.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border_radius: BorderRadius::all(Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.08, 0.16, 0.30, 0.0)),
                                    BorderColor::all(Color::srgba(0.95, 0.80, 0.46, 0.0)),
                                    DestaqueGloboUi { indice: idx },
                                ))
                                .with_children(|dest| {
                                    dest.spawn((
                                        ImageNode::new(slots_vazios[0].clone()),
                                        Node {
                                            width: Val::Px(0.0),
                                            height: Val::Px(0.0),
                                            ..default()
                                        },
                                        ImagemDestaqueGlobo { indice: idx },
                                    ));
                                });

                            // Traço vertical dourado separando o quadrado de destaque das 6 bolas finais
                            linha.spawn((
                                Node {
                                    display: Display::None,
                                    width: Val::Px(2.0),
                                    height: Val::Px(36.0),
                                    margin: UiRect::axes(Val::Px(0.0), Val::Px(0.0)),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.92, 0.78, 0.48, 0.0)),
                                SeparadorDestaqueGlobo { indice: idx },
                            ));

                            // 6 esferas 2D coloridas (mesmo estilo do placar principal, compactadas para caber 6 cards)
                            linha
                                .spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(4.0),
                                    ..default()
                                })
                                .with_children(|slots| {
                                    for (s, sprite_vazio) in slots_vazios.iter().enumerate() {
                                        slots
                                            .spawn(Node {
                                                width: Val::Px(34.0),
                                                height: Val::Px(34.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            })
                                            .with_children(|mold| {
                                                mold.spawn((
                                                    ImageNode::new(sprite_vazio.clone()),
                                                    Node {
                                                        width: Val::Px(32.0),
                                                        height: Val::Px(32.0),
                                                        ..default()
                                                    },
                                                    ImagemSlotMultiGlobo { globo: idx, slot: s },
                                                ));
                                            });
                                    }
                                });
                        });
                    });
            }
        });
}

fn botao_acao(
    pai: &mut ChildSpawnerCommands,
    fonte: &Handle<Font>,
    rotulo: &str,
    acao: AcaoMultiGlobo,
    largura: f32,
    cor: Color,
    somente_multi: bool,
) {
    let mut cmd = pai.spawn((
        Node {
            display: if somente_multi { Display::None } else { Display::Flex },
            width: Val::Px(largura),
            height: Val::Px(24.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(cor),
        Hovered::default(),
        acao,
    ));
    if somente_multi {
        cmd.insert(SomenteMultiGloboUi);
    }
    cmd.with_children(|b| {
        b.spawn((
            Text::new(rotulo),
            TextFont {
                font: fonte.clone().into(),
                font_size: 11.5.into(),
                ..default()
            },
            TextColor(TXT_CLARO),
        ));
    });
}

/// Processa cliques nos botões do deck multi-globo e atualiza hover visual.
#[allow(clippy::type_complexity)]
pub(super) fn interagir_ui_multi_globo(
    mut estado: ResMut<super::EstadoSorteio>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut q_botoes: Query<(&Hovered, &AcaoMultiGlobo, &mut BackgroundColor), Without<BotaoDisparoGlobo>>,
    q_disparos: Query<(&Hovered, &AcaoMultiGlobo), With<BotaoDisparoGlobo>>,
) {
    // No benchmark, iniciar e somar globos são as ações do cartão do benchmark (TASK-SPIKE-022).
    if estado.ocultar_toda_ui || estado.benchmark {
        return;
    }
    let clicou = mouse.just_pressed(MouseButton::Left);
    let mut acao_clicada = None;

    for (hov, &acao, mut bg) in &mut q_botoes {
        let base = if acao == AcaoMultiGlobo::IniciarTodos {
            BTN_ACAO
        } else {
            BTN_NORMAL
        };
        if hov.get() {
            bg.0 = if clicou { BTN_ATIVO } else { BTN_HOVER };
            if clicou {
                acao_clicada = Some(acao);
            }
        } else {
            bg.0 = base;
        }
    }

    if clicou && acao_clicada.is_none() {
        for (hov, &acao) in &q_disparos {
            if hov.get() {
                acao_clicada = Some(acao);
                break;
            }
        }
    }

    let Some(acao) = acao_clicada else {
        return;
    };
    match acao {
        AcaoMultiGlobo::RemoverGlobo => estado.alterar_quantidade_globos(-1),
        AcaoMultiGlobo::AdicionarGlobo => estado.alterar_quantidade_globos(1),
        AcaoMultiGlobo::IniciarTodos => estado.iniciar_todos_globos(),
        AcaoMultiGlobo::ReiniciarTodos => estado.reiniciar_todos_globos(),
        AcaoMultiGlobo::DispararGlobo(idx) => estado.disparar_globo_individual(idx),
    }
}

/// Atualiza barra inferior, slide-in da coluna lateral direita, visibilidade dos cards, botões,
/// status por globo e resumo de aleatoriedade ao vivo.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn atualizar_barra_e_cards_multi_globo(
    time_real: Res<Time<Real>>,
    estado: Res<super::EstadoSorteio>,
    placar: Res<super::placar_tv::EstadoPlacarTv>,
    mut progresso_painel: Local<f32>,
    mut q_raiz: Query<
        (&mut Visibility, &mut Node),
        (
            With<RaizDeckMultiGlobo>,
            Without<FaixaCardsMultiGlobo>,
            Without<CardGloboUi>,
            Without<SomenteMultiGloboUi>,
        ),
    >,
    mut q_faixa: Query<
        (&mut Visibility, &mut Node),
        (
            With<FaixaCardsMultiGlobo>,
            Without<RaizDeckMultiGlobo>,
            Without<CardGloboUi>,
            Without<SomenteMultiGloboUi>,
        ),
    >,
    mut q_somente_multi: Query<
        &mut Node,
        (
            With<SomenteMultiGloboUi>,
            Without<RaizDeckMultiGlobo>,
            Without<FaixaCardsMultiGlobo>,
            Without<CardGloboUi>,
        ),
    >,
    mut q_qtd: Query<&mut Text, (With<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoBotaoGlobo>, Without<TextoStatusGlobo>)>,
    mut q_resumo: Query<&mut Text, (With<TextoResumoMultiGlobo>, Without<TextoQtdGlobos>, Without<TextoBotaoGlobo>, Without<TextoStatusGlobo>)>,
    mut q_cards: Query<
        (&CardGloboUi, &mut Node, &mut Visibility),
        (
            Without<RaizDeckMultiGlobo>,
            Without<FaixaCardsMultiGlobo>,
            Without<SomenteMultiGloboUi>,
        ),
    >,
    mut q_btn_bg: Query<(&BotaoDisparoGlobo, &mut BackgroundColor)>,
    mut q_btn_txt: Query<(&TextoBotaoGlobo, &mut Text), (Without<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoStatusGlobo>)>,
    mut q_status: Query<(&TextoStatusGlobo, &mut Text), (Without<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoBotaoGlobo>)>,
) {
    let dt = time_real.delta_secs().max(0.0);
    let n = estado.globos.len();
    let modo_multi = n > 1;
    let vis_raiz = if estado.ocultar_toda_ui {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    // Animação suave de entrada/saída da coluna lateral direita (slide-in da direita).
    if modo_multi && !estado.ocultar_toda_ui {
        *progresso_painel = (*progresso_painel + dt / 0.26).min(1.0);
    } else {
        *progresso_painel = (*progresso_painel - dt / 0.20).max(0.0);
    }
    let ease_painel = 1.0 - (1.0 - *progresso_painel).powi(3);

    let confirmadas_g0_len = super::placar_tv::bolas_confirmadas_na_caixa(estado.globo_principal()).len();
    if let Ok((mut vis, mut node)) = q_raiz.single_mut() {
        if *vis != vis_raiz {
            *vis = vis_raiz;
        }
        // Em 1 globo, a pílula compacta fica colada (~7 px) acima do placar clássico (`bottom: 18 + 90 = 108 px`).
        let bottom_1_globo = if !placar.visivel {
            18.0
        } else if confirmadas_g0_len >= TOTAL_SLOTS {
            153.0
        } else {
            115.0
        };
        let novo_bottom = Val::Px(if modo_multi { 14.0 } else { bottom_1_globo });
        if node.bottom != novo_bottom {
            node.bottom = novo_bottom;
        }
    }
    let disp_multi = if modo_multi { Display::Flex } else { Display::None };
    for mut node in &mut q_somente_multi {
        if node.display != disp_multi {
            node.display = disp_multi;
        }
    }
    if let Ok((mut vis, mut node)) = q_faixa.single_mut() {
        let exibir_coluna = !estado.ocultar_toda_ui && (modo_multi || *progresso_painel > 0.01);
        let novo_disp = if exibir_coluna { Display::Flex } else { Display::None };
        let novo_right = Val::Px(16.0 - (1.0 - ease_painel) * 64.0);
        let nova_vis = if exibir_coluna { Visibility::Inherited } else { Visibility::Hidden };
        if node.display != novo_disp {
            node.display = novo_disp;
        }
        if exibir_coluna && node.right != novo_right {
            node.right = novo_right;
        }
        if *vis != nova_vis {
            *vis = nova_vis;
        }
    }

    if estado.ocultar_toda_ui || !modo_multi {
        return;
    }

    if let Ok(mut txt) = q_qtd.single_mut() {
        **txt = format!("{n} / {MAX_GLOBOS}");
    }

    // Usa apenas bolas já confirmadas na caixa coletora para a lista final e auditoria ao vivo.
    let confirmadas: Vec<Vec<usize>> = estado
        .globos
        .iter()
        .map(|g| super::placar_tv::bolas_confirmadas_na_caixa(&g.globo))
        .collect();
    let resumo = estado.auditoria.resumir(&confirmadas);
    let total_bolas: usize = estado.globos.iter().map(|g| g.globo.scene.balls.len()).sum();

    if let Ok(mut txt) = q_resumo.single_mut() {
        **txt = if resumo.total_sorteadas_ativas == 0 && resumo.sorteios_concluidos == 0 {
            format!("{total_bolas} bolas · aguardando início")
        } else {
            format!(
                "{total_bolas} bolas · Únicas: {}/{} ({:.0}%) · Universo: {}/60 · Jogos iguais: {} ({} concl.)",
                resumo.distintas_ativas,
                resumo.total_sorteadas_ativas,
                resumo.divergencia_pct,
                resumo.cobertura_universo,
                resumo.pares_identicos,
                resumo.sorteios_concluidos,
            )
        };
    }

    for (card, mut node, mut vis) in &mut q_cards {
        let ativo = card.indice < n;
        node.display = if ativo { Display::Flex } else { Display::None };
        *vis = if ativo { Visibility::Inherited } else { Visibility::Hidden };
    }

    for (btn, mut bg) in &mut q_btn_bg {
        let Some(inst) = estado.globos.get(btn.indice) else {
            continue;
        };
        bg.0 = match inst.globo.estado() {
            None | Some(FaseSorteio::Loading) => BTN_ACAO,
            Some(FaseSorteio::Finished) => BTN_CONCLUIDO,
            Some(_) => BTN_ATIVO,
        };
    }

    for (bt, mut txt) in &mut q_btn_txt {
        let Some(inst) = estado.globos.get(bt.indice) else {
            continue;
        };
        let acao_lbl = match inst.globo.estado() {
            None | Some(FaseSorteio::Loading) => "Iniciar",
            Some(FaseSorteio::Finished) => "Novo",
            Some(_) => "Ativo",
        };
        **txt = format!("G{} [{}] · {acao_lbl}", bt.indice + 1, bt.indice + 1);
    }

    for (st, mut txt) in &mut q_status {
        let Some(inst) = estado.globos.get(st.indice) else {
            continue;
        };
        let qtd_ok = confirmadas.get(st.indice).map_or(0, Vec::len);
        let em_exibicao = placar.animacoes[st.indice]
            .numero_destaque
            .filter(|_| placar.animacoes[st.indice].progresso_destaque > 0.15);
        **txt = if let Some(num) = em_exibicao {
            format!("Exibindo {num:02} · {qtd_ok}/6")
        } else {
            let fase = match inst.globo.estado() {
                None | Some(FaseSorteio::Loading) => "Pronto",
                Some(FaseSorteio::Finished) => "Fim",
                Some(_) => "Rodando",
            };
            format!("{fase} · {qtd_ok}/6 · s{}", inst.semente)
        };
    }
}

/// Atualiza o quadrado animado de destaque (primeiro à esquerda) e as 6 esferas 2D HD coloridas
/// (pós-caixa coletora com pop-in suave) dos cards laterais `G1..G7`.
#[allow(clippy::type_complexity)]
pub(super) fn atualizar_bolas_e_destaques_multi_globo(
    estado: Res<super::EstadoSorteio>,
    mut placar: ResMut<super::placar_tv::EstadoPlacarTv>,
    mut imagens: ResMut<Assets<Image>>,
    mut q_destaques: Query<
        (&DestaqueGloboUi, &mut Node, &mut BackgroundColor, &mut BorderColor),
        (Without<SeparadorDestaqueGlobo>, Without<ImagemDestaqueGlobo>, Without<ImagemSlotMultiGlobo>),
    >,
    mut q_separadores: Query<
        (&SeparadorDestaqueGlobo, &mut Node, &mut BackgroundColor),
        (Without<DestaqueGloboUi>, Without<ImagemDestaqueGlobo>, Without<ImagemSlotMultiGlobo>),
    >,
    mut q_img_destaque: Query<
        (&ImagemDestaqueGlobo, &mut ImageNode, &mut Node),
        (Without<DestaqueGloboUi>, Without<SeparadorDestaqueGlobo>, Without<ImagemSlotMultiGlobo>),
    >,
    mut q_slots: Query<
        (&ImagemSlotMultiGlobo, &mut ImageNode, &mut Node),
        (Without<DestaqueGloboUi>, Without<SeparadorDestaqueGlobo>, Without<ImagemDestaqueGlobo>),
    >,
) {
    let n = estado.globos.len();
    if estado.ocultar_toda_ui || n <= 1 {
        return;
    }

    let confirmadas: Vec<Vec<usize>> = estado
        .globos
        .iter()
        .map(|g| super::placar_tv::bolas_confirmadas_na_caixa(&g.globo))
        .collect();

    // Quadrado animado de destaque (primeiro à esquerda, antes das 6 esferas)
    for (dest, mut node, mut bg, mut borda) in &mut q_destaques {
        let ativo = dest.indice < n;
        let f = if ativo { placar.animacoes[dest.indice].fator_destaque() } else { 0.0 };
        if f <= 0.005 {
            node.display = Display::None;
            node.width = Val::Px(0.0);
            node.margin = UiRect::right(Val::Px(0.0));
        } else {
            node.display = Display::Flex;
            node.width = Val::Px(46.0 * f);
            node.height = Val::Px(46.0);
            node.margin = UiRect::right(Val::Px(0.0));
            bg.0 = Color::srgba(0.08, 0.17, 0.32, 0.94 * f);
            *borda = BorderColor::all(Color::srgba(0.96, 0.80, 0.44, 0.92 * f));
        }
    }

    // Traço vertical dourado separando suavemente o quadrado de destaque das 6 esferas finais
    for (sep, mut node, mut bg) in &mut q_separadores {
        let ativo = sep.indice < n;
        let f = if ativo { placar.animacoes[sep.indice].fator_destaque() } else { 0.0 };
        if f <= 0.005 {
            node.display = Display::None;
            node.margin = UiRect::axes(Val::Px(0.0), Val::Px(0.0));
        } else {
            node.display = Display::Flex;
            node.height = Val::Px(36.0 * f);
            node.margin = UiRect::axes(Val::Px(8.0 * f), Val::Px(0.0));
            bg.0 = Color::srgba(0.92, 0.78, 0.48, 0.44 * f);
        }
    }

    for (img_d, mut img, mut node) in &mut q_img_destaque {
        let ativo = img_d.indice < n;
        let f = if ativo { placar.animacoes[img_d.indice].fator_destaque() } else { 0.0 };
        if f > 0.005
            && let Some(num) = placar.animacoes[img_d.indice].numero_destaque
            && let Some(inst) = estado.globos.get(img_d.indice)
        {
            let cor = inst.globo.config.cor_da_bola(num);
            img.image = placar.obter_ou_criar_sprite(num, cor, &mut imagens);
            let tam = (40.0 * f).clamp(0.0, 42.0);
            node.width = Val::Px(tam);
            node.height = Val::Px(tam);
        } else {
            node.width = Val::Px(0.0);
            node.height = Val::Px(0.0);
        }
    }

    // 6 esferas 2D HD coloridas + animação pop-in suave ao cair na caixa (sem borda extra na última)
    for (sl, mut img, mut node) in &mut q_slots {
        if sl.globo >= n {
            continue;
        }
        if let Some(&num) = confirmadas.get(sl.globo).and_then(|v| v.get(sl.slot))
            && let Some(inst) = estado.globos.get(sl.globo)
        {
            let cor = inst.globo.config.cor_da_bola(num);
            img.image = placar.obter_ou_criar_sprite(num, cor, &mut imagens);
            let tam = (32.0 * placar.animacoes[sl.globo].escala_slot(sl.slot)).clamp(8.0, 34.0);
            node.width = Val::Px(tam);
            node.height = Val::Px(tam);
        } else {
            img.image = placar.slot_vazio(sl.slot);
            node.width = Val::Px(32.0);
            node.height = Val::Px(32.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Até 7 globos na linha reta de sempre (padrão): 1,02 m entre centros, sem giro. Com 1 ou 2
    /// globos, anel e arco também ficam na linha.
    #[test]
    fn linha_ate_7_globos() {
        let linha = Arranjo::default();
        assert_eq!(linha.forma, FormaArranjo::Linha);
        assert_eq!(poses_dos_globos(1, &linha), vec![Transform::IDENTITY]);
        let p7 = poses_dos_globos(7, &linha);
        assert_eq!(p7.len(), 7);
        for (i, pose) in p7.iter().enumerate() {
            assert!((pose.translation - Vec3::new((i as f32 - 3.0) * ESPACAMENTO_GLOBOS_M, 0.0, 0.0)).length() < 1e-5);
            assert_eq!(pose.rotation, Quat::IDENTITY);
        }
        assert!((menor_vao_entre_mesas(&p7) - FOLGA_ENTRE_MESAS_M).abs() < 1e-4);
        assert_eq!(poses_dos_globos(MAX_GLOBOS + 3, &linha).len(), MAX_GLOBOS);
        for forma in [FormaArranjo::Anel, FormaArranjo::Arco] {
            assert_eq!(poses_dos_globos(2, &Arranjo::da_forma(forma)), poses_dos_globos(2, &linha));
        }
    }

    /// O enquadramento da linha (F4) põe as mesas inteiras de 3 a 7 globos na parte útil da tela
    /// (fora da coluna de placares e das barras), com a câmera dentro da parede de hoje (5,65 m).
    /// Com 1 e 2 globos o enquadramento é mais fechado de propósito, no globo.
    #[test]
    fn enquadramento_da_linha_mostra_todos_os_globos() {
        let linha = Arranjo::default();
        for n in 3..=MAX_GLOBOS {
            let vista = enquadramento_camera_para_globos(n);
            let camera = posicao_da_orbita(vista);
            assert!(camera.x.hypot(camera.z) <= 5.65, "{n} globos: câmera a {camera:?}, fora da parede");
            assert!(
                mesas_no_quadro(&poses_dos_globos(n, &linha), vista, fov_vertical_para_globos(n, &linha)),
                "{n} globos: alguma mesa sai da parte útil da tela"
            );
        }
        // A vista 3/4 (F1) também mostra todos, de 2 a 7, em diagonal (não cai na vista de frente).
        for n in 2..=MAX_GLOBOS {
            let vista = enquadramento_3_4_para_globos(n, &linha);
            assert!(vista.1 < -0.3, "{n} globos: a vista 3/4 caiu na de frente ({vista:?})");
            assert!(posicao_da_orbita(vista).xz().length() <= 5.65);
            assert!(mesas_no_quadro(&poses_dos_globos(n, &linha), vista, fov_vertical_para_globos(n, &linha)), "{n} globos: 3/4 corta mesa");
        }
        // Discrimina: o enquadramento de 6 não mostra os 7.
        assert!(!mesas_no_quadro(&poses_dos_globos(7, &linha), enquadramento_camera_para_globos(6), 58.0));
    }

    /// A pose leva o ponto da física (coordenadas do globo) ao mundo com posição e giro: a frente
    /// (+Z) de um globo do anel aponta para fora, e a do arco aponta para o centro.
    #[test]
    fn pose_leva_ponto_local_ao_mundo() {
        let anel = poses_dos_globos(MAX_GLOBOS, &Arranjo::da_forma(FormaArranjo::Anel));
        let arco = poses_dos_globos(MAX_GLOBOS, &Arranjo::da_forma(FormaArranjo::Arco));
        for pose in &anel {
            let frente = pose.transform_point(Vec3::Z) - pose.translation;
            let para_fora = Vec3::new(pose.translation.x, 0.0, pose.translation.z).normalize();
            assert!(frente.dot(para_fora) > 0.999, "anel: frente {frente:?} x fora {para_fora:?}");
        }
        for pose in &arco {
            let frente = pose.transform_point(Vec3::Z) - pose.translation;
            let para_o_centro = -Vec3::new(pose.translation.x, 0.0, pose.translation.z).normalize();
            assert!(frente.dot(para_o_centro) > 0.999, "arco: frente {frente:?} x centro {para_o_centro:?}");
        }
        // A altura e as distâncias não mudam com a pose: a bola a 1 m da origem do globo continua a 1 m.
        let p = anel[3].transform_point(Vec3::new(0.3, 1.1, -0.2));
        assert!((p.y - 1.1).abs() < 1e-5);
        assert!((p.distance(anel[3].translation) - Vec3::new(0.3, 1.1, -0.2).length()).abs() < 1e-5);
    }

    /// No anel e no arco (`--arranjo`), as mesas de 3 a 7 globos não se encostam, e o raio do anel é
    /// o menor que deixa a folga (com 2 cm a menos, alguma mesa fica perto demais).
    #[test]
    fn mesas_do_arranjo_nao_se_encostam() {
        for n in MIN_GLOBOS_ARRANJO..=MAX_GLOBOS {
            let anel = Arranjo::da_forma(FormaArranjo::Anel);
            let poses = poses_dos_globos(n, &anel);
            assert_eq!(poses.len(), n);
            assert!(menor_vao_entre_mesas(&poses) >= FOLGA_ENTRE_MESAS_M - 1e-3, "anel de {n}");
            let apertado = Arranjo { raio_m: Some(raio_minimo_anel(n) - 0.02), ..anel };
            assert!(menor_vao_entre_mesas(&poses_dos_globos(n, &apertado)) < FOLGA_ENTRE_MESAS_M, "anel de {n} apertado");

            let poses = poses_dos_globos(n, &Arranjo::da_forma(FormaArranjo::Arco));
            assert!(menor_vao_entre_mesas(&poses) >= FOLGA_ENTRE_MESAS_M - 1e-3, "arco de {n}");
        }
        // O arco com o máximo de globos cabe na abertura máxima.
        assert!((MAX_GLOBOS as f32 - 1.0) * passo_minimo_arco(raio_do_arco()) <= ABERTURA_MAXIMA_ARCO_RAD + 1e-4);
    }

    /// No anel e no arco, de 3 a 7 globos inteiros no quadro, fora da coluna de placares, nos 72
    /// pontos do caminho da câmera; e a conta discrimina: com a câmera 1 m mais perto, alguém sai.
    #[test]
    fn todos_os_globos_no_quadro_no_caminho_da_camera() {
        for forma in [FormaArranjo::Anel, FormaArranjo::Arco] {
            let arranjo = Arranjo::da_forma(forma);
            for n in MIN_GLOBOS_ARRANJO..=MAX_GLOBOS {
                let geo = geometria_do_arranjo(&arranjo, n);
                assert!(geo.camera_raio < 15.0, "{forma:?} {n}: nenhuma distância de câmera serve");
                assert!(
                    caminho_mantem_todos_no_quadro(&arranjo, &geo.poses, geo.centro, geo.camera_raio),
                    "{forma:?} {n}: algum globo sai do quadro"
                );
                assert!(
                    !caminho_mantem_todos_no_quadro(&arranjo, &geo.poses, geo.centro, geo.camera_raio - 1.0),
                    "{forma:?} {n}: o teste não discrimina"
                );
            }
        }
    }

    /// Medidas de cada arranjo para a decisão do mantenedor e para o estúdio (TASK-RF-059):
    /// `cargo test medidas_dos_arranjos -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn medidas_dos_arranjos() {
        println!("| arranjo | globos | raio (m) | borda externa (m) | câmera: raio (m) | câmera: altura (m) | raio livre p/ a câmera (m) |");
        println!("|---|---|---|---|---|---|---|");
        let arcos_abertos = [5.0, 6.5].map(|r| (Arranjo { raio_m: Some(r), ..Arranjo::da_forma(FormaArranjo::Arco) }, MAX_GLOBOS));
        let padroes = [FormaArranjo::Anel, FormaArranjo::Arco]
            .into_iter()
            .flat_map(|forma| (MIN_GLOBOS_ARRANJO..=MAX_GLOBOS).map(move |n| (Arranjo::da_forma(forma), n)));
        for (arranjo, n) in padroes.chain(arcos_abertos) {
            let forma = arranjo.forma;
            {
                let geo = geometria_do_arranjo(&arranjo, n);
                let borda = geo
                    .poses
                    .iter()
                    .flat_map(contorno_da_mesa)
                    .map(|p| p.length())
                    .fold(0.0_f32, f32::max);
                let raio_livre = (0..AMOSTRAS_DO_CAMINHO)
                    .map(|k| {
                        let fase = std::f32::consts::TAU * k as f32 / AMOSTRAS_DO_CAMINHO as f32;
                        let p = posicao_da_orbita(vista_no_caminho(&arranjo, geo.centro, geo.camera_raio, fase));
                        p.x.hypot(p.z)
                    })
                    .fold(0.0_f32, f32::max);
                println!(
                    "| {forma:?} | {n} | {:.2} | {borda:.2} | {:.2} | {:.2} | {raio_livre:.2} |",
                    geo.raio, geo.camera_raio, arranjo.camera_altura_m
                );
            }
        }
    }

    /// Palco de tamanho fixo (TASK-RF-054), plano e no nível do chão (TASK-RF-059): a área de cima de
    /// `estudio_tv.glb` apoia 7 mesas lado a lado, sem degrau (no máximo 5 mm de altura), e o piso da
    /// sala tem o topo em Y = 0, rente à base das mesas.
    #[test]
    fn palco_do_estudio_comporta_7_mesas() {
        const MESAS: usize = 7;
        const MEIA_LARGURA_MESA_M: f32 = 0.405;
        let glb = std::fs::read("assets/sorteio/estudio_tv.glb").expect("estudio_tv.glb");
        let tamanho_json = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value = serde_json::from_slice(&glb[20..20 + tamanho_json]).unwrap();
        // Caixa da malha do nó no mundo (os nós do estúdio só têm translação).
        let caixa = |nome: &str| -> (Vec3, Vec3) {
            let no = gltf["nodes"].as_array().unwrap().iter().find(|n| n["name"] == nome).unwrap_or_else(|| panic!("{nome}"));
            let malha = &gltf["meshes"][no["mesh"].as_u64().unwrap() as usize];
            let posicoes = &gltf["accessors"][malha["primitives"][0]["attributes"]["POSITION"].as_u64().unwrap() as usize];
            let v = |chave: &str, i: usize| posicoes[chave][i].as_f64().unwrap() as f32 + no["translation"][i].as_f64().unwrap_or(0.0) as f32;
            (Vec3::new(v("min", 0), v("min", 1), v("min", 2)), Vec3::new(v("max", 0), v("max", 1), v("max", 2)))
        };
        let (min, max) = caixa("podio_superior");
        let borda_das_mesas = (MESAS as f32 - 1.0) * 0.5 * ESPACAMENTO_GLOBOS_M + MEIA_LARGURA_MESA_M;
        assert!(max.x >= borda_das_mesas + 0.2 && -min.x >= borda_das_mesas + 0.2, "palco de {:.2} a {:.2} m não apoia {MESAS} mesas (borda {borda_das_mesas:.2} m)", min.x, max.x);
        for nome in ["podio_superior", "podio_base", "podio_led_quente", "podio_base_led_ciano"] {
            let (min, max) = caixa(nome);
            assert!(min.y >= 0.0 && max.y <= 0.005, "{nome} de Y {:.3} a {:.3} m: o palco precisa ser plano, rente ao chão", min.y, max.y);
        }
        let (_, piso) = caixa("piso_estudio");
        assert!(piso.y.abs() < 1e-3, "topo do piso em Y = {:.3} m, e não rente à base das mesas", piso.y);
    }

    #[test]
    fn auditoria_aleatoriedade_mede_divergencia_e_jogos_identicos() {
        let mut aud = AuditoriaAleatoriedade::default();
        let ativos = vec![
            vec![4, 12, 23, 31, 45, 58],
            vec![2, 12, 19, 38, 44, 60],
        ];
        aud.registrar_jogo_concluido(ativos[0].clone());
        aud.registrar_jogo_concluido(ativos[1].clone());

        let r = aud.resumir(&ativos);
        assert_eq!(r.total_sorteadas_ativas, 12);
        assert_eq!(r.distintas_ativas, 11);
        assert_eq!(r.pares_identicos, 0);
        assert_eq!(r.sorteios_concluidos, 2);
        assert_eq!(r.cobertura_universo, 11);
        assert!(r.divergencia_pct > 90.0 && r.divergencia_pct < 92.0);

        // Registrar um jogo idêntico em ordem diferente deve contar 1 par idêntico.
        aud.registrar_jogo_concluido(vec![58, 45, 31, 23, 12, 4]);
        let r2 = aud.resumir(&ativos);
        assert_eq!(r2.pares_identicos, 1);
    }
}
