//! Gera `benchmark/contrato/referencia.json`, os casos de referência do núcleo para o JavaScript do
//! benchmark (TASK-BG-015). Rode da raiz do repositório:
//!
//! `cargo run -q -p nucleo_nativo --example referencia_json > benchmark/contrato/referencia.json`

fn main() {
    print!("{}", nucleo_nativo::referencia_json());
}
