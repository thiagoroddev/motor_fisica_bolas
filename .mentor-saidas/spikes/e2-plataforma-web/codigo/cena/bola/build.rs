//! Recorta de `src/sorteio/mod.rs` do app as funcoes que desenham os numeros das bolas
//! (`dist_seg`, `dist_arco`, `dist_digito` e `textura_bola`), sem copiar o codigo: a ferramenta
//! compila exatamente o que o app compila. Se os marcadores sumirem, a compilacao falha.

use std::{env, fs, path::PathBuf};

const INICIO: &str = "/// Distância de `(x, y)` ao segmento";
const FIM: &str = "/// Bola desenhada:";

fn main() {
    let raiz = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../../../..");
    let fonte = raiz.join("src/sorteio/mod.rs");
    println!("cargo:rerun-if-changed={}", fonte.display());
    let texto = fs::read_to_string(&fonte).unwrap_or_else(|e| panic!("lendo {}: {e}", fonte.display()));
    let ini = texto.find(INICIO).unwrap_or_else(|| panic!("marcador de inicio sumiu de src/sorteio/mod.rs: {INICIO:?}"));
    let fim = texto[ini..].find(FIM).unwrap_or_else(|| panic!("marcador de fim sumiu de src/sorteio/mod.rs: {FIM:?}")) + ini;
    let trecho = &texto[ini..fim];
    for f in ["fn dist_seg(", "fn dist_arco(", "fn dist_digito(", "fn textura_bola("] {
        assert!(trecho.contains(f), "o recorte de src/sorteio/mod.rs nao contem {f}");
    }
    let linha = texto[..ini].lines().count() + 1;
    let saida = PathBuf::from(env::var("OUT_DIR").unwrap()).join("app_bola.rs");
    fs::write(&saida, format!("// Recortado de src/sorteio/mod.rs a partir da linha {linha}.\n{trecho}")).unwrap();
}
