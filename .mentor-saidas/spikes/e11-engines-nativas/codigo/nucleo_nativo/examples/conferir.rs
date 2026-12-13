//! Conferência da F1 do E11 pela ABI C (TASK-SPIKE-011).
//!
//! 1. Os casos de referência do núcleo (`nn_digest_referencia`), em paralelo: cada digest tem de ser o
//!    gravado no núcleo.
//! 2. O reprodutor em tempo real: a semente 1 é tocada contra o relógio a 60 quadros por segundo, como
//!    uma engine faria; mede r, esperas e o pior pedido de quadro.
//! 3. `nn_reiniciar`: a segunda rodada termina com o mesmo digest da primeira e o da referência.
//!
//! `cargo run --release --example conferir [--sem-referencia]`

use std::time::{Duration, Instant};

use nucleo_nativo::*;

fn hex(d: u64) -> String {
    format!("{d:016x}")
}

fn tocar(rotulo: &str) -> u64 {
    let len = nn_quadro_len() as usize;
    let inicio = Instant::now();
    let mut pior_pedido = Duration::ZERO;
    let mut quadros = 0u64;
    loop {
        let t = inicio.elapsed().as_secs_f64();
        let antes = Instant::now();
        let q = nn_quadro_em(t);
        pior_pedido = pior_pedido.max(antes.elapsed());
        // SAFETY: a biblioteca devolve `len` f64 válidos até a próxima chamada.
        let quadro = unsafe { std::slice::from_raw_parts(q, len) };
        quadros += 1;
        if nn_estado() == 2 && quadro[1] >= 8.0 {
            let m = metricas();
            println!(
                "{rotulo}: {:.1} s simulados, {quadros} quadros pedidos, r {:.3}, custo {:.1} s, esperas {}, \
                 pior pedido {:.0} µs, sorteados {:?}",
                m.calculado_s,
                m.r,
                m.custo_s,
                m.esperas,
                pior_pedido.as_secs_f64() * 1e6,
                &quadro[8..8 + quadro[7] as usize]
            );
            return nn_digest_final();
        }
        std::thread::sleep(Duration::from_micros(16_667));
    }
}

fn main() {
    let sem_referencia = std::env::args().any(|a| a == "--sem-referencia");
    if !sem_referencia {
        let n = nn_referencia_quantos();
        let inicio = Instant::now();
        let resultados: Vec<_> = std::thread::scope(|escopo| {
            let tarefas: Vec<_> = (0..n).map(|i| escopo.spawn(move || (i, nn_digest_referencia(i)))).collect();
            tarefas.into_iter().map(|t| t.join().expect("caso")).collect()
        });
        let mut iguais = 0;
        for (i, calculado) in resultados {
            let esperado = nn_referencia_esperado(i);
            let ok = calculado == esperado;
            iguais += u32::from(ok);
            println!(
                "caso {i} (semente {}): esperado {} calculado {} {}",
                nn_referencia_semente(i),
                hex(esperado),
                hex(calculado),
                if ok { "IGUAL" } else { "DIFERENTE" }
            );
        }
        println!("referência: {iguais}/{n} iguais em {:.1} s", inicio.elapsed().as_secs_f64());
        assert_eq!(iguais, n, "digests divergentes");
    }

    let bolas = nn_iniciar(1, 0.0);
    println!("sessão: semente 1, rpm padrão, {bolas} bolas, quadro de {} f64", nn_quadro_len());
    let primeiro = tocar("rodada 1");
    assert_eq!(nn_reiniciar(), 1);
    let segundo = tocar("rodada 2 (depois do nn_reiniciar)");
    let caso0 = nn_referencia_esperado(0);
    println!("digest final: rodada 1 {} · rodada 2 {} · referência do caso 0 {}", hex(primeiro), hex(segundo), hex(caso0));
    assert_eq!(primeiro, segundo, "o reiniciar mudou o sorteio");
    assert_eq!(primeiro, caso0, "a semente 1 pela sessão não bate com o caso 0");
    nn_encerrar();
    println!("OK");
}
