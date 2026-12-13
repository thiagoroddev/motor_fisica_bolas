//! Laboratório do E2 · F3a (TASK-SPIKE-006): candidato Bevy web.
//!
//! Desenha a cena de referência da F2 (`web/cena/`) e só desenha: a física vem pronta do Worker da
//! F1, quadro a quadro, por `definir_quadro`. A página (`web/bevy/principal.js`) escolhe o `.wasm`
//! (WebGPU ou WebGL2), busca o `cena.json` e o `.hdr`, chama `iniciar` e mede.
//!
//! Exportações para a página:
//! - `iniciar(cena_json, bola_json, hdr, opcoes_json)`: monta o app e começa o laço (não bloqueia no navegador)
//! - `definir_quadro(Float64Array)`: o quadro de estado v1 do instante que deve aparecer na tela
//! - `definir_camera(indice)`: a câmera do `cena.json` (0 plano aberto, 1 close na catraca, 2 frontal)
//! - `caminho()`: "webgpu" ou "webgl2", conforme a compilação
//!
//! Quando a cena está carregada e o primeiro quadro foi desenhado, chama `window.e2_pronto(info)`.

mod bola;
mod hdr;
mod minimo;

use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};

use bevy::{
    asset::AssetMetaCheck,
    camera::Hdr,
    gltf::GltfAssetLabel,
    light::{NotShadowCaster, RectLight},
    post_process::bloom::{Bloom, BloomPrefilter},
    prelude::*,
    render::view::Tonemapping,
    window::WindowResolution,
};
use serde_json::Value;
use wasm_bindgen::prelude::*;

/// Diagnóstico para a página (`diagnostico()`): o que o app viu da cena.
static DIAGNOSTICO: Mutex<String> = Mutex::new(String::new());

#[wasm_bindgen]
pub fn diagnostico() -> String {
    DIAGNOSTICO.lock().unwrap().clone()
}

/// Quadro de estado v1 mais recente entregue pela página.
static QUADRO: Mutex<Vec<f64>> = Mutex::new(Vec::new());
/// Câmera pedida pela página.
static CAMERA: AtomicU32 = AtomicU32::new(0);

/// Primeiro índice das bolas no quadro v1; 7 valores por bola.
const QUADRO_BOLAS: usize = 14;
const BOLAS: usize = 60;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = e2_pronto)]
    fn e2_pronto(info: &str);
}

#[wasm_bindgen]
pub fn caminho() -> String {
    if cfg!(feature = "webgl2") { "webgl2" } else { "webgpu" }.into()
}

#[wasm_bindgen]
pub fn definir_quadro(quadro: &[f64]) {
    let mut q = QUADRO.lock().unwrap();
    q.clear();
    q.extend_from_slice(quadro);
}

#[wasm_bindgen]
pub fn definir_camera(indice: u32) {
    CAMERA.store(indice, Ordering::Relaxed);
}

/// Opções da página (parâmetros da URL).
#[derive(serde::Deserialize, Default, Clone, Copy)]
#[serde(default)]
struct Opcoes {
    /// Luzes de show e neblina volumétrica (só o Bevy tem): fora das medidas, só para a captura de beleza.
    show: bool,
    /// As bolas 00 e 1 a 100 de frente, sem estúdio, para comparar com `oraculo_folha.png`.
    oraculo: bool,
    /// Diagnóstico do celular: não carrega o `estudio.glb`; ficam o globo, a mesa e as luzes.
    sem_estudio: bool,
    /// Perfil mínimo, o padrão do celular (F4): só a geometria, os materiais e a luz base, com as regras
    /// e os números de `web/comum/minimo.js` (ver `minimo.rs`).
    minimo: bool,
    numeros_minimo: minimo::NumerosMinimo,
}

#[derive(Resource)]
struct Cena(Value);

#[derive(Resource, Clone, Copy)]
struct Config(Opcoes);

#[wasm_bindgen]
pub fn iniciar(cena_json: String, bola_json: String, hdr_bytes: Vec<u8>, opcoes_json: String) {
    let cena: Value = serde_json::from_str(&cena_json).expect("cena.json invalido");
    let bola: Value = serde_json::from_str(&bola_json).expect("bola.json invalido");
    let opcoes: Opcoes = serde_json::from_str(&opcoes_json).unwrap_or_default();
    let ibl = hdr::ler_hdr(&hdr_bytes).expect(".hdr invalido");

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                // A página fica em web/bevy/; os caminhos dos assets são relativos a web/.
                file_path: "..".into(),
                meta_check: AssetMetaCheck::Never,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    canvas: Some("#tela".into()),
                    fit_canvas_to_parent: true,
                    resolution: WindowResolution::default(),
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins(bola::PluginBola(bola))
    .insert_resource(Cena(cena))
    .insert_resource(Config(opcoes))
    .insert_resource(Ibl(Some(ibl)))
    .insert_resource(Prontidao::default())
    .add_systems(Startup, montar)
    .add_systems(Update, (aplicar_tema, ligar_pecas, aplicar_quadro, trocar_camera, avisar_pronto, diagnosticar).chain());
    app.run();
}

#[derive(Resource)]
struct Ibl(Option<(usize, usize, Vec<[f32; 3]>)>);

#[derive(Component)]
struct CameraPrincipal;

#[derive(Component)]
struct Bola(usize);

// ---------------------------------------------------------------------------------------------
// Leitura do cena.json
// ---------------------------------------------------------------------------------------------

fn num(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn vec3_de(v: &Value) -> Vec3 {
    Vec3::new(num(&v[0]), num(&v[1]), num(&v[2]))
}

fn quat_de(v: &Value) -> Quat {
    Quat::from_xyzw(num(&v[0]), num(&v[1]), num(&v[2]), num(&v[3]))
}

fn transform_de(v: &Value) -> Transform {
    Transform::from_translation(vec3_de(&v["posicao"])).with_rotation(quat_de(&v["rotacao_xyzw"]))
}

fn cor_linear(v: &Value) -> Color {
    Color::linear_rgb(num(&v[0]), num(&v[1]), num(&v[2]))
}

// ---------------------------------------------------------------------------------------------
// Montagem
// ---------------------------------------------------------------------------------------------

fn montar(
    mut commands: Commands,
    cena: Res<Cena>,
    config: Res<Config>,
    asset_server: Res<AssetServer>,
    mut imagens: ResMut<Assets<Image>>,
    mut ibl: ResMut<Ibl>,
    mut ambiente: ResMut<GlobalAmbientLight>,
    mut fundo: ResMut<ClearColor>,
    recursos_bola: Res<bola::RecursosBola>,
) {
    let c = &cena.0;
    if config.0.oraculo {
        bola::montar_oraculo(&mut commands, &recursos_bola, &mut fundo);
        return;
    }

    for modelo in c["modelos"]["universal"].as_array().into_iter().flatten() {
        let nome = modelo.as_str().unwrap_or_default();
        if config.0.sem_estudio && nome.contains("estudio") {
            continue;
        }
        let caminho = format!("cena/{nome}");
        commands.spawn((
            WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(caminho))),
            Transform::IDENTITY,
        ));
    }

    // Fundo e luz ambiente do tema escuro do app (src/sorteio/graficos_ui.rs, aplicar_config_grafica).
    // Lacuna do cena.json v1: os dois não estão no contrato; a F4 decide se entram num v2.
    fundo.0 = Color::srgb(0.015, 0.022, 0.042);
    ambiente.color = Color::srgb(0.55, 0.70, 0.95);
    ambiente.brightness = 14.0;

    // Mínimo: a luz base é a ambiente vezes o ganho do minimo.js mais uma direcional na direção do key,
    // sem sombra, com a iluminância que o key entrega no centro do globo vezes o brilho. Nenhuma luz do
    // cena.json, nenhum IBL.
    let minimo = config.0.minimo;
    let n = config.0.numeros_minimo;
    if minimo {
        ambiente.brightness = 14.0 * n.ganho_ambiente;
        if let Some(key) = c["luzes"].as_array().into_iter().flatten().find(|l| l["nome"] == "key") {
            let direcao = vec3_de(&key["direcao"]).normalize_or(Vec3::NEG_Y);
            let cima = if direcao.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
            commands.spawn((
                DirectionalLight {
                    color: cor_linear(&key["cor"]["linear"]),
                    illuminance: num(&key["intensidade"]["candela"]) / vec3_de(&key["posicao"]).length_squared() * n.brilho,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::default().looking_to(direcao, cima),
            ));
        }
    }

    let show = config.0.show && !minimo;
    for luz in c["luzes"].as_array().into_iter().flatten().filter(|_| !minimo) {
        let papel = luz["papel"].as_str().unwrap_or_default();
        if papel == "show" && !show {
            continue;
        }
        let cor = cor_linear(&luz["cor"]["linear"]);
        let lumens = num(&luz["intensidade"]["lumens"]);
        let alcance = num(&luz["alcance_m"]);
        let sombra = luz["sombra"].as_bool().unwrap_or(false);
        let t = transform_de(luz);
        match luz["tipo"].as_str().unwrap_or_default() {
            "spot" => {
                let mut e = commands.spawn((
                    SpotLight {
                        color: cor,
                        intensity: lumens,
                        range: alcance,
                        radius: num(&luz["raio_fonte_m"]),
                        shadow_maps_enabled: sombra,
                        inner_angle: num(&luz["angulo_interno_rad"]),
                        outer_angle: num(&luz["angulo_externo_rad"]),
                        ..default()
                    },
                    t,
                ));
                if papel == "show" && !cfg!(feature = "webgl2") {
                    e.insert(bevy::light::VolumetricLight);
                }
            }
            "ponto" => {
                commands.spawn((
                    PointLight {
                        color: cor,
                        intensity: lumens,
                        range: alcance,
                        radius: num(&luz["raio_fonte_m"]),
                        shadow_maps_enabled: sombra,
                        ..default()
                    },
                    t,
                ));
            }
            "area_retangular" => {
                commands.spawn((
                    RectLight {
                        color: cor,
                        intensity: lumens,
                        range: alcance,
                        width: num(&luz["largura_m"]),
                        height: num(&luz["altura_m"]),
                    },
                    t,
                ));
            }
            outro => warn!("tipo de luz desconhecido: {outro}"),
        }
    }

    if show && !cfg!(feature = "webgl2") {
        let n = &c["neblina"];
        commands.spawn((
            bevy::light::FogVolume {
                fog_color: Color::linear_rgb(num(&n["cor"]["linear"][0]), num(&n["cor"]["linear"][1]), num(&n["cor"]["linear"][2])),
                density_factor: num(&n["densidade"]),
                absorption: num(&n["absorcao"]),
                scattering: num(&n["espalhamento"]),
                scattering_asymmetry: num(&n["assimetria"]),
                light_intensity: num(&n["intensidade_luz"]),
                ..default()
            },
            Transform::from_translation(vec3_de(&n["caixa"]["centro"])).with_scale(vec3_de(&n["caixa"]["tamanho"])),
        ));
    }

    // Câmera: HDR, ACES e bloom (pós essencial do cena.json). MSAA 4x no lugar do SMAA dos efeitos:
    // os três candidatos usam o antisserrilhado padrão da engine.
    let cam = &c["cameras"][CAMERA.load(Ordering::Relaxed) as usize];
    let b = &c["pos"]["essencial"]["bloom"];
    let mut camera = commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: num(&cam["fov_vertical_graus"]).to_radians(),
            near: num(&cam["perto_m"]),
            far: num(&cam["longe_m"]),
            ..default()
        }),
        transform_de(cam),
        Tonemapping::AcesFitted,
        Msaa::Sample4,
        CameraPrincipal,
    ));
    // Mínimo: sem passe HDR nem bloom. Sem o Hdr, o Bevy aplica o ACES no próprio shader dos materiais e
    // desenha direto na tela, como o mínimo do Babylon e do Three.
    if !minimo {
        camera.insert((
            Hdr,
            Bloom {
                intensity: num(&b["intensidade"]),
                low_frequency_boost: num(&b["reforco_baixa_frequencia"]),
                prefilter: BloomPrefilter { threshold: num(&b["limiar"]), threshold_softness: num(&b["suavidade_do_limiar"]) },
                ..default()
            },
        ));
    }

    let (w, h, pixels) = ibl.0.take().expect("ibl");
    let intensidade = num(&c["ambiente"]["intensidade"]);
    if minimo {
        // Sem IBL e sem a média do .hdr: a ambiente acima faz o preenchimento.
    } else if cfg!(feature = "webgl2") {
        // Sem compute shader, o Bevy não gera o mapa de ambiente: o recuo soma a média do .hdr à luz
        // ambiente constante.
        let m = hdr::media(w, h, &pixels);
        let base = ambiente.color.to_linear() * ambiente.brightness;
        let soma = LinearRgba::rgb(base.red + m[0] * intensidade, base.green + m[1] * intensidade, base.blue + m[2] * intensidade);
        let brilho = soma.red.max(soma.green).max(soma.blue).max(1e-6);
        ambiente.color = Color::LinearRgba(LinearRgba::rgb(soma.red / brilho, soma.green / brilho, soma.blue / brilho));
        ambiente.brightness = brilho;
    } else {
        camera.insert(GeneratedEnvironmentMapLight {
            environment_map: imagens.add(hdr::cubemap(w, h, &pixels)),
            intensity: intensidade,
            ..default()
        });
        if show {
            camera.insert(bevy::light::VolumetricFog { ambient_intensity: 0.0, ..default() });
        }
    }

    for k in 0..BOLAS {
        commands.spawn((
            Mesh3d(recursos_bola.malha.clone()),
            MeshMaterial3d(recursos_bola.materiais[k + 1].clone()),
            Transform::from_xyz(0.0, -10.0, 0.0),
            Bola(k),
        ));
    }
}

// ---------------------------------------------------------------------------------------------
// Tema escuro por nome do nó (cena.json → tema)
// ---------------------------------------------------------------------------------------------

/// Papel da malha pela primeira regra que casar (nome do nó ou, se não casar, do pai).
fn papel_do_nome<'a>(regras: &'a [Value], nome: &str) -> Option<&'a str> {
    let lista = |v: &Value| -> Vec<String> {
        v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect()
    };
    for r in regras {
        let papel = r["papel"].as_str()?;
        let casa = lista(&r["igual_a"]).iter().any(|s| nome == s) || lista(&r["comeca_com"]).iter().any(|s| nome.starts_with(s.as_str()));
        if !casa {
            continue;
        }
        // Exceções: "exceto_se_<prefixo>_contem" e "exceto_se_<prefixo>_termina_com".
        let mut excluida = false;
        for (chave, valores) in r.as_object().into_iter().flatten() {
            let Some(resto) = chave.strip_prefix("exceto_se_") else { continue };
            let vs = lista(valores);
            if let Some(prefixo) = resto.strip_suffix("_contem") {
                excluida |= nome.starts_with(prefixo) && vs.iter().any(|s| nome.contains(s.as_str()));
            } else if let Some(prefixo) = resto.strip_suffix("_termina_com") {
                excluida |= nome.starts_with(prefixo) && vs.iter().any(|s| nome.ends_with(s.as_str()));
            }
        }
        if !excluida {
            return Some(papel);
        }
    }
    None
}

fn aplicar_material(m: &mut StandardMaterial, def: &Value) {
    if def.is_null() {
        return;
    }
    if let Some(c) = def["cor_base"]["srgb"].as_array() {
        m.base_color = Color::srgb(num(&c[0]), num(&c[1]), num(&c[2]));
    } else if def["cor_base"]["linear"].is_array() {
        m.base_color = cor_linear(&def["cor_base"]["linear"]);
    }
    if let Some(v) = def["rugosidade"].as_f64() {
        m.perceptual_roughness = v as f32;
    }
    if let Some(v) = def["metalico"].as_f64() {
        m.metallic = v as f32;
    }
    if let Some(v) = def["clearcoat"].as_f64() {
        m.clearcoat = v as f32;
    }
    if let Some(v) = def["clearcoat_rugosidade"].as_f64() {
        m.clearcoat_perceptual_roughness = v as f32;
    }
    if let Some(v) = def["reflectancia_bevy"].as_f64() {
        m.reflectance = v as f32;
    }
    if let Some(e) = def["emissivo_linear"].as_array() {
        m.emissive = LinearRgba::rgb(num(&e[0]), num(&e[1]), num(&e[2]));
    }
}

#[derive(Resource, Default)]
struct Prontidao {
    estudio: bool,
    globo: bool,
    quadro: bool,
    quadros_depois: u32,
    avisado: bool,
}

#[allow(clippy::type_complexity)]
fn aplicar_tema(
    mut commands: Commands,
    cena: Res<Cena>,
    config: Res<Config>,
    mut materiais: ResMut<Assets<StandardMaterial>>,
    malhas: Query<(Entity, Option<&Name>, Option<&ChildOf>, &MeshMaterial3d<StandardMaterial>, Option<&bevy::gltf::GltfMaterialName>), Added<MeshMaterial3d<StandardMaterial>>>,
    nomes: Query<&Name>,
    mut prontidao: ResMut<Prontidao>,
    mut estado_minimo: Local<minimo::EstadoMinimo>,
) {
    let tema = &cena.0["tema"];
    let regras = tema["regras"].as_array().map(Vec::as_slice).unwrap_or_default();
    let minimo = config.0.minimo;
    // A cor do suporte ("estrutura") é a do aro da boca no mínimo: anotada antes de o lote mudar.
    if minimo {
        for (_, _, _, mat, nome_material) in &malhas {
            estado_minimo.anotar_estrutura(&materiais, &mat.0, nome_material.map_or("", |n| n.0.as_str()));
        }
    }
    for (ent, nome, pai, mat, nome_material) in &malhas {
        // Uma cópia do mínimo já tem tudo: o tema não passa de novo por ela.
        if minimo && estado_minimo.eh_copia(&mat.0) {
            continue;
        }
        let papel = nome
            .and_then(|n| papel_do_nome(regras, n.as_str()))
            .or_else(|| pai.and_then(|p| nomes.get(p.parent()).ok()).and_then(|n| papel_do_nome(regras, n.as_str())));
        if papel == Some("piso") {
            prontidao.estudio = true;
        }
        // O acrílico transparente não projeta sombra (o app faz o mesmo em acrilico_sem_sombra).
        if materiais.get(&mat.0).is_some_and(|m| matches!(m.alpha_mode, AlphaMode::Blend)) {
            commands.entity(ent).insert(NotShadowCaster);
        }
        if let Some(p) = papel
            && let Some(mut m) = materiais.get_mut(&mat.0)
        {
            aplicar_material(&mut *m, &tema["materiais"][p]);
        }
        if minimo {
            // Os nomes da peça: o do nó (pai da primitiva, o nome que o Three e o Babylon usam) e o da
            // primitiva.
            let nome_pai = pai.and_then(|p| nomes.get(p.parent()).ok()).map(Name::as_str);
            let nomes_malha: Vec<&str> = nome_pai.into_iter().chain(nome.map(Name::as_str)).collect();
            let def = papel.map_or(&Value::Null, |p| &tema["materiais"][p]);
            let nome_material = nome_material.map_or("", |n| n.0.as_str());
            if let Some(copia) = estado_minimo.aplicar(&mut materiais, &mat.0, def, &nomes_malha, nome_material, &config.0.numeros_minimo) {
                commands.entity(ent).insert(MeshMaterial3d(copia));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Peças móveis e bolas (cena.json → animacao), a partir do quadro de estado v1
// ---------------------------------------------------------------------------------------------

#[derive(Component, Clone, Copy)]
enum Peca {
    Roda,
    Agitador,
    Catraca,
    PinoTrava,
    PistaoCorpo,
    PistaoHaste,
    PistaoMola,
}

#[derive(Component, Clone, Copy)]
struct Original(Transform);

fn ligar_pecas(mut commands: Commands, nos: Query<(Entity, &Name, &Transform), Added<Name>>, mut prontidao: ResMut<Prontidao>) {
    for (ent, nome, t) in &nos {
        let peca = match nome.as_str() {
            "roda_de_pas" => Peca::Roda,
            "agitador" => Peca::Agitador,
            "catraca_rotativa" => Peca::Catraca,
            "pino_trava" => Peca::PinoTrava,
            "pistao_catraca_corpo" => Peca::PistaoCorpo,
            "pistao_catraca_haste" => Peca::PistaoHaste,
            "pistao_catraca_mola" => Peca::PistaoMola,
            _ => continue,
        };
        if matches!(peca, Peca::Roda) {
            prontidao.globo = true;
        }
        commands.entity(ent).insert((peca, Original(*t)));
    }
}

/// Constantes de uma peça do `cena.json` (animacao.pecas[*].constantes), pelo nome do nó.
fn constantes<'a>(cena: &'a Value, no: &str) -> &'a Value {
    let pecas = cena["animacao"]["pecas"].as_array();
    for p in pecas.into_iter().flatten() {
        let casa = match &p["no"] {
            Value::String(s) => s == no,
            Value::Array(a) => a.iter().any(|s| s.as_str() == Some(no)),
            _ => false,
        };
        if casa {
            return &p["constantes"];
        }
    }
    &Value::Null
}

fn aplicar_quadro(
    cena: Res<Cena>,
    mut pecas: Query<(&Peca, &Original, &mut Transform), Without<Bola>>,
    mut bolas: Query<(&Bola, &mut Transform), Without<Peca>>,
    mut prontidao: ResMut<Prontidao>,
) {
    let q = QUADRO.lock().unwrap();
    if q.len() < QUADRO_BOLAS + BOLAS * 7 {
        return;
    }
    prontidao.quadro = true;
    let c = &cena.0;
    let pino = constantes(c, "pino_trava");
    let pistao = constantes(c, "pistao_catraca_corpo");
    let angulo_catraca = q[4] as f32;

    // Pistão (src/sorteio/mod.rs, pose_do_pistao).
    let pivo = vec3_de(&pistao["pivo"]);
    let ancora = vec3_de(&pistao["ancora"]);
    let pino_fechado = vec3_de(&pistao["pino_fechado"]);
    let origem_mola = vec3_de(&pistao["origem_mola"]);
    let repouso_mola = num(&pistao["repouso_mola_m"]);
    let pino_atual = pivo + Quat::from_rotation_x(angulo_catraca) * (pino_fechado - pivo);
    let repouso = pino_fechado - ancora;
    let atual = pino_atual - ancora;
    let eixo = atual.normalize();
    let giro = Quat::from_rotation_arc(repouso.normalize(), eixo);

    for (peca, original, mut t) in &mut pecas {
        let o = original.0;
        match peca {
            Peca::Roda => t.rotation = Quat::from_rotation_z(q[2] as f32),
            Peca::Agitador => t.rotation = Quat::from_rotation_z(q[3] as f32),
            Peca::Catraca => t.rotation = Quat::from_rotation_x(angulo_catraca),
            Peca::PinoTrava => {
                let curso = num(&pino["curso_m"]);
                let frac = (q[6] as f32 / curso).clamp(-1.0, 0.0);
                t.scale.y = num(&pino["escala"]);
                t.translation = vec3_de(&pino["origem"]) + Vec3::Y * (num(&pino["deslocamento_m"]) + frac * curso);
            }
            Peca::PistaoCorpo => t.rotation = giro * o.rotation,
            Peca::PistaoHaste => {
                t.translation = pino_atual;
                t.rotation = giro * o.rotation;
            }
            Peca::PistaoMola => {
                t.translation = ancora + eixo * (origem_mola - ancora).length();
                t.rotation = giro * o.rotation;
                t.scale = Vec3::new(1.0, 1.0 + (atual.length() - repouso.length()) / repouso_mola, 1.0);
            }
        }
    }

    for (bola, mut t) in &mut bolas {
        let b = &q[QUADRO_BOLAS + bola.0 * 7..QUADRO_BOLAS + bola.0 * 7 + 7];
        t.translation = Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32);
        t.rotation = Quat::from_xyzw(b[3] as f32, b[4] as f32, b[5] as f32, b[6] as f32).normalize();
    }
}

fn trocar_camera(cena: Res<Cena>, mut cameras: Query<&mut Transform, With<CameraPrincipal>>, mut atual: Local<Option<u32>>) {
    let pedida = CAMERA.load(Ordering::Relaxed);
    if *atual == Some(pedida) {
        return;
    }
    let cam = &cena.0["cameras"][pedida as usize];
    if cam.is_null() {
        return;
    }
    for mut t in &mut cameras {
        *t = transform_de(cam);
    }
    *atual = Some(pedida);
}

fn avisar_pronto(mut prontidao: ResMut<Prontidao>, config: Res<Config>, oraculo: Query<(), With<bola::BolaOraculo>>) {
    if prontidao.avisado {
        return;
    }
    let pronta = if config.0.oraculo { !oraculo.is_empty() } else { (prontidao.estudio || config.0.sem_estudio) && prontidao.globo && prontidao.quadro };
    if !pronta {
        return;
    }
    // Dois quadros depois: o primeiro com tudo na cena já foi desenhado (os pipelines do navegador
    // compilam no mesmo quadro, sem thread de compilação).
    prontidao.quadros_depois += 1;
    if prontidao.quadros_depois >= 2 {
        prontidao.avisado = true;
        e2_pronto(&format!("{{\"caminho\":\"{}\"}}", caminho()));
    }
}

#[allow(clippy::type_complexity)]
fn diagnosticar(
    prontidao: Res<Prontidao>,
    nomes: Query<&Name>,
    malhas: Query<(Option<&Name>, Option<&ChildOf>), With<MeshMaterial3d<StandardMaterial>>>,
    pecas: Query<&Peca>,
    raizes: Query<(), With<WorldAssetRoot>>,
    mut quadro: Local<u32>,
) {
    *quadro += 1;
    if *quadro % 60 != 1 {
        return;
    }
    let amostra: Vec<String> = malhas
        .iter()
        .take(12)
        .map(|(n, p)| format!("{}<{}", n.map(|n| n.as_str()).unwrap_or("-"), p.and_then(|p| nomes.get(p.parent()).ok()).map(|n| n.as_str()).unwrap_or("-")))
        .collect();
    *DIAGNOSTICO.lock().unwrap() = format!(
        "quadro {} · estudio {} globo {} quadro_fisica {} · raizes {} · nomes {} · malhas std {} · pecas {} · amostra {:?}",
        *quadro, prontidao.estudio, prontidao.globo, prontidao.quadro, raizes.iter().count(), nomes.iter().count(), malhas.iter().count(), pecas.iter().count(), amostra
    );
}
