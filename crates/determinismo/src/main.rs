//! Os digests dos sorteios de referência calculados no nativo, um caso por thread.
//!
//! Uma linha por caso: `índice`, `nome`, `semente`, digest esperado e digest calculado, separados
//! por tabulação, com os digests em hexadecimal de 16 dígitos.

use nucleo_bolas::referencia::{CASOS, rodar};

fn main() {
    let calculados: Vec<u64> = std::thread::scope(|s| {
        let tarefas: Vec<_> = CASOS.iter().map(|caso| s.spawn(move || rodar(caso))).collect();
        tarefas.into_iter().map(|t| t.join().expect("sorteio")).collect()
    });
    for (i, (caso, calculado)) in CASOS.iter().zip(calculados).enumerate() {
        println!("{i}\t{}\t{}\t{:016x}\t{calculado:016x}", caso.nome, caso.semente, caso.digest);
    }
}
