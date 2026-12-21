//! Modo de benchmark de engines (`--benchmark-engines`, TASK-SPIKE-022, épico E11).
//!
//! O mesmo app do sorteio, com a carga fixa que toda engine do E11 mede igual:
//! - o globo k roda o sorteio de referência k (`referencia::CASOS`), e o digest de cada globo é
//!   conferido com o esperado no fim do sorteio;
//! - as ações são as do contrato (`benchmark/contrato/painel.json`, `acoes`): Espaço mede, R reinicia,
//!   1/2/3 aplicam Mínima, Média e Alta, F1 a F4 trocam a câmera, T o tema e Q/E os globos;
//! - a rodada segue o roteiro do contrato (`medida`: 70 s, uma câmera fixa a cada 10 s) e grava uma
//!   rodada no esquema comum (`benchmark/esquema/registro.schema.json`) pelo `benchmark/registro.mjs`,
//!   o mesmo validador, caminho e índice do servidor das medidas, sem servidor.
//!
//! Grava pelo Medir (Espaço ou o botão) ou pelo `--medir`, que faz a mesma rodada sozinho depois de
//! carregar e aquecer e fecha o app quando o registro responde (como o `--medir` de Godot e Unity e o
//! `-medir` do Unreal). Os campos que o Bevy não informa vão null com o motivo em `ausentes`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use bevy::{
    diagnostic::DiagnosticsStore,
    gltf::Gltf,
    picking::hover::Hovered,
    prelude::*,
    render::{diagnostic::RenderDiagnosticsPlugin, renderer::RenderAdapterInfo},
    window::{Monitor, PrimaryMonitor, PrimaryWindow},
};
use serde_json::{Map, Value, json};

use super::graficos_ui::{self, ConfigGrafica, PresetGrafico};
use super::{EstadoSorteio, FIXED_HZ, MODELO_ESTUDIO, MODELO_GLOBO, OrbitaGlobo, Vista, aplicar_vista, audio_sorteio, placar_tv};
use crate::physics::ambiente::{AmbienteLocal, ModoFisicaAmbiental};
use crate::physics::referencia;

const TAREFA: &str = "TASK-SPIKE-022";
/// Versão do Bevy em `Cargo.toml` (um teste confere).
const VERSAO_BEVY: &str = "0.20.0";
/// As câmeras do roteiro, pelo nome do contrato (`medida.cameras` no `painel.json`), na ordem em que
/// entram: as duas gerais fixas, a catraca e a frontal do globo 1, e a móvel.
pub(super) const ROTEIRO: [(&str, Vista); 5] = [
    ("geral_3_4", Vista::Geral(0)),
    ("globo1_catraca", Vista::Globo(0, 1)),
    ("globo1_frontal", Vista::Globo(0, 0)),
    ("geral_frente", Vista::Geral(1)),
    ("geral_movel", Vista::Geral(2)),
];
const VISTAS: [&str; 5] = [ROTEIRO[0].0, ROTEIRO[1].0, ROTEIRO[2].0, ROTEIRO[3].0, ROTEIRO[4].0];
/// Depois do roteiro, quanto o registro espera os sorteios terminarem para conferir o digest.
const ESPERA_DA_FISICA_S: f64 = 60.0;
/// Subpassos por tick do passo fixo (os do `globo_stresa.json`; um teste confere).
const SUBPASSOS: u32 = 4;
const LIMIAR_16_MS: f64 = 1000.0 / 60.0;
const LIMIAR_33_MS: f64 = 1000.0 / 30.0;
/// `--medir`: quadros desenhados depois de os modelos carregarem antes de a rodada começar sozinha, para
/// os pipelines do primeiro uso compilarem fora da série (o Unreal espera os mesmos 120 quadros).
const AQUECIMENTO_QUADROS: u64 = 120;
/// `--medir`: se os modelos não carregarem até aqui (por exemplo, sem `BEVY_ASSET_ROOT` fora da raiz), o
/// app fecha com erro em vez de esperar para sempre.
const LIMITE_DE_CARGA_S: f64 = 120.0;

static INICIO_DO_PROCESSO: OnceLock<Instant> = OnceLock::new();

/// Marca o início do processo, de onde contam as marcas de carregamento (`carregamento.marcas_ms`).
pub(super) fn marcar_inicio_do_processo() {
    INICIO_DO_PROCESSO.get_or_init(Instant::now);
}

fn ms_desde_o_inicio() -> f64 {
    INICIO_DO_PROCESSO.get().map_or(0.0, |i| i.elapsed().as_secs_f64() * 1e3)
}

/// A cidade do benchmark: nenhuma. O clima é o padrão ISA dos casos sem clima, sem consulta à rede.
pub(super) fn localidade_de_referencia() -> super::localidade::EstadoLocalidadeSorteio {
    use super::localidade::{EstadoLocalidadeSorteio, Localidade, OrigemLeitura};
    let localidade = Localidade {
        pais: "Referência".into(),
        codigo_pais: "--".into(),
        estado: String::new(),
        uf: String::new(),
        cidade: "Sorteio de referência (ISA)".into(),
        lat: 0.0,
        lon: 0.0,
        altitude_m: 0.0,
        municipio: String::new(),
        clima_salvo: None,
    };
    EstadoLocalidadeSorteio::iniciar_reproduzindo(
        localidade,
        AmbienteLocal::default(),
        super::registro::Leitura { origem: OrigemLeitura::Padrao, hora: String::new() },
        ModoFisicaAmbiental::PadraoIsa,
    )
}

/// Põe o modo no app do sorteio: o diagnóstico de render (tempo de GPU por passo), o estado da rodada,
/// as teclas do contrato, o roteiro de câmeras, a medida, a gravação e o cartão na tela.
pub(super) fn instalar(app: &mut App, medir_e_sair: bool) {
    let mut bench = Benchmark::novo();
    bench.medir_e_sair = medir_e_sair;
    app.add_plugins(RenderDiagnosticsPlugin)
        .insert_resource(bench)
        .add_systems(Startup, (marcar_engine_pronta, montar_cartao))
        .add_systems(
            Update,
            (
                teclas_benchmark.run_if(super::sem_texto_em_foco).before(super::teclas),
                medir_ao_abrir.after(marcar_carregamento).before(super::teclas),
                botoes_do_cartao.before(super::teclas),
                roteiro_de_cameras.after(teclas_benchmark).before(super::orbitar_camera),
                marcar_carregamento,
                medir_quadro.after(roteiro_de_cameras),
                gravar_rodada.after(medir_quadro),
                atualizar_cartao.after(gravar_rodada),
            ),
        );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fase {
    Pronta,
    Medindo,
    /// Roteiro terminado; espera os sorteios acabarem para conferir os digests.
    EsperandoFisica,
    /// Monta o registro no próximo quadro.
    Gravando,
    Feita,
}

/// Uma rodada do benchmark e o que ela mediu.
#[derive(Resource)]
pub(super) struct Benchmark {
    contrato: Value,
    roteiro_s: f64,
    troca_s: f64,
    fase: Fase,
    inicio_s: f64,
    fim_do_roteiro_s: f64,
    inicio_iso: String,
    /// Câmera do roteiro em uso (índice em `VISTAS`).
    camera: Option<usize>,
    /// O primeiro intervalo da rodada começa antes do Medir: fica de fora, como na Godot.
    primeiro_quadro_da_rodada: bool,
    quadros_ms: Vec<f64>,
    por_camera: [Vec<f64>; 5],
    passos_por_quadro: Vec<f64>,
    custo_ticks_ms: Vec<f64>,
    cpu_render_ms: Vec<f64>,
    gpu_render_ms: Vec<f64>,
    /// Instante do último lote de diagnósticos de render já lido.
    ultimo_lote: Option<Instant>,
    /// Valores do painel no Medir, para saber se mudaram durante a rodada.
    efeitos_no_inicio: Map<String, Value>,
    marcas: [Option<f64>; 4],
    modelos: Vec<Handle<Gltf>>,
    quadros_desenhados: u64,
    /// O cartão na tela (tecla N).
    cartao_visivel: bool,
    texto: String,
    /// A resposta do `registro.mjs`: gravou ou não, e o texto para o cartão.
    resposta_do_registro: Option<Mutex<mpsc::Receiver<(bool, String)>>>,
    /// `--medir`: começa a rodada sozinho depois do aquecimento e fecha o app quando o registro responde.
    medir_e_sair: bool,
    /// Quadro (em `quadros_desenhados`) em que os modelos terminaram de carregar.
    quadro_carregado: Option<u64>,
}

impl Benchmark {
    fn novo() -> Self {
        let contrato: Value = serde_json::from_str(graficos_ui::CONTRATO_PAINEL).expect("benchmark/contrato/painel.json");
        let roteiro_s = contrato["medida"]["roteiro_s"].as_f64().expect("medida.roteiro_s");
        let troca_s = contrato["medida"]["troca_de_camera_s"].as_f64().expect("medida.troca_de_camera_s");
        let mut marcas = [None; 4];
        // A física de todos os globos já foi montada antes do app (`EstadoSorteio::para_benchmark`).
        marcas[2] = Some(ms_desde_o_inicio());
        Self {
            contrato,
            roteiro_s,
            troca_s,
            fase: Fase::Pronta,
            inicio_s: 0.0,
            fim_do_roteiro_s: 0.0,
            inicio_iso: String::new(),
            camera: None,
            primeiro_quadro_da_rodada: true,
            quadros_ms: Vec::new(),
            por_camera: Default::default(),
            passos_por_quadro: Vec::new(),
            custo_ticks_ms: Vec::new(),
            cpu_render_ms: Vec::new(),
            gpu_render_ms: Vec::new(),
            ultimo_lote: None,
            efeitos_no_inicio: Map::new(),
            marcas,
            modelos: Vec::new(),
            quadros_desenhados: 0,
            cartao_visivel: true,
            texto: String::new(),
            resposta_do_registro: None,
            medir_e_sair: false,
            quadro_carregado: None,
        }
    }

    /// O roteiro está rodando: a câmera é a do roteiro e o preset, o tema e os globos não mudam.
    pub(super) fn medindo(&self) -> bool {
        self.fase == Fase::Medindo
    }

    /// Medindo ou esperando os sorteios: o Medir e a quantidade de globos esperam.
    fn rodada_em_curso(&self) -> bool {
        matches!(self.fase, Fase::Medindo | Fase::EsperandoFisica | Fase::Gravando)
    }

    fn descartar(&mut self) {
        self.fase = Fase::Pronta;
        self.camera = None;
        self.primeiro_quadro_da_rodada = true;
        for v in [&mut self.quadros_ms, &mut self.passos_por_quadro, &mut self.custo_ticks_ms, &mut self.cpu_render_ms, &mut self.gpu_render_ms] {
            v.clear();
        }
        for v in &mut self.por_camera {
            v.clear();
        }
    }
}

// --- Teclas e botões ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Acao {
    Medir,
    Reiniciar,
}

/// Começa a rodada: os globos voltam ao início com os casos de referência e largam juntos no próximo
/// tick (a largada congelada dá o mesmo sorteio da largada automática), sem pausa e sem câmera lenta.
fn comecar(bench: &mut Benchmark, estado: &mut EstadoSorteio, graficos: &ConfigGrafica, tempo_virtual: &mut Time<Virtual>, agora_s: f64) {
    bench.descartar();
    estado.reiniciar_todos_globos();
    estado.pausado = false;
    estado.escala_tempo = 1.0;
    tempo_virtual.set_relative_speed_f64(1.0);
    estado.soltar_todos_agora();
    estado.custo_ticks_ms.clear();
    bench.efeitos_no_inicio = graficos.valores_do_contrato(&bench.contrato);
    bench.inicio_s = agora_s;
    bench.inicio_iso = iso_utc(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()));
    bench.fase = Fase::Medindo;
    bench.texto.clear();
}

/// `--medir`: a rodada começa sozinha uma vez, com a engine pronta, os modelos carregados e
/// `AQUECIMENTO_QUADROS` quadros desenhados depois disso.
fn deve_comecar_sozinho(medir_e_sair: bool, fase: Fase, quadro_carregado: Option<u64>, quadros: u64) -> bool {
    medir_e_sair && fase == Fase::Pronta && quadro_carregado.is_some_and(|q| quadros >= q + AQUECIMENTO_QUADROS)
}

fn medir_ao_abrir(
    time_real: Res<Time<Real>>,
    mut bench: ResMut<Benchmark>,
    mut estado: ResMut<EstadoSorteio>,
    graficos: Res<ConfigGrafica>,
    mut tempo_virtual: ResMut<Time<Virtual>>,
    mut saida: MessageWriter<AppExit>,
) {
    if bench.medir_e_sair && bench.quadro_carregado.is_none() && time_real.elapsed_secs_f64() > LIMITE_DE_CARGA_S {
        eprintln!("benchmark: --medir desistiu: os modelos não carregaram em {LIMITE_DE_CARGA_S:.0} s (fora da raiz do repositório, defina BEVY_ASSET_ROOT)");
        saida.write(AppExit::error());
        bench.medir_e_sair = false;
        return;
    }
    if deve_comecar_sozinho(bench.medir_e_sair, bench.fase, bench.quadro_carregado, bench.quadros_desenhados) {
        println!("benchmark: --medir, rodada começando ({} quadros depois de carregar)", AQUECIMENTO_QUADROS);
        executar(Acao::Medir, &mut bench, &mut estado, &graficos, &mut tempo_virtual, time_real.elapsed_secs_f64());
    }
}

fn executar(acao: Acao, bench: &mut Benchmark, estado: &mut EstadoSorteio, graficos: &ConfigGrafica, tempo_virtual: &mut Time<Virtual>, agora_s: f64) {
    match acao {
        Acao::Medir if !bench.rodada_em_curso() => comecar(bench, estado, graficos, tempo_virtual, agora_s),
        Acao::Medir => {}
        Acao::Reiniciar => {
            bench.descartar();
            bench.texto = "Rodada descartada.".into();
            estado.reiniciar_todos_globos();
        }
    }
}

fn teclas_benchmark(
    keys: Res<ButtonInput<KeyCode>>,
    time_real: Res<Time<Real>>,
    mut bench: ResMut<Benchmark>,
    mut estado: ResMut<EstadoSorteio>,
    mut graficos: ResMut<ConfigGrafica>,
    mut tempo_virtual: ResMut<Time<Virtual>>,
) {
    let agora = time_real.elapsed_secs_f64();
    if keys.just_pressed(KeyCode::KeyN) {
        bench.cartao_visivel = !bench.cartao_visivel;
    }
    if keys.just_pressed(KeyCode::Space) {
        executar(Acao::Medir, &mut bench, &mut estado, &graficos, &mut tempo_virtual, agora);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        executar(Acao::Reiniciar, &mut bench, &mut estado, &graficos, &mut tempo_virtual, agora);
    }
    if !bench.medindo() {
        for (tecla, preset) in [
            (KeyCode::Digit1, PresetGrafico::Minima),
            (KeyCode::Digit2, PresetGrafico::Media),
            (KeyCode::Digit3, PresetGrafico::Alta),
        ] {
            if keys.just_pressed(tecla) {
                graficos.aplicar_preset(preset);
            }
        }
    }
    if !bench.rodada_em_curso() {
        if keys.just_pressed(KeyCode::KeyQ) {
            estado.alterar_quantidade_globos(1);
        }
        if keys.just_pressed(KeyCode::KeyE) {
            estado.alterar_quantidade_globos(-1);
        }
    }
}

#[derive(Component, Clone, Copy)]
struct BotaoDoCartao(Acao);

fn botoes_do_cartao(
    mouse: Res<ButtonInput<MouseButton>>,
    time_real: Res<Time<Real>>,
    mut bench: ResMut<Benchmark>,
    mut estado: ResMut<EstadoSorteio>,
    graficos: Res<ConfigGrafica>,
    mut tempo_virtual: ResMut<Time<Virtual>>,
    mut botoes: Query<(&Hovered, &BotaoDoCartao, &mut BackgroundColor)>,
) {
    let mut clicada = None;
    for (hov, botao, mut fundo) in &mut botoes {
        fundo.0 = if hov.get() { graficos_ui::BOTAO_HOVER } else { graficos_ui::BOTAO_MINI };
        if hov.get() && mouse.just_pressed(MouseButton::Left) && !estado.ocultar_toda_ui {
            clicada = Some(botao.0);
        }
    }
    if let Some(acao) = clicada {
        executar(acao, &mut bench, &mut estado, &graficos, &mut tempo_virtual, time_real.elapsed_secs_f64());
    }
}

// --- Roteiro e medida --------------------------------------------------------------------------

/// Câmera do roteiro no instante `t` da rodada: uma troca a cada `troca_s`, ciclando pelas `n`.
fn camera_no_roteiro(t: f64, troca_s: f64, n: usize) -> usize {
    (t.max(0.0) / troca_s).floor() as usize % n
}

fn roteiro_de_cameras(
    time_real: Res<Time<Real>>,
    mut bench: ResMut<Benchmark>,
    estado: Res<EstadoSorteio>,
    mut orbitas: Query<&mut OrbitaGlobo>,
) {
    if !bench.medindo() {
        return;
    }
    let vista = camera_no_roteiro(time_real.elapsed_secs_f64() - bench.inicio_s, bench.troca_s, VISTAS.len());
    if bench.camera != Some(vista)
        && let Ok(mut orbita) = orbitas.single_mut()
    {
        aplicar_vista(&mut orbita, ROTEIRO[vista].1, &estado);
        bench.camera = Some(vista);
    }
}

fn marcar_engine_pronta(mut bench: ResMut<Benchmark>, asset_server: Res<AssetServer>) {
    bench.marcas[0] = Some(ms_desde_o_inicio());
    // Os mesmos arquivos que a cena carrega: o `AssetServer` não os carrega de novo.
    bench.modelos = vec![asset_server.load(MODELO_GLOBO), asset_server.load(MODELO_ESTUDIO)];
}

fn marcar_carregamento(mut bench: ResMut<Benchmark>, asset_server: Res<AssetServer>) {
    bench.quadros_desenhados += 1;
    if bench.quadros_desenhados == 2 && bench.marcas[3].is_none() {
        bench.marcas[3] = Some(ms_desde_o_inicio());
    }
    if bench.marcas[1].is_none() && !bench.modelos.is_empty() && bench.modelos.iter().all(|h| asset_server.is_loaded_with_dependencies(h)) {
        bench.marcas[1] = Some(ms_desde_o_inicio());
        bench.quadro_carregado = Some(bench.quadros_desenhados);
    }
}

/// Soma, num lote novo de diagnósticos de render, o `campo` (`elapsed_gpu`, `elapsed_cpu`) dos passos
/// (`render/<passo>/<campo>`; no Bevy 0.20 os passos não se aninham). Cada lote é um quadro desenhado
/// e chega com um instante só; passo desligado não entra, porque o valor dele fica no lote antigo.
fn lote_de_render(store: &DiagnosticsStore, depois_de: Option<Instant>) -> Option<(Instant, f64, f64)> {
    let do_passo = |d: &bevy::diagnostic::Diagnostic, campo: &str| {
        let c: Vec<&str> = d.path().components().collect();
        c.len() == 3 && c[0] == "render" && c[2] == campo
    };
    let lote = store
        .iter()
        .filter(|d| do_passo(d, "elapsed_cpu") || do_passo(d, "elapsed_gpu"))
        .filter_map(|d| d.measurement().map(|m| m.time))
        .max()?;
    if depois_de.is_some_and(|t| lote <= t) {
        return None;
    }
    let soma = |campo: &str| {
        store
            .iter()
            .filter(|d| do_passo(d, campo))
            // O histórico, não só a última medida: um passo que roda em mais de uma câmera no mesmo
            // quadro (a da TV da mesa) entra uma vez por câmera, todas com o instante do lote.
            .flat_map(|d| d.measurements().filter(|m| m.time == lote))
            .map(|m| m.value)
            .sum::<f64>()
    };
    Some((lote, soma("elapsed_cpu"), soma("elapsed_gpu")))
}

fn medir_quadro(
    time_real: Res<Time<Real>>,
    mut bench: ResMut<Benchmark>,
    mut estado: ResMut<EstadoSorteio>,
    diagnosticos: Res<DiagnosticsStore>,
) {
    // Os ticks do passo fixo deste quadro (o FixedUpdate roda antes do Update).
    let ticks: Vec<f32> = std::mem::take(&mut estado.custo_ticks_ms);
    let lote = lote_de_render(&diagnosticos, bench.ultimo_lote);
    if let Some((instante, _, _)) = lote {
        bench.ultimo_lote = Some(instante);
    }
    let agora = time_real.elapsed_secs_f64();
    match bench.fase {
        Fase::Medindo => {
            if bench.primeiro_quadro_da_rodada {
                bench.primeiro_quadro_da_rodada = false;
            } else {
                let ms = time_real.delta_secs_f64() * 1e3;
                let camera = bench.camera.unwrap_or(0);
                bench.quadros_ms.push(ms);
                bench.por_camera[camera].push(ms);
                bench.passos_por_quadro.push(ticks.len() as f64);
                bench.custo_ticks_ms.extend(ticks.iter().map(|&x| f64::from(x)));
                if let Some((_, cpu, gpu)) = lote {
                    bench.cpu_render_ms.push(cpu);
                    bench.gpu_render_ms.push(gpu);
                }
            }
            if agora - bench.inicio_s >= bench.roteiro_s {
                bench.fase = Fase::EsperandoFisica;
                bench.fim_do_roteiro_s = agora;
            }
        }
        Fase::EsperandoFisica => {
            let todos = estado.globos.iter().all(|g| g.digest_no_fim.is_some());
            if todos || agora - bench.fim_do_roteiro_s >= ESPERA_DA_FISICA_S {
                bench.fase = Fase::Gravando;
            }
        }
        _ => {}
    }
}

// --- Registro ----------------------------------------------------------------------------------

/// Um globo da rodada, no registro.
struct GloboMedido {
    semente: u64,
    digest: Option<u64>,
    digest_esperado: u64,
    numeros: Vec<usize>,
}

/// O aparelho: o que o sistema e o adaptador informam.
#[derive(Default)]
struct Aparelho {
    modelo: Option<String>,
    so: Option<String>,
    cpu: Option<String>,
    nucleos: Option<usize>,
    ram_gb: Option<f64>,
    gpu: Option<String>,
    driver: Option<String>,
    backend: String,
    tela: Option<[u32; 2]>,
    atualizacao_hz: Option<f64>,
    janela: [u32; 2],
}

/// Tudo o que entra numa rodada; `montar_registro` só formata.
struct Entradas {
    inicio_iso: String,
    renderizador: String,
    aparelho: Aparelho,
    versao_contrato: u64,
    preset: &'static str,
    personalizado: bool,
    mudou_durante_a_rodada: bool,
    efeitos: Map<String, Value>,
    indisponiveis: Map<String, Value>,
    vsync: bool,
    tvs: bool,
    placar: bool,
    som: bool,
    marcas: [Option<f64>; 4],
    pacote_bytes: Option<u64>,
    roteiro_s: f64,
    quadros_ms: Vec<f64>,
    por_camera: Vec<(String, Vec<f64>)>,
    passos_por_quadro: Vec<f64>,
    custo_ticks_ms: Vec<f64>,
    cpu_render_ms: Vec<f64>,
    gpu_render_ms: Vec<f64>,
    globos: Vec<GloboMedido>,
    pico_processo_mb: Option<f64>,
}

fn casas(x: f64, n: i32) -> f64 {
    let p = 10f64.powi(n);
    (x * p).round() / p
}

fn media_pico(v: &[f64], n: i32) -> Value {
    if v.is_empty() {
        return Value::Null;
    }
    let soma: f64 = v.iter().sum();
    let pico = v.iter().copied().fold(0.0, f64::max);
    json!({ "medio": casas(soma / v.len() as f64, n), "pico": casas(pico, n) })
}

/// 1000 / média da fração `fracao` de quadros mais longos (`ordenados` em ordem crescente).
fn fps_baixo(ordenados: &[f64], fracao: f64) -> f64 {
    let n = ((ordenados.len() as f64 * fracao).ceil() as usize).max(1).min(ordenados.len());
    let media = ordenados[ordenados.len() - n..].iter().sum::<f64>() / n as f64;
    casas(1000.0 / media, 1)
}

/// Menor FPS médio numa janela deslizante de 5 s de quadros consecutivos.
fn fps_minimo_5s(v: &[f64]) -> f64 {
    let soma: f64 = v.iter().sum();
    if soma < 5000.0 {
        return casas(v.len() as f64 / (soma / 1000.0), 1);
    }
    let (mut minimo, mut ini, mut janela) = (f64::INFINITY, 0, 0.0);
    for fim in 0..v.len() {
        janela += v[fim];
        while janela - v[ini] >= 5000.0 {
            janela -= v[ini];
            ini += 1;
        }
        if janela >= 5000.0 {
            minimo = minimo.min((fim - ini + 1) as f64 / (janela / 1000.0));
        }
    }
    casas(minimo, 1)
}

/// As estatísticas de quadros do esquema (`estatisticas_quadros`), iguais às do `medida.gd` da Godot.
fn estatisticas(v: &[f64]) -> Value {
    if v.is_empty() {
        return json!({
            "quadros": 0, "segundos": 0.0, "fps_medio": 0.0, "mediana_ms": 0.0, "fps_1pct_baixo": 0.0,
            "fps_01pct_baixo": 0.0, "pior_quadro_ms": 0.0, "fps_minimo_5s": 0.0, "engasgos_16ms": 0, "engasgos_33ms": 0,
        });
    }
    let soma: f64 = v.iter().sum();
    let mut ordenados = v.to_vec();
    ordenados.sort_by(f64::total_cmp);
    json!({
        "quadros": v.len(),
        "segundos": casas(soma / 1000.0, 2),
        "fps_medio": casas(v.len() as f64 / (soma / 1000.0), 1),
        "mediana_ms": casas(ordenados[ordenados.len() / 2], 2),
        "fps_1pct_baixo": fps_baixo(&ordenados, 0.01),
        "fps_01pct_baixo": fps_baixo(&ordenados, 0.001),
        "pior_quadro_ms": casas(ordenados[ordenados.len() - 1], 2),
        "fps_minimo_5s": fps_minimo_5s(v),
        "engasgos_16ms": v.iter().filter(|&&x| x > LIMIAR_16_MS).count(),
        "engasgos_33ms": v.iter().filter(|&&x| x > LIMIAR_33_MS).count(),
    })
}

/// A rodada no esquema comum (`benchmark/esquema/registro.schema.json`, versão 1).
fn montar_registro(e: &Entradas) -> Value {
    let mut ausentes = Map::new();
    let mut ausente = |campo: &str, motivo: &str| {
        ausentes.insert(campo.to_string(), json!(motivo));
    };
    ausente("render.draw_calls", "o Bevy 0.20 não conta draw calls por quadro em tempo de execução");
    ausente("render.triangulos", "o Bevy 0.20 não conta triângulos por quadro (as estatísticas de pipeline do Vulkan somariam os passos de sombra e não se comparam com a Godot)");
    ausente("memoria.video_mb", "o wgpu do Bevy 0.20 não informa a memória de vídeo em uso");
    ausente("memoria.js_heap_mb", "só existe na web");
    ausente("ponte.chamadas", "sem ponte: a física é chamada direto em Rust, no mesmo processo");
    ausente("ponte.us_medio", "sem ponte: a física é chamada direto em Rust, no mesmo processo");
    ausente("ponte.us_pior", "sem ponte: a física é chamada direto em Rust, no mesmo processo");
    ausente("aparelho.densidade_dpi", "o winit do Bevy 0.20 não informa o tamanho físico da tela, só o fator de escala");
    let a = &e.aparelho;
    for (campo, falta) in [
        ("aparelho.modelo", a.modelo.is_none()),
        ("aparelho.so", a.so.is_none()),
        ("aparelho.cpu", a.cpu.is_none()),
        ("aparelho.nucleos", a.nucleos.is_none()),
        ("aparelho.ram_gb", a.ram_gb.is_none()),
        ("aparelho.gpu", a.gpu.is_none()),
        ("aparelho.driver", a.driver.is_none()),
        ("aparelho.tela", a.tela.is_none()),
        ("aparelho.atualizacao_hz", a.atualizacao_hz.is_none()),
        ("memoria.pico_processo_mb", e.pico_processo_mb.is_none()),
        ("carregamento.pacote_bytes", e.pacote_bytes.is_none()),
    ] {
        if falta {
            ausente(campo, "o sistema não informou (leitura do /proc, do /sys ou do monitor falhou)");
        }
    }
    for (marca, valor) in ["engine_pronta", "modelos_carregados", "fisica_pronta", "primeiro_quadro"].iter().zip(e.marcas) {
        if valor.is_none() {
            ausente(&format!("carregamento.marcas_ms.{marca}"), "a marca não foi registrada nesta sessão");
        }
    }
    let gpu_tem = e.gpu_render_ms.iter().any(|&x| x > 0.0);
    if !gpu_tem {
        ausente("render.gpu_ms", "o diagnóstico de render do Bevy não mediu a GPU (sem timestamp na GPU, ou nenhum lote no roteiro)");
    }
    if e.cpu_render_ms.is_empty() {
        ausente("render.cpu_ms", "nenhum lote do diagnóstico de render chegou durante o roteiro");
    }
    let globos: Vec<Value> = e
        .globos
        .iter()
        .enumerate()
        .map(|(i, g)| {
            if g.digest.is_none() {
                ausente(&format!("fisica.globos.{i}.digest"), "o sorteio não terminou até o limite da espera depois do roteiro");
            }
            json!({
                "semente": g.semente,
                "rpm": null,
                "digest": g.digest.map(|d| format!("{d:016x}")),
                "digest_esperado": format!("{:016x}", g.digest_esperado),
                "numeros": g.numeros,
            })
        })
        .collect();
    let passos = e.custo_ticks_ms.len();
    let custo_s = e.custo_ticks_ms.iter().sum::<f64>() / 1000.0;
    let calculado_s = passos as f64 / FIXED_HZ;
    let num = |x: Option<f64>| x.map_or(Value::Null, |v| json!(casas(v, 1)));
    let cameras: Map<String, Value> =
        e.por_camera.iter().filter(|(_, v)| !v.is_empty()).map(|(nome, v)| (nome.clone(), estatisticas(v))).collect();
    let [janela_l, janela_a] = a.janela;
    json!({
        "versao_esquema": 1,
        "identificacao": {
            "engine": "bevy",
            "versao_engine": VERSAO_BEVY,
            "linguagem": "Rust",
            "renderizador": e.renderizador,
            "plataforma": "desktop",
            "navegador": null,
            "tarefa": TAREFA,
            "inicio": e.inicio_iso,
        },
        "aparelho": {
            "modelo": a.modelo,
            "so": a.so,
            "cpu": a.cpu,
            "nucleos": a.nucleos,
            "ram_gb": a.ram_gb.map(|r| casas(r, 1)),
            "gpu": a.gpu,
            "driver": a.driver,
            "tela": a.tela,
            "densidade_dpi": null,
            "atualizacao_hz": a.atualizacao_hz.map(|h| casas(h, 2)),
            "orientacao": if janela_a > janela_l { "retrato" } else { "paisagem" },
            "resolucao_desenho": [janela_l, janela_a],
            "termico": null,
        },
        "configuracao": {
            "versao_contrato": e.versao_contrato,
            "preset": e.preset,
            "personalizado": e.personalizado,
            "efeitos_pedidos": e.efeitos,
            "efeitos_efetivos": e.efeitos,
            "indisponiveis": e.indisponiveis,
            "escala_resolucao": 1.0,
            "vsync": e.vsync,
            "carga": { "globos": e.globos.len(), "tvs": e.tvs, "placar": e.placar, "som": e.som },
        },
        "carregamento": {
            "marcas_ms": {
                "engine_pronta": num(e.marcas[0]),
                "modelos_carregados": num(e.marcas[1]),
                "fisica_pronta": num(e.marcas[2]),
                "primeiro_quadro": num(e.marcas[3]),
            },
            "pacote_bytes": e.pacote_bytes,
        },
        "quadros": {
            "roteiro_s": e.roteiro_s,
            "total": estatisticas(&e.quadros_ms),
            "por_camera": cameras,
            "serie_ms": e.quadros_ms.iter().map(|&x| casas(x, 2)).collect::<Vec<_>>(),
        },
        "fisica": {
            "passo_hz": FIXED_HZ,
            "subpassos": SUBPASSOS,
            "globos": globos,
            "passos": passos,
            "subpassos_total": passos as u64 * u64::from(SUBPASSOS),
            "ms_por_passo": media_pico(&e.custo_ticks_ms, 4),
            "passos_por_quadro": media_pico(&e.passos_por_quadro, 2),
            "calculado_s": casas(calculado_s, 3),
            "custo_s": casas(custo_s, 3),
            "r": if calculado_s > 0.0 { casas(custo_s / calculado_s, 4) } else { 0.0 },
            "esperas": 0,
        },
        "ponte": { "tipo": "nenhuma", "chamadas": null, "us_medio": null, "us_pior": null },
        "render": {
            "cpu_ms": media_pico(&e.cpu_render_ms, 2),
            "gpu_ms": if gpu_tem { media_pico(&e.gpu_render_ms, 2) } else { Value::Null },
            "draw_calls": null,
            "triangulos": null,
        },
        "memoria": { "pico_processo_mb": e.pico_processo_mb.map(|m| casas(m, 1)), "video_mb": null, "js_heap_mb": null },
        "ausentes": ausentes,
        "extra": {
            "esperas_e": "no Bevy a física roda no passo fixo do mesmo quadro (síncrona): a tela nunca espera a física; se ela atrasa, o sorteio anda mais devagar que o relógio",
            "passo_e": "passo = um tick do passo fixo (todos os globos, em paralelo, com os subpassos); ms_por_passo é o tempo de parede do tick",
            "render_e": "RenderDiagnosticsPlugin: soma de todos os passos (render/<passo>/elapsed_cpu|elapsed_gpu) de cada quadro desenhado, com os passos repetidos por câmera; trabalho fora dos passos medidos não entra, e o próprio diagnóstico custa um pouco de GPU",
            "efeitos_e": "efeitos_pedidos e efeitos_efetivos são o mesmo mapa: o painel do Bevy já guarda o valor aplicado (normalizar_compatibilidade)",
            "pacote_e": "só o executável; os modelos e texturas vêm da pasta assets/",
            "camera_e": "roteiro do contrato v4 por nome de câmera (medida.cameras): geral_3_4, globo1_catraca, globo1_frontal, geral_frente e geral_movel; engine sem alguma delas não se compara naquela câmera",
            "mudou_durante_a_rodada": e.mudou_durante_a_rodada,
            "casos_de_referencia": "o globo k roda o caso k de crates/nucleo_bolas/src/referencia.rs",
        },
    })
}

/// Data e hora UTC no formato do esquema (`2026-12-14T21:08:58Z`).
fn iso_utc(segundos: u64) -> String {
    let dias = (segundos / 86_400) as i64;
    let s = segundos % 86_400;
    // Dias desde 1970 para a data civil (algoritmo de Howard Hinnant).
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", s / 3600, (s % 3600) / 60, s % 60)
}

/// `chave: valor` de um arquivo do `/proc` (ou `chave\t: valor`).
fn campo(texto: &str, chave: &str) -> Option<String> {
    texto.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        (k.trim() == chave).then(|| v.trim().to_string())
    })
}

fn ler(caminho: &str) -> Option<String> {
    std::fs::read_to_string(caminho).ok()
}

/// O número em kB de um campo do `/proc` (`MemTotal`, `VmHWM`), em MB.
fn kb_em_mb(texto: &str, chave: &str) -> Option<f64> {
    campo(texto, chave)?.split_whitespace().next()?.parse::<f64>().ok().map(|kb| kb / 1024.0)
}

fn aparelho_do_sistema(adaptador: Option<&RenderAdapterInfo>, monitor: Option<&Monitor>, janela: Option<&Window>) -> Aparelho {
    let modelo = {
        let ler_dmi = |n: &str| ler(&format!("/sys/devices/virtual/dmi/id/{n}")).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        match (ler_dmi("sys_vendor"), ler_dmi("product_name")) {
            (Some(v), Some(p)) => Some(format!("{v} {p}")),
            (v, p) => v.or(p),
        }
    };
    let so = ler("/etc/os-release")
        .and_then(|t| campo(&t.replace('=', ":"), "PRETTY_NAME"))
        .map(|s| s.trim_matches('"').to_string())
        .map(|s| match ler("/proc/sys/kernel/osrelease") {
            Some(k) => format!("{s} (Linux {})", k.trim()),
            None => s,
        });
    let (gpu, driver, backend) = match adaptador {
        Some(a) => (Some(a.name.clone()), Some(format!("{} {}", a.driver, a.driver_info).trim().to_string()), format!("{:?}", a.backend)),
        None => (None, None, "?".to_string()),
    };
    Aparelho {
        modelo,
        so,
        cpu: ler("/proc/cpuinfo").and_then(|t| campo(&t, "model name")),
        nucleos: std::thread::available_parallelism().ok().map(|n| n.get()),
        ram_gb: ler("/proc/meminfo").and_then(|t| kb_em_mb(&t, "MemTotal")).map(|mb| mb / 1024.0),
        gpu,
        driver: driver.filter(|d| !d.is_empty()),
        backend,
        tela: monitor.map(|m| [m.physical_width, m.physical_height]),
        atualizacao_hz: monitor.and_then(|m| m.refresh_rate_millihertz).map(|mhz| f64::from(mhz) / 1000.0),
        janela: janela.map_or([0, 0], |j| [j.physical_width(), j.physical_height()]),
    }
}

fn raiz_do_projeto() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Grava pelo `benchmark/registro.mjs gravar`: o mesmo validador, caminho e índice do servidor.
fn gravar_pelo_registro(arquivo: &Path) -> Result<String, String> {
    let saida = Command::new("node")
        .arg(raiz_do_projeto().join("benchmark/registro.mjs"))
        .arg("gravar")
        .arg(arquivo)
        .output()
        .map_err(|e| format!("não achei o Node ({e})"))?;
    if saida.status.success() {
        Ok(String::from_utf8_lossy(&saida.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&saida.stderr).trim().to_string())
    }
}

#[allow(clippy::too_many_arguments)]
fn gravar_rodada(
    mut bench: ResMut<Benchmark>,
    estado: Res<EstadoSorteio>,
    graficos: Res<ConfigGrafica>,
    placar: Res<placar_tv::EstadoPlacarTv>,
    audio: Res<audio_sorteio::EstadoAudioSorteio>,
    adaptador: Option<Res<RenderAdapterInfo>>,
    monitores: Query<&Monitor, With<PrimaryMonitor>>,
    janelas: Query<&Window, With<PrimaryWindow>>,
    mut saida: MessageWriter<AppExit>,
) {
    // A resposta do registro.mjs, quando chega; com `--medir`, o app fecha nela.
    let resposta = bench.resposta_do_registro.as_ref().and_then(|rx| rx.lock().ok()?.try_recv().ok());
    if let Some((gravou, texto)) = resposta {
        println!("benchmark: {texto}");
        bench.texto = format!("{}\n{texto}", bench.texto);
        bench.resposta_do_registro = None;
        if bench.medir_e_sair {
            saida.write(if gravou { AppExit::Success } else { AppExit::error() });
        }
    }
    if bench.fase != Fase::Gravando {
        return;
    }
    bench.fase = Fase::Feita;
    let efeitos = graficos.valores_do_contrato(&bench.contrato);
    let mudou = efeitos != bench.efeitos_no_inicio;
    let indisponiveis: Map<String, Value> = bench.contrato["configuracoes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["tem"]["bevy"] != json!(true))
        .filter_map(|c| Some((c["id"].as_str()?.to_string(), json!("o contrato marca que o Bevy não tem (tem.bevy)"))))
        .collect();
    let aparelho = aparelho_do_sistema(adaptador.as_deref(), monitores.iter().next(), janelas.iter().next());
    let renderizador = format!(
        "{} ({})",
        if graficos.precisa_deferred() { "deferred" } else { "forward" },
        aparelho.backend
    );
    let entradas = Entradas {
        inicio_iso: bench.inicio_iso.clone(),
        renderizador,
        aparelho,
        versao_contrato: bench.contrato["versao"].as_u64().unwrap_or(0),
        preset: graficos.preset_origem.unwrap_or(PresetGrafico::Alta).id(),
        personalizado: graficos.personalizado || graficos.preset_origem.is_none() || mudou,
        mudou_durante_a_rodada: mudou,
        efeitos,
        indisponiveis,
        vsync: graficos.vsync,
        tvs: graficos.cameras_tv,
        placar: placar.visivel,
        som: audio.ctrl.musica_tocando() || !audio.ctrl.mudo,
        marcas: bench.marcas,
        pacote_bytes: std::env::current_exe().ok().and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len()),
        roteiro_s: bench.roteiro_s,
        quadros_ms: std::mem::take(&mut bench.quadros_ms),
        por_camera: VISTAS.iter().zip(std::mem::take(&mut bench.por_camera)).map(|(n, v)| (n.to_string(), v)).collect(),
        passos_por_quadro: std::mem::take(&mut bench.passos_por_quadro),
        custo_ticks_ms: std::mem::take(&mut bench.custo_ticks_ms),
        cpu_render_ms: std::mem::take(&mut bench.cpu_render_ms),
        gpu_render_ms: std::mem::take(&mut bench.gpu_render_ms),
        globos: estado
            .globos
            .iter()
            .enumerate()
            .map(|(k, g)| GloboMedido {
                semente: g.semente,
                digest: g.digest_no_fim,
                digest_esperado: referencia::CASOS[k].digest,
                numeros: g.globo.numeros_sorteados(),
            })
            .collect(),
        pico_processo_mb: ler("/proc/self/status").and_then(|t| kb_em_mb(&t, "VmHWM")),
    };
    let registro = montar_registro(&entradas);
    let total = &registro["quadros"]["total"];
    let digests_ok = entradas.globos.iter().all(|g| g.digest == Some(g.digest_esperado));
    bench.texto = format!(
        "{} · {} FPS (1% baixo {}, pior {} ms) · r {} · digest {}",
        graficos.rotulo_preset(),
        total["fps_medio"],
        total["fps_1pct_baixo"],
        total["pior_quadro_ms"],
        registro["fisica"]["r"],
        if digests_ok { "ok" } else { "DIFERENTE" }
    );
    // A rodada fica sempre em benchmark/servidor/saida/bevy/ (fora do git); o registro.mjs a valida e a
    // copia para benchmark/resultados/bevy/desktop/, com o índice.
    let nome = format!(
        "{}--bevy-desktop-{}{}-g{}.json",
        entradas.inicio_iso.replace(':', "-"),
        entradas.preset,
        if entradas.personalizado { "-personalizado" } else { "" },
        entradas.globos.len()
    );
    let pasta = raiz_do_projeto().join("benchmark/servidor/saida/bevy");
    let arquivo = pasta.join(nome);
    let escrito = std::fs::create_dir_all(&pasta)
        .and_then(|()| std::fs::write(&arquivo, serde_json::to_string_pretty(&registro).unwrap_or_default() + "\n"));
    if let Err(erro) = escrito {
        bench.texto += &format!("\nnão gravei {}: {erro}", arquivo.display());
        eprintln!("benchmark: não gravei {}: {erro}", arquivo.display());
        if bench.medir_e_sair {
            saida.write(AppExit::error());
        }
        return;
    }
    let (tx, rx) = mpsc::channel();
    bench.resposta_do_registro = Some(Mutex::new(rx));
    std::thread::spawn(move || {
        let resposta = match gravar_pelo_registro(&arquivo) {
            Ok(caminho) => (true, format!("gravada em {caminho}")),
            Err(erro) => (
                false,
                format!(
                    "não gravada em benchmark/resultados/ ({erro})\nficou em {}; para gravar: node benchmark/registro.mjs gravar <arquivo>",
                    arquivo.display()
                ),
            ),
        };
        let _ = tx.send(resposta);
    });
}

// --- Cartão na tela ----------------------------------------------------------------------------

#[derive(Component)]
struct CartaoBenchmark;

#[derive(Component)]
struct TextoCartaoBenchmark;

fn fonte(fonte: &Handle<Font>, tamanho: f32) -> TextFont {
    TextFont { font: fonte.clone().into(), font_size: tamanho.into(), ..default() }
}

fn montar_cartao(mut commands: Commands, asset_server: Res<AssetServer>) {
    // A fonte da interface: a padrão do Bevy não tem acentos.
    let noto: Handle<Font> = asset_server.load("fonts/NotoSans-Regular.ttf");
    // No topo, centralizado: embaixo ficam o placar e a barra dos globos, à esquerda o painel [G].
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
            CartaoBenchmark,
        ))
        .with_children(|raiz| {
            raiz.spawn((
                Node {
                    max_width: Val::Px(620.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(graficos_ui::PAINEL_BG),
                BorderColor::all(graficos_ui::PAINEL_BORDA),
            ))
            .with_children(|c| {
                c.spawn((Text::new("BENCHMARK DE ENGINES"), fonte(&noto, 13.0), TextColor(graficos_ui::SECAO_COR)));
                c.spawn((Text::new(""), fonte(&noto, 12.0), TextColor(graficos_ui::TEXTO_PRINCIPAL), TextoCartaoBenchmark));
                c.spawn(Node { column_gap: Val::Px(8.0), ..default() }).with_children(|linha| {
                    for (rotulo, acao) in [("Medir [Espaço]", Acao::Medir), ("Reiniciar [R]", Acao::Reiniciar)] {
                        linha
                            .spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(graficos_ui::BOTAO_MINI),
                                Hovered::default(),
                                BotaoDoCartao(acao),
                            ))
                            .with_children(|b| {
                                b.spawn((Text::new(rotulo), fonte(&noto, 12.0), TextColor(graficos_ui::TEXTO_PRINCIPAL)));
                            });
                    }
                });
            });
        });
}

fn atualizar_cartao(
    time_real: Res<Time<Real>>,
    bench: Res<Benchmark>,
    estado: Res<EstadoSorteio>,
    graficos: Res<ConfigGrafica>,
    mut cartao: Query<&mut Visibility, With<CartaoBenchmark>>,
    mut texto: Query<&mut Text, With<TextoCartaoBenchmark>>,
) {
    if let Ok(mut vis) = cartao.single_mut() {
        let quer = if estado.ocultar_toda_ui || !bench.cartao_visivel { Visibility::Hidden } else { Visibility::Inherited };
        if *vis != quer {
            *vis = quer;
        }
    }
    let n = estado.globos.len();
    let carga = format!("{n} globo(s), casos de referência 1 a {n} · {}", graficos.rotulo_preset());
    let corpo = match bench.fase {
        Fase::Pronta | Fase::Feita => format!(
            "{carga}\nEspaço mede {:.0} s · R reinicia · N oculta o cartão · 1/2/3 Mínima/Média/Alta · F1–F7 globo · 0 geral · X câmera · T tema · Q/E globos{}",
            bench.roteiro_s,
            if bench.texto.is_empty() { String::new() } else { format!("\n{}", bench.texto) }
        ),
        Fase::Medindo => {
            let t = time_real.elapsed_secs_f64() - bench.inicio_s;
            let camera = bench.camera.unwrap_or(0);
            format!("{carga}\nMedindo {t:.1} / {:.0} s · câmera {}", bench.roteiro_s, VISTAS[camera])
        }
        Fase::EsperandoFisica | Fase::Gravando => {
            let prontos = estado.globos.iter().filter(|g| g.digest_no_fim.is_some()).count();
            format!("{carga}\nRoteiro concluído; esperando o fim do sorteio ({prontos}/{n} globos)")
        }
    };
    if let Ok(mut t) = texto.single_mut()
        && t.0 != corpo
    {
        t.0 = corpo;
    }
}

#[cfg(test)]
mod tests {
    use super::super::InstanciaGlobo;
    use super::*;
    use crate::physics::globe::carregar_config;
    use crate::physics::sorteio::EstadoSorteio as FaseDoSorteio;

    /// `--medir`: só começa com a flag, na fase Pronta, com os modelos carregados e depois do aquecimento.
    #[test]
    fn medir_ao_abrir_espera_carregar_e_aquecer() {
        let pronto = AQUECIMENTO_QUADROS + 10;
        assert!(!deve_comecar_sozinho(false, Fase::Pronta, Some(10), pronto), "sem --medir nada começa sozinho");
        assert!(!deve_comecar_sozinho(true, Fase::Pronta, None, pronto), "modelos ainda carregando");
        assert!(!deve_comecar_sozinho(true, Fase::Pronta, Some(10), pronto - 1), "aquecimento incompleto");
        assert!(deve_comecar_sozinho(true, Fase::Pronta, Some(10), pronto));
        for fase in [Fase::Medindo, Fase::EsperandoFisica, Fase::Gravando, Fase::Feita] {
            assert!(!deve_comecar_sozinho(true, fase, Some(10), pronto), "{fase:?}: a rodada já foi");
        }
    }

    /// O caminho do app no benchmark (montagem do caso k, Espaço antes do primeiro tick, ticks com os
    /// subpassos do passo fixo, digest no subpasso do fim) dá o digest do núcleo para os casos 1 a 7.
    #[test]
    fn globos_do_benchmark_dao_o_digest_da_referencia() {
        let config = carregar_config();
        let (dt, subpassos) = (config.passo_s(), config.simulacao.subpassos.max(1) as u32);
        assert_eq!(subpassos, SUBPASSOS, "SUBPASSOS diferente do globo_stresa.json");
        assert!(config.ciclo.congelar_carga_ate_o_inicio, "a largada congelada é o que faz o Espaço igual à largada automática");
        let digests: Vec<(u64, Option<u64>)> = std::thread::scope(|s| {
            let tarefas: Vec<_> = (0..super::super::multi_globo::MAX_GLOBOS)
                .map(|k| {
                    s.spawn(move || {
                        let mut estado = EstadoSorteio::para_benchmark(k + 1, localidade_de_referencia().localidade.clone());
                        estado.soltar_todos_agora();
                        let inst: &mut InstanciaGlobo = &mut estado.globos[k];
                        let limite = (150.0 / (dt * f64::from(subpassos))) as usize;
                        for _ in 0..limite {
                            if inst.digest_no_fim.is_some() {
                                break;
                            }
                            inst.avancar_subpassos(dt, subpassos);
                        }
                        assert_eq!(inst.globo.estado(), Some(FaseDoSorteio::Finished), "caso {}: o sorteio não terminou", k + 1);
                        (referencia::CASOS[k].digest, inst.digest_no_fim)
                    })
                })
                .collect();
            tarefas.into_iter().map(|t| t.join().expect("sorteio")).collect()
        });
        for (k, (esperado, obtido)) in digests.into_iter().enumerate() {
            assert_eq!(obtido, Some(esperado), "caso {}: digest {obtido:x?}, esperado {esperado:#x}", k + 1);
        }
    }

    #[test]
    fn estatisticas_de_uma_serie_conhecida() {
        let mut v = vec![10.0; 99];
        v.push(50.0);
        let e = estatisticas(&v);
        assert_eq!(e["quadros"], 100);
        assert_eq!(e["segundos"], 1.04);
        assert_eq!(e["fps_medio"], 96.2);
        assert_eq!(e["mediana_ms"], 10.0);
        assert_eq!(e["fps_1pct_baixo"], 20.0);
        assert_eq!(e["fps_01pct_baixo"], 20.0);
        assert_eq!(e["pior_quadro_ms"], 50.0);
        assert_eq!(e["fps_minimo_5s"], 96.2);
        assert_eq!(e["engasgos_16ms"], 1);
        assert_eq!(e["engasgos_33ms"], 1);

        // 6 s a 100 FPS com 1 s a 20 FPS no meio: a pior janela de 5 s tem o segundo lento inteiro.
        let serie: Vec<f64> = (0..300).map(|_| 10.0).chain((0..20).map(|_| 50.0)).chain((0..300).map(|_| 10.0)).collect();
        let e = estatisticas(&serie);
        assert_eq!(e["fps_minimo_5s"], 84.0, "4 s a 100 FPS + 1 s a 20 FPS = 420 quadros em 5 s");
        assert_eq!(e["fps_1pct_baixo"], 20.0);
    }

    #[test]
    fn roteiro_troca_de_camera_a_cada_10_s() {
        let cameras: Vec<usize> = [0.0, 9.99, 10.0, 25.0, 39.9, 40.0, 69.9].iter().map(|&t| camera_no_roteiro(t, 10.0, 5)).collect();
        assert_eq!(cameras, [0, 0, 1, 2, 3, 4, 1]);
        let contrato: Value = serde_json::from_str(graficos_ui::CONTRATO_PAINEL).unwrap();
        assert_eq!(contrato["medida"]["roteiro_s"], 70);
        assert_eq!(contrato["medida"]["troca_de_camera_s"], 10);
        let do_contrato: Vec<&str> = contrato["medida"]["cameras"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert_eq!(do_contrato, VISTAS, "o roteiro do Bevy e o do contrato têm as mesmas câmeras, na mesma ordem");
    }

    /// X e Shift+X trocam a câmera só dentro do grupo: a do globo 3 continua no globo 3.
    #[test]
    fn x_troca_so_dentro_do_grupo() {
        assert_eq!(Vista::Globo(2, 2).vizinha(1), Vista::Globo(2, 0));
        assert_eq!(Vista::Globo(2, 0).vizinha(-1), Vista::Globo(2, 2));
        assert_eq!(Vista::Geral(2).vizinha(1), Vista::Geral(0));
        assert_eq!(Vista::Geral(0).vizinha(-1), Vista::Geral(2));
    }

    #[test]
    fn data_utc_no_formato_do_esquema() {
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_utc(1_797_292_800), "2026-12-15T00:00:00Z");
        assert_eq!(iso_utc(951_782_400 + 3661), "2000-02-29T01:01:01Z");
    }

    #[test]
    fn versao_do_bevy_igual_ao_cargo_toml() {
        assert!(include_str!("../../Cargo.toml").contains(&format!("bevy = {{ version = \"{VERSAO_BEVY}\"")));
    }

    fn entradas_de_teste() -> Entradas {
        let contrato: Value = serde_json::from_str(graficos_ui::CONTRATO_PAINEL).unwrap();
        let mut graficos = ConfigGrafica::default();
        graficos.aplicar_preset(PresetGrafico::Media);
        let serie: Vec<f64> = (0..4200).map(|i| 16.0 + (i % 7) as f64).collect();
        Entradas {
            inicio_iso: iso_utc(1_797_292_800),
            renderizador: "deferred (Vulkan)".into(),
            aparelho: Aparelho { janela: [1480, 920], backend: "Vulkan".into(), ..aparelho_do_sistema(None, None, None) },
            versao_contrato: contrato["versao"].as_u64().unwrap(),
            preset: "media",
            personalizado: false,
            mudou_durante_a_rodada: false,
            efeitos: graficos.valores_do_contrato(&contrato),
            indisponiveis: Map::new(),
            vsync: false,
            tvs: true,
            placar: true,
            som: false,
            marcas: [Some(120.0), Some(900.0), Some(80.0), None],
            pacote_bytes: Some(123),
            roteiro_s: 70.0,
            por_camera: VISTAS.iter().map(|n| (n.to_string(), serie[..1000].to_vec())).collect(),
            quadros_ms: serie,
            passos_por_quadro: vec![4.0, 5.0],
            custo_ticks_ms: vec![0.8; 16_800],
            cpu_render_ms: vec![1.2, 1.4],
            gpu_render_ms: vec![],
            globos: (0..3)
                .map(|k| GloboMedido {
                    semente: referencia::CASOS[k].semente,
                    digest: (k != 2).then_some(referencia::CASOS[k].digest),
                    digest_esperado: referencia::CASOS[k].digest,
                    numeros: vec![1, 2, 3],
                })
                .collect(),
            pico_processo_mb: None,
        }
    }

    #[test]
    fn registro_com_ausentes_e_digests() {
        let r = montar_registro(&entradas_de_teste());
        assert_eq!(r["configuracao"]["versao_contrato"], 4);
        assert_eq!(r["configuracao"]["carga"]["globos"], 3);
        assert_eq!(r["ponte"]["tipo"], "nenhuma");
        assert_eq!(r["fisica"]["globos"][0]["digest"], format!("{:016x}", referencia::CASOS[0].digest));
        assert!(r["fisica"]["globos"][2]["digest"].is_null());
        for campo in ["fisica.globos.2.digest", "render.gpu_ms", "render.draw_calls", "carregamento.marcas_ms.primeiro_quadro", "memoria.pico_processo_mb"] {
            assert!(r["ausentes"].get(campo).is_some(), "{campo} sem motivo");
        }
        assert_eq!(r["fisica"]["r"], 0.192, "0,8 ms por tick de 1/240 s");
        assert_eq!(r["fisica"]["calculado_s"], 70.0);
    }

    /// O registro do Bevy passa pelo mesmo validador do servidor (`node benchmark/registro.mjs validar`).
    #[test]
    fn registro_do_bevy_cumpre_o_esquema() {
        let raiz = raiz_do_projeto();
        if !raiz.join("benchmark/node_modules/ajv").exists() || Command::new("node").arg("--version").output().is_err() {
            eprintln!("AVISO: sem Node ou sem benchmark/node_modules (npm --prefix benchmark ci): registro_do_bevy_cumpre_o_esquema pulado");
            return;
        }
        let pasta = std::env::temp_dir().join(format!("bevy-registro-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("rodada.json");
        std::fs::write(&arquivo, montar_registro(&entradas_de_teste()).to_string()).unwrap();
        let saida = Command::new("node").arg(raiz.join("benchmark/registro.mjs")).arg("validar").arg(&arquivo).output().unwrap();
        let _ = std::fs::remove_dir_all(&pasta);
        assert!(saida.status.success(), "{}", String::from_utf8_lossy(&saida.stdout));
    }
}
