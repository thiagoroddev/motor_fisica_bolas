//! Laboratório do E2 (TASK-SPIKE-004): o núcleo do sorteio num Web Worker.
//!
//! Exportações C cruas, sem `wasm-bindgen`, no padrão de `crates/determinismo`: no JavaScript,
//! `u64` chega como `BigInt` e `u32` como número. Um globo por instância do módulo.
//!
//! **Quadro de estado v1** (`f64`, little-endian, `quadro_len()` valores a partir de `quadro_ptr()`):
//!
//! | Índice | Conteúdo |
//! |---|---|
//! | 0 | tempo simulado (s) |
//! | 1 | código do `EstadoSorteio` (0 Loading … 8 Finished) |
//! | 2..=6 | ângulo da roda, do agitador e da catraca (rad), abertura da gaveta (0 a 1), deslocamento do pino (m) |
//! | 7 | quantidade de sorteadas |
//! | 8..=13 | números sorteados, na ordem (0 = vazio) |
//! | 14.. | por bola: `px, py, pz, qx, qy, qz, qw` (m, sistema do núcleo) |

use std::cell::RefCell;

use nucleo_bolas::globe::{Globe, carregar_config};
use nucleo_bolas::referencia::{CASOS, digest, rodar};
use nucleo_bolas::sorteio::EstadoSorteio;

const CABECALHO: usize = 14;
const POR_BOLA: usize = 7;
const MAX_SORTEADAS: usize = 6;

struct Sessao {
    globo: Globe,
    dt: f64,
    quadro: Vec<f64>,
}

thread_local! {
    static SESSAO: RefCell<Option<Sessao>> = const { RefCell::new(None) };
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
    g.ciclo.as_ref().is_some_and(|c| c.concluido())
}

fn escrever_quadro(s: &mut Sessao) {
    let g = &s.globo;
    let q = &mut s.quadro;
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

/// Monta o sorteio da `semente`, sem clima (padrão ISA), automático, como `referencia::rodar`.
/// Devolve a quantidade de bolas.
#[unsafe(no_mangle)]
pub extern "C" fn criar(semente: u64) -> u32 {
    let mut config = carregar_config();
    config.bolas.semente = semente;
    let dt = config.passo_s();
    let globo = Globe::novo_sorteio(config, true);
    let n = globo.scene.balls.len();
    let mut s = Sessao { globo, dt, quadro: vec![0.0; CABECALHO + n * POR_BOLA] };
    escrever_quadro(&mut s);
    SESSAO.with_borrow_mut(|sessao| *sessao = Some(s));
    n as u32
}

/// Avança até `subpassos` subpassos do núcleo, parando no fim do sorteio (como `referencia::rodar`,
/// para o digest final ser o da referência). Escreve o quadro. Devolve 1 se o sorteio terminou.
#[unsafe(no_mangle)]
pub extern "C" fn avancar(subpassos: u32) -> u32 {
    SESSAO.with_borrow_mut(|sessao| {
        let s = sessao.as_mut().expect("criar antes de avancar");
        for _ in 0..subpassos {
            if concluido(&s.globo) {
                break;
            }
            s.globo.passo(s.dt);
        }
        escrever_quadro(s);
        u32::from(concluido(&s.globo))
    })
}

/// Endereço do quadro de estado v1 na memória do módulo.
#[unsafe(no_mangle)]
pub extern "C" fn quadro_ptr() -> *const f64 {
    SESSAO.with_borrow(|sessao| sessao.as_ref().map_or(std::ptr::null(), |s| s.quadro.as_ptr()))
}

/// Quantidade de `f64` do quadro.
#[unsafe(no_mangle)]
pub extern "C" fn quadro_len() -> u32 {
    SESSAO.with_borrow(|sessao| sessao.as_ref().map_or(0, |s| s.quadro.len() as u32))
}

/// Subpasso do núcleo (s), para o Worker converter tempo simulado em subpassos.
#[unsafe(no_mangle)]
pub extern "C" fn passo_s() -> f64 {
    carregar_config().passo_s()
}

/// Digest do estado atual (`referencia::digest`). No fim da semente 1 é o do caso 0 da referência.
#[unsafe(no_mangle)]
pub extern "C" fn digest_atual() -> u64 {
    SESSAO.with_borrow(|sessao| sessao.as_ref().map_or(0, |s| digest(&s.globo)))
}

/// Quantos casos de referência o núcleo tem.
#[unsafe(no_mangle)]
pub extern "C" fn referencia_quantos() -> u32 {
    CASOS.len() as u32
}

/// Semente do caso `i`.
#[unsafe(no_mangle)]
pub extern "C" fn referencia_semente(i: u32) -> u64 {
    CASOS[i as usize].semente
}

/// Digest gravado no núcleo para o caso `i`.
#[unsafe(no_mangle)]
pub extern "C" fn referencia_esperado(i: u32) -> u64 {
    CASOS[i as usize].digest
}

/// Digest do caso `i` calculado neste navegador: roda o sorteio inteiro.
#[unsafe(no_mangle)]
pub extern "C" fn referencia_calcular(i: u32) -> u64 {
    rodar(&CASOS[i as usize])
}
