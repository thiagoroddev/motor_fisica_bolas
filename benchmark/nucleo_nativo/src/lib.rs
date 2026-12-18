//! Laboratório do E11 (TASK-SPIKE-011): o núcleo do sorteio por ABI C, para as três engines.
//!
//! Faz o papel do Web Worker do E2 (`fisica_web` + `fisica.worker.js`) dentro de uma biblioteca nativa:
//! uma thread calcula o sorteio inteiro o mais rápido que puder e grava um quadro a cada 1/60 s simulado;
//! a engine pede o quadro do instante que quer desenhar e recebe a interpolação dos dois vizinhos. Assim o
//! custo da física é o mesmo nas três engines e fica fora do laço de desenho.
//!
//! - **Uma sessão por slot**, de 0 a `MAX_SLOTS - 1` (um globo cada). Iniciar um slot encerra a sessão
//!   anterior dele. As funções sem `_slot` usam o slot 0.
//! - **Quem chama** é uma só thread (a de desenho da engine). O ponteiro de `nn_quadro_em` vale até a
//!   próxima chamada.
//! - **Quadro de estado v1** do E2, sem mudança (`f64`, `nn_quadro_len()` valores):
//!
//! | Índice | Conteúdo |
//! |---|---|
//! | 0 | tempo simulado (s) |
//! | 1 | código do `EstadoSorteio` (0 Loading … 8 Finished) |
//! | 2..=6 | ângulo da roda, do agitador e da catraca (rad), abertura da gaveta (0 a 1), deslocamento do pino (m) |
//! | 7 | quantidade de sorteadas |
//! | 8..=13 | números sorteados, na ordem (0 = vazio) |
//! | 14.. | por bola: `px, py, pz, qx, qy, qz, qw` (m, sistema do núcleo) |
//!
//! O núcleo não muda (DIR-ADR-008-01): a thread, a gravação e a interpolação vivem aqui. A interpolação
//! serve só ao desenho; o digest sai do estado do núcleo, nunca do quadro interpolado.

use std::f64::consts::{PI, TAU};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Instant;

use nucleo_bolas::globe::{Globe, carregar_config};
use nucleo_bolas::referencia::{CASOS, digest, rodar};
use nucleo_bolas::sorteio::EstadoSorteio;

const CABECALHO: usize = 14;
const POR_BOLA: usize = 7;
const MAX_SORTEADAS: usize = 6;
/// Quadros gravados por segundo simulado.
const QUADROS_POR_S: f64 = 60.0;
/// Quadros calculados antes de abrir a trava da gravação.
const QUADROS_POR_BLOCO: usize = 15;
/// O mesmo teto de `referencia::rodar`.
const LIMITE_S: f64 = 150.0;

/// O que a thread grava e a engine lê.
struct Gravacao {
    quadros: Vec<f64>,
    n: usize,
    fim: bool,
    custo_s: f64,
    digest_final: u64,
}

struct Sessao {
    semente: u64,
    rpm: f64,
    len: usize,
    bolas: usize,
    gravacao: Arc<Mutex<Gravacao>>,
    parar: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    saida: Vec<f64>,
    esperas: u64,
}

impl Sessao {
    fn encerrar(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Slots 0 a 9: o contrato do painel aceita de 1 a 10 globos (`benchmark/contrato/painel.json`, `globos`), e
/// o cabeçalho C e a Unity contam com 10. As engines hoje param em 7 (TASK-BG-017, RG-003-A04).
pub const MAX_SLOTS: usize = 10;
static SESSOES: Mutex<[Option<Sessao>; MAX_SLOTS]> = Mutex::new([const { None }; MAX_SLOTS]);

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn codigo_do_estado(estado: Option<EstadoSorteio>) -> f64 {
    let Some(e) = estado else { return -1.0 };
    let codigo = match e {
        EstadoSorteio::Loading => 0,
        EstadoSorteio::ReleasingBalls => 1,
        EstadoSorteio::Mixing => 2,
        EstadoSorteio::WaitingForAlignment => 3,
        EstadoSorteio::SlowingForCapture => 4,
        EstadoSorteio::Capturing => 5,
        EstadoSorteio::ReturningToNormalSpeed => 6,
        EstadoSorteio::Finishing => 7,
        EstadoSorteio::Finished => 8,
    };
    f64::from(codigo)
}

fn concluido(g: &Globe) -> bool {
    g.ciclo.as_ref().is_some_and(|c| c.concluido()) || g.tempo >= LIMITE_S
}

fn escrever_quadro(g: &Globe, q: &mut [f64]) {
    q[0] = g.tempo;
    q[1] = codigo_do_estado(g.estado());
    q[2] = g.angulo_roda();
    q[3] = g.angulo_agitador();
    q[4] = g.angulo_catraca();
    q[5] = g.abertura_da_gaveta();
    q[6] = g.deslocamento_pino_trava();
    let sorteados = g.numeros_sorteados();
    q[7] = sorteados.len() as f64;
    for k in 0..MAX_SORTEADAS {
        q[8 + k] = sorteados.get(k).map_or(0.0, |&n| n as f64);
    }
    for (k, b) in g.scene.balls.iter().enumerate() {
        let o = CABECALHO + k * POR_BOLA;
        let (p, r) = (b.kin.pos, b.kin.rot);
        q[o..o + POR_BOLA].copy_from_slice(&[p.x, p.y, p.z, r.x, r.y, r.z, r.w]);
    }
}

fn novo_globo(semente: u64, rpm: f64) -> (Globe, f64) {
    let mut config = carregar_config();
    config.bolas.semente = semente;
    let dt = config.passo_s();
    let mut globo = Globe::novo_sorteio(config, true);
    // rpm <= 0 é o padrão do globo (sorteio oficial e toda reprodução: sem variável livre).
    if rpm > 0.0 {
        let agitador = globo.rpm_agitador;
        globo.definir_rpm(rpm, agitador);
    }
    (globo, dt)
}

/// A thread: calcula o sorteio inteiro, um quadro a cada 1/60 s simulado, em blocos de 15 quadros.
fn calcular(mut globo: Globe, dt: f64, len: usize, gravacao: Arc<Mutex<Gravacao>>, parar: Arc<AtomicBool>) {
    let subpassos = ((1.0 / QUADROS_POR_S) / dt).round().max(1.0) as u32;
    let mut bloco = vec![0.0; QUADROS_POR_BLOCO * len];
    let mut fim = concluido(&globo);
    while !fim && !parar.load(Ordering::Relaxed) {
        let inicio = Instant::now();
        let mut n = 0;
        while n < QUADROS_POR_BLOCO && !fim {
            for _ in 0..subpassos {
                if concluido(&globo) {
                    break;
                }
                globo.passo(dt);
            }
            fim = concluido(&globo);
            escrever_quadro(&globo, &mut bloco[n * len..(n + 1) * len]);
            n += 1;
        }
        let custo = inicio.elapsed().as_secs_f64();
        let mut g = travar(&gravacao);
        g.quadros.extend_from_slice(&bloco[..n * len]);
        g.n += n;
        g.custo_s += custo;
        if fim {
            g.fim = true;
            g.digest_final = digest(&globo);
        }
    }
}

/// `None` quando a thread não nasce (falta de recurso do sistema): quem chama devolve 0, sem pânico
/// dentro de `extern "C"`, que abortaria a engine (TASK-BG-016).
fn iniciar_sessao(semente: u64, rpm: f64) -> Option<Sessao> {
    let (globo, dt) = novo_globo(semente, rpm);
    let bolas = globo.scene.balls.len();
    let len = CABECALHO + bolas * POR_BOLA;
    // O quadro 0 é o estado inicial, antes do primeiro passo.
    let mut primeiro = vec![0.0; len];
    escrever_quadro(&globo, &mut primeiro);
    let gravacao = Arc::new(Mutex::new(Gravacao { quadros: primeiro, n: 1, fim: false, custo_s: 0.0, digest_final: 0 }));
    let parar = Arc::new(AtomicBool::new(false));
    let thread = {
        let (gravacao, parar) = (Arc::clone(&gravacao), Arc::clone(&parar));
        std::thread::Builder::new()
            .name("nucleo_nativo".into())
            .spawn(move || calcular(globo, dt, len, gravacao, parar))
            .ok()?
    };
    Some(Sessao { semente, rpm, len, bolas, gravacao, parar, thread: Some(thread), saida: vec![0.0; len], esperas: 0 })
}

/// Diferença angular em (-π, π]: a catraca vem com sinal e as outras acumulam voltas.
fn diferenca_angular(a: f64, b: f64) -> f64 {
    let d = (b - a) % TAU;
    if d > PI {
        d - TAU
    } else if d <= -PI {
        d + TAU
    } else {
        d
    }
}

/// Interpola os quadros `a` e `b` em `f` (0 a 1). O que é discreto (estado, sorteadas) vem de `a`.
fn interpolar(a: &[f64], b: &[f64], f: f64, saida: &mut [f64]) {
    saida.copy_from_slice(a);
    saida[0] = a[0] + (b[0] - a[0]) * f;
    for i in 2..=4 {
        saida[i] = a[i] + diferenca_angular(a[i], b[i]) * f;
    }
    for i in 5..=6 {
        saida[i] = a[i] + (b[i] - a[i]) * f;
    }
    for o in (CABECALHO..a.len()).step_by(POR_BOLA) {
        for i in o..o + 3 {
            saida[i] = a[i] + (b[i] - a[i]) * f;
        }
        // nlerp pelo caminho curto.
        let (qa, qb) = (&a[o + 3..o + 7], &b[o + 3..o + 7]);
        let sinal = if qa.iter().zip(qb).map(|(x, y)| x * y).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
        let mut q = [0.0; 4];
        for k in 0..4 {
            q[k] = qa[k] + (sinal * qb[k] - qa[k]) * f;
        }
        let norma = q.iter().map(|x| x * x).sum::<f64>().sqrt();
        for k in 0..4 {
            saida[o + 3 + k] = q[k] / norma;
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// API em Rust (a GDExtension da F2 usa estas, sem passar pelo C).
// ---------------------------------------------------------------------------------------------------

/// Métricas da sessão, na ordem de `nn_metricas`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Metricas {
    /// Tempo simulado já calculado (s)
    pub calculado_s: f64,
    /// Custo da thread para calcular esse tempo (s de relógio)
    pub custo_s: f64,
    /// custo / calculado: abaixo de 1, a física anda mais rápido que o tempo real
    pub r: f64,
    pub quadros: f64,
    /// Pedidos de quadro além do que já estava calculado
    pub esperas: f64,
    /// 1 quando o sorteio foi calculado inteiro
    pub fim: f64,
    pub bolas: f64,
    pub quadro_len: f64,
}

impl Metricas {
    pub const QUANTAS: usize = 8;

    pub fn como_vetor(&self) -> [f64; Self::QUANTAS] {
        [self.calculado_s, self.custo_s, self.r, self.quadros, self.esperas, self.fim, self.bolas, self.quadro_len]
    }
}

pub fn iniciar_slot(slot: usize, semente: u64, rpm: f64) -> usize {
    if slot >= MAX_SLOTS {
        return 0;
    }
    let Some(nova) = iniciar_sessao(semente, rpm) else { return 0 };
    let bolas = nova.bolas;
    // Troca com a trava e encerra a antiga sem ela (ver `encerrar_slot`).
    let antiga = travar(&SESSOES)[slot].replace(nova);
    if let Some(mut s) = antiga {
        s.encerrar();
    }
    bolas
}

pub fn iniciar(semente: u64, rpm: f64) -> usize {
    iniciar_slot(0, semente, rpm)
}

/// Volta ao início com a mesma semente e o mesmo rpm. Devolve `false` sem sessão.
pub fn reiniciar_slot(slot: usize) -> bool {
    if slot >= MAX_SLOTS {
        return false;
    }
    let (semente, rpm) = match travar(&SESSOES)[slot].as_ref() {
        Some(s) => (s.semente, s.rpm),
        None => return false,
    };
    iniciar_slot(slot, semente, rpm);
    true
}

pub fn reiniciar() -> bool {
    reiniciar_slot(0)
}

pub fn encerrar_slot(slot: usize) {
    if slot >= MAX_SLOTS {
        return;
    }
    // A sessão sai do vetor com a trava e é encerrada sem ela: o `join` espera a thread terminar o bloco
    // corrente, e os outros globos não podem ficar parados esse tempo (TASK-BG-018, RG-003-A05).
    let antiga = travar(&SESSOES)[slot].take();
    if let Some(mut s) = antiga {
        s.encerrar();
    }
}

pub fn encerrar_todos() {
    // Tira todas com a trava; sem ela, pede a todas que parem e só então espera cada uma (ver `encerrar_slot`).
    let mut antigas: Vec<Sessao> = travar(&SESSOES).iter_mut().filter_map(Option::take).collect();
    for s in &antigas {
        s.parar.store(true, Ordering::Relaxed);
    }
    for s in &mut antigas {
        s.encerrar();
    }
}

pub fn encerrar() {
    encerrar_slot(0);
}

/// O quadro no instante `t` (s simulado), interpolado. Além do calculado, devolve o último e conta
/// uma espera. Copia para `destino` e devolve quantos `f64` escreveu (0 sem sessão).
pub fn quadro_em_slot(slot: usize, t: f64, destino: &mut [f64]) -> usize {
    if slot >= MAX_SLOTS {
        return 0;
    }
    let mut guarda = travar(&SESSOES);
    let Some(s) = guarda[slot].as_mut() else { return 0 };
    escrever_quadro_em(s, t);
    let n = destino.len().min(s.len);
    destino[..n].copy_from_slice(&s.saida[..n]);
    n
}

pub fn quadro_em(t: f64, destino: &mut [f64]) -> usize {
    quadro_em_slot(0, t, destino)
}

fn escrever_quadro_em(s: &mut Sessao, t: f64) {
    let len = s.len;
    let g = travar(&s.gravacao);
    let posicao = (t.max(0.0) * QUADROS_POR_S).min((g.n - 1) as f64);
    let i = posicao.floor() as usize;
    if t * QUADROS_POR_S > (g.n - 1) as f64 && !g.fim {
        s.esperas += 1;
    }
    let a = &g.quadros[i * len..(i + 1) * len];
    if i + 1 < g.n {
        let b = &g.quadros[(i + 1) * len..(i + 2) * len];
        interpolar(a, b, posicao - i as f64, &mut s.saida);
    } else {
        s.saida.copy_from_slice(a);
    }
}

pub fn metricas_slot(slot: usize) -> Metricas {
    if slot >= MAX_SLOTS {
        return Metricas::default();
    }
    let guarda = travar(&SESSOES);
    let Some(s) = guarda[slot].as_ref() else { return Metricas::default() };
    let g = travar(&s.gravacao);
    let calculado_s = g.quadros[(g.n - 1) * s.len];
    Metricas {
        calculado_s,
        custo_s: g.custo_s,
        r: if calculado_s > 0.0 { g.custo_s / calculado_s } else { 0.0 },
        quadros: g.n as f64,
        esperas: s.esperas as f64,
        fim: if g.fim { 1.0 } else { 0.0 },
        bolas: s.bolas as f64,
        quadro_len: s.len as f64,
    }
}

pub fn metricas() -> Metricas {
    metricas_slot(0)
}

/// Digest do fim do sorteio (`referencia::digest`), ou 0 enquanto a thread calcula.
pub fn digest_final_slot(slot: usize) -> u64 {
    if slot >= MAX_SLOTS {
        return 0;
    }
    let guarda = travar(&SESSOES);
    guarda[slot].as_ref().map_or(0, |s| travar(&s.gravacao).digest_final)
}

pub fn digest_final() -> u64 {
    digest_final_slot(0)
}

// ---------------------------------------------------------------------------------------------------
// ABI C (Unity por P/Invoke, Unreal em C++, a web por Emscripten). Cabeçalho: include/nucleo_nativo.h.
// ---------------------------------------------------------------------------------------------------

/// Começa a sessão: a thread passa a calcular o sorteio da `semente`. `rpm` <= 0 usa o padrão do globo.
/// Devolve a quantidade de bolas.
#[unsafe(no_mangle)]
pub extern "C" fn nn_iniciar(semente: u64, rpm: f64) -> u32 {
    iniciar(semente, rpm) as u32
}

/// Recomeça a sessão com a mesma semente e o mesmo rpm (tecla R). Devolve 0 sem sessão.
#[unsafe(no_mangle)]
pub extern "C" fn nn_reiniciar() -> u32 {
    u32::from(reiniciar())
}

/// Para a thread e libera a gravação.
#[unsafe(no_mangle)]
pub extern "C" fn nn_encerrar() {
    encerrar();
}

/// Quantos `f64` tem o quadro (0 sem sessão).
#[unsafe(no_mangle)]
pub extern "C" fn nn_quadro_len() -> u32 {
    travar(&SESSOES)[0].as_ref().map_or(0, |s| s.len as u32)
}

/// O quadro interpolado no instante `t_s`. O ponteiro é da biblioteca e vale até a próxima chamada;
/// nulo sem sessão.
#[unsafe(no_mangle)]
pub extern "C" fn nn_quadro_em(t_s: f64) -> *const f64 {
    let mut guarda = travar(&SESSOES);
    let Some(s) = guarda[0].as_mut() else { return std::ptr::null() };
    escrever_quadro_em(s, t_s);
    s.saida.as_ptr()
}

/// 0 sem sessão, 1 calculando, 2 o sorteio inteiro já calculado.
#[unsafe(no_mangle)]
pub extern "C" fn nn_estado() -> u32 {
    let guarda = travar(&SESSOES);
    match guarda[0].as_ref() {
        None => 0,
        Some(s) if travar(&s.gravacao).fim => 2,
        Some(_) => 1,
    }
}

/// Escreve até `n` métricas em `destino`, na ordem de [`Metricas`]: calculado_s, custo_s, r, quadros,
/// esperas, fim, bolas, quadro_len. Devolve quantas escreveu.
///
/// # Safety
/// `destino` aponta para pelo menos `n` `f64` graváveis.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nn_metricas(destino: *mut f64, n: u32) -> u32 {
    if destino.is_null() {
        return 0;
    }
    let v = metricas().como_vetor();
    let k = (n as usize).min(v.len());
    // SAFETY: o chamador garante `n` posições; escrevemos `k <= n`.
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), destino, k) };
    k as u32
}

/// Digest do fim do sorteio da sessão, ou 0 enquanto calcula.
#[unsafe(no_mangle)]
pub extern "C" fn nn_digest_final() -> u64 {
    digest_final()
}

/// Começa o sorteio no `slot` (`0..MAX_SLOTS`); `rpm <= 0` usa o padrão do globo. Devolve bolas.
#[unsafe(no_mangle)]
pub extern "C" fn nn_iniciar_slot(slot: u32, semente: u64, rpm: f64) -> u32 {
    iniciar_slot(slot as usize, semente, rpm) as u32
}

/// Recomeça o `slot` com a mesma semente e o mesmo rpm. Devolve 0 se o slot não existir.
#[unsafe(no_mangle)]
pub extern "C" fn nn_reiniciar_slot(slot: u32) -> u32 {
    u32::from(reiniciar_slot(slot as usize))
}

/// Encerra apenas o `slot` indicado.
#[unsafe(no_mangle)]
pub extern "C" fn nn_encerrar_slot(slot: u32) {
    encerrar_slot(slot as usize);
}

/// Encerra todos os slots ativos.
#[unsafe(no_mangle)]
pub extern "C" fn nn_encerrar_todos() {
    encerrar_todos();
}

/// Quantos `f64` tem o quadro do `slot` (0 sem sessão).
#[unsafe(no_mangle)]
pub extern "C" fn nn_quadro_len_slot(slot: u32) -> u32 {
    let idx = slot as usize;
    if idx >= MAX_SLOTS {
        return 0;
    }
    travar(&SESSOES)[idx].as_ref().map_or(0, |s| s.len as u32)
}

/// O quadro interpolado do `slot` no instante `t_s`. O ponteiro vale até a próxima chamada no mesmo slot.
#[unsafe(no_mangle)]
pub extern "C" fn nn_quadro_em_slot(slot: u32, t_s: f64) -> *const f64 {
    let idx = slot as usize;
    if idx >= MAX_SLOTS {
        return std::ptr::null();
    }
    let mut guarda = travar(&SESSOES);
    let Some(s) = guarda[idx].as_mut() else { return std::ptr::null() };
    escrever_quadro_em(s, t_s);
    s.saida.as_ptr()
}

/// 0 sem sessão, 1 calculando, 2 o sorteio inteiro já calculado (por `slot`).
#[unsafe(no_mangle)]
pub extern "C" fn nn_estado_slot(slot: u32) -> u32 {
    let idx = slot as usize;
    if idx >= MAX_SLOTS {
        return 0;
    }
    let guarda = travar(&SESSOES);
    match guarda[idx].as_ref() {
        None => 0,
        Some(s) if travar(&s.gravacao).fim => 2,
        Some(_) => 1,
    }
}

/// Escreve até `n` métricas do `slot` em `destino`. Devolve quantas escreveu.
///
/// # Safety
/// `destino` aponta para pelo menos `n` `f64` graváveis.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nn_metricas_slot(slot: u32, destino: *mut f64, n: u32) -> u32 {
    if destino.is_null() {
        return 0;
    }
    let v = metricas_slot(slot as usize).como_vetor();
    let k = (n as usize).min(v.len());
    // SAFETY: o chamador garante `n` posições; escrevemos `k <= n`.
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), destino, k) };
    k as u32
}

/// Digest do fim do sorteio do `slot`, ou 0 enquanto calcula.
#[unsafe(no_mangle)]
pub extern "C" fn nn_digest_final_slot(slot: u32) -> u64 {
    digest_final_slot(slot as usize)
}

/// Quantos casos de referência o núcleo tem.
#[unsafe(no_mangle)]
pub extern "C" fn nn_referencia_quantos() -> u32 {
    CASOS.len() as u32
}

/// O caso `i`, ou `None` fora de `0..CASOS.len()`. As funções C devolvem 0 nesse caso: indexar direto
/// entraria em pânico dentro de `extern "C"` e abortaria a engine (TASK-BG-016, RG-003-A03).
fn caso(i: u32) -> Option<&'static nucleo_bolas::referencia::Caso> {
    CASOS.get(i as usize)
}

/// Semente do caso `i`; 0 fora de `0..nn_referencia_quantos()`.
#[unsafe(no_mangle)]
pub extern "C" fn nn_referencia_semente(i: u32) -> u64 {
    caso(i).map_or(0, |c| c.semente)
}

/// Digest gravado no núcleo para o caso `i`; 0 fora de `0..nn_referencia_quantos()`.
#[unsafe(no_mangle)]
pub extern "C" fn nn_referencia_esperado(i: u32) -> u64 {
    caso(i).map_or(0, |c| c.digest)
}

/// Digest do caso `i` calculado nesta plataforma: roda o sorteio inteiro na thread de quem chama.
/// 0 fora de `0..nn_referencia_quantos()`.
#[unsafe(no_mangle)]
pub extern "C" fn nn_digest_referencia(i: u32) -> u64 {
    caso(i).map_or(0, rodar)
}

/// Os casos de referência do núcleo (`referencia::CASOS`) em JSON, para quem não lê Rust: o `registro.mjs`
/// recusa rodada cujo `digest_esperado` não é o do caso, e o `preparar.mjs` do Babylon confere o wasm
/// (TASK-BG-015). O arquivo `benchmark/contrato/referencia.json` é este texto; o teste
/// `referencia_json_igual_aos_casos_do_nucleo` falha quando os dois divergem.
pub fn referencia_json() -> String {
    let casos: Vec<String> = CASOS
        .iter()
        .enumerate()
        .map(|(i, c)| {
            // `{:?}` de um &str é uma string JSON válida para os nomes dos casos (sem caractere de controle).
            format!(
                "  {{ \"indice\": {i}, \"nome\": {:?}, \"semente\": {}, \"digest\": \"{:016x}\" }}",
                c.nome, c.semente, c.digest
            )
        })
        .collect();
    format!(
        "{{\n \"_gerado_por\": \"{REGENERAR_REFERENCIA} (não editar à mão)\",\n \"casos\": [\n{}\n ]\n}}\n",
        casos.join(",\n")
    )
}

/// O comando que regenera `benchmark/contrato/referencia.json`, a partir da raiz do repositório.
pub const REGENERAR_REFERENCIA: &str =
    "cargo run -q -p nucleo_nativo --example referencia_json > benchmark/contrato/referencia.json";

#[cfg(test)]
mod testes {
    use super::*;

    /// O JSON que o JavaScript lê acompanha os casos do núcleo: mudou a física, mudou `CASOS`, e este
    /// teste pede para regenerar o arquivo (TASK-BG-015).
    #[test]
    fn referencia_json_igual_aos_casos_do_nucleo() {
        let arquivo = include_str!("../../contrato/referencia.json");
        assert_eq!(arquivo, referencia_json(), "benchmark/contrato/referencia.json desatualizado; rode: {REGENERAR_REFERENCIA}");
    }

    /// Índice de referência fora do intervalo devolve 0, como as funções de slot. Antes, `CASOS[i]` entrava
    /// em pânico dentro de `extern "C"`, o que aborta o processo inteiro da engine (TASK-BG-016, RG-003-A03).
    /// `nn_digest_referencia` só é chamada fora do intervalo: dentro, roda um sorteio inteiro.
    #[test]
    fn referencia_fora_do_intervalo_devolve_zero() {
        let n = nn_referencia_quantos();
        assert_eq!(n as usize, CASOS.len());
        for i in [n, n + 1, u32::MAX] {
            assert_eq!(nn_referencia_semente(i), 0, "semente {i}");
            assert_eq!(nn_referencia_esperado(i), 0, "digest esperado {i}");
            assert_eq!(nn_digest_referencia(i), 0, "digest calculado {i}");
        }
        for (i, caso) in CASOS.iter().enumerate() {
            assert_eq!(nn_referencia_semente(i as u32), caso.semente);
            assert_eq!(nn_referencia_esperado(i as u32), caso.digest);
        }
    }

    /// Os slots 0 a 9 que o contrato (`painel.json`, globos 1..10), o cabeçalho C e a Unity prometem existem;
    /// o 10 é recusado com 0. Antes, `MAX_SLOTS = 7` devolvia 0 em silêncio nos slots 7 a 9 (TASK-BG-017,
    /// RG-003-A04). Só olha o que `nn_iniciar_slot` devolve: outro teste pode encerrar todos em paralelo.
    #[test]
    fn slots_vao_de_0_a_9() {
        assert_eq!(MAX_SLOTS, 10);
        let bolas = nn_iniciar_slot(9, 3, 0.0);
        nn_encerrar_slot(9);
        assert_eq!(bolas, 60, "slot 9");
        assert_eq!(nn_iniciar_slot(10, 3, 0.0), 0, "slot 10");
    }

    /// Encerrar ou reiniciar um slot espera a thread dele terminar (`join`). Essa espera não pode segurar a
    /// trava global `SESSOES`, senão os `quadro_em` dos outros globos ficam parados durante o reinício
    /// (TASK-BG-018, RG-003-A05). O slot 8 recebe uma sessão cuja thread só sai quando o teste manda: o `join`
    /// fica preso, e o teste confere que a trava está livre enquanto isso.
    #[test]
    fn join_ao_encerrar_nao_segura_a_trava_global() {
        type Acao = fn();
        let acoes: [(&str, Acao); 3] = [
            ("encerrar_slot", || encerrar_slot(8)),
            ("reiniciar (iniciar_slot)", || {
                iniciar_slot(8, 4, 0.0);
            }),
            ("encerrar_todos", encerrar_todos),
        ];
        for (nome, acao) in acoes {
            let (solta, espera) = std::sync::mpsc::channel::<()>();
            let parar = Arc::new(AtomicBool::new(false));
            let thread = std::thread::spawn(move || {
                let _ = espera.recv();
            });
            let gravacao = Gravacao { quadros: vec![0.0], n: 1, fim: false, custo_s: 0.0, digest_final: 0 };
            let presa = Sessao {
                semente: 4,
                rpm: 0.0,
                len: 1,
                bolas: 0,
                gravacao: Arc::new(Mutex::new(gravacao)),
                parar: Arc::clone(&parar),
                thread: Some(thread),
                saida: vec![0.0],
                esperas: 0,
            };
            travar(&SESSOES)[8] = Some(presa);

            let quem_encerra = std::thread::spawn(acao);
            // `encerrar` liga `parar` e logo em seguida faz o `join`, que fica preso.
            while !parar.load(Ordering::Relaxed) {
                std::thread::yield_now();
            }
            // Outros testes do crate também usam a trava por instantes; basta conseguir uma vez.
            let inicio = Instant::now();
            let mut livre = false;
            while !livre && inicio.elapsed().as_secs_f64() < 2.0 {
                livre = SESSOES.try_lock().is_ok();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let _ = solta.send(());
            quem_encerra.join().expect("quem encerra");
            encerrar_slot(8);
            assert!(livre, "{nome}: a trava global ficou presa durante o join da thread do slot 8");
        }
    }

    #[test]
    fn diferenca_angular_pega_o_caminho_curto() {
        assert!((diferenca_angular(0.1, TAU - 0.1) + 0.2).abs() < 1e-12);
        assert!((diferenca_angular(3.0, 3.5) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn slots_independentes_calculam_sementes_distintas() {
        let len0 = iniciar_slot(0, 1, 0.0);
        let len1 = iniciar_slot(1, 2, 0.0);
        assert!(len0 > 0 && len1 > 0);
        let m0 = metricas_slot(0);
        let m1 = metricas_slot(1);
        assert_eq!(m0.bolas as usize, len0);
        assert_eq!(m1.bolas as usize, len1);
        let mut q0 = vec![0.0; m0.quadro_len as usize];
        let mut q1 = vec![0.0; m1.quadro_len as usize];
        assert!(quadro_em_slot(0, 0.0, &mut q0) > 0);
        assert!(quadro_em_slot(1, 0.0, &mut q1) > 0);
        encerrar_todos();
    }
}
