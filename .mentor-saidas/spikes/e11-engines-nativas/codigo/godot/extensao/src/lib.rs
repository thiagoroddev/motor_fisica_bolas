//! Laboratório do E11 (TASK-SPIKE-012): a GDExtension da Godot.
//!
//! Só entrega ao GDScript a API em Rust do `nucleo_nativo` (F1): a thread que calcula o sorteio, a
//! gravação e a interpolação vivem lá. Aqui ficam a classe `Fisica` e o autoteste dos casos da
//! referência, que roda numa thread própria só quando pedido (ele calcula 10 sorteios inteiros e
//! disputaria a CPU com a medida).

use std::sync::Mutex;
use std::thread;

use godot::prelude::*;

struct FisicaGodot;

#[gdextension]
unsafe impl ExtensionLibrary for FisicaGodot {}

/// Estado do autoteste: casos concluídos e quantos bateram.
#[derive(Default, Clone)]
struct Autoteste {
    rodando: bool,
    feitos: u32,
    iguais: u32,
    divergentes: Vec<String>,
}

static AUTOTESTE: Mutex<Autoteste> = Mutex::new(Autoteste {
    rodando: false,
    feitos: 0,
    iguais: 0,
    divergentes: Vec::new(),
});

fn autoteste() -> std::sync::MutexGuard<'static, Autoteste> {
    AUTOTESTE.lock().unwrap_or_else(|e| e.into_inner())
}

fn hex(x: u64) -> GString {
    GString::from(&format!("{x:016x}"))
}

/// A física do sorteio para o GDScript. Uma sessão por processo, como no `nucleo_nativo`.
#[derive(GodotClass)]
#[class(base = RefCounted, init)]
struct Fisica {
    quadro: Vec<f64>,
}

#[godot_api]
impl Fisica {
    /// Começa o sorteio da `semente`; `rpm` <= 0 é o padrão do globo. Devolve a quantidade de bolas.
    #[func]
    fn iniciar(&mut self, semente: i64, rpm: f64) -> i64 {
        let bolas = nucleo_nativo::iniciar(semente as u64, rpm);
        self.quadro = vec![0.0; nucleo_nativo::metricas().quadro_len as usize];
        bolas as i64
    }

    /// Tecla R: a mesma semente e o mesmo rpm, do início.
    #[func]
    fn reiniciar(&mut self) -> bool {
        nucleo_nativo::reiniciar()
    }

    #[func]
    fn encerrar(&mut self) {
        nucleo_nativo::encerrar();
    }

    /// O quadro de estado v1 interpolado no instante `t` (s simulado).
    #[func]
    fn quadro_em(&mut self, t: f64) -> PackedFloat64Array {
        let n = nucleo_nativo::quadro_em(t, &mut self.quadro);
        PackedFloat64Array::from(&self.quadro[..n])
    }

    /// calculado_s, custo_s, r, quadros, esperas, fim, bolas, quadro_len.
    #[func]
    fn metricas(&self) -> VarDictionary {
        let m = nucleo_nativo::metricas();
        let mut d = VarDictionary::new();
        d.set("calculado_s", m.calculado_s);
        d.set("custo_s", m.custo_s);
        d.set("r", m.r);
        d.set("quadros", m.quadros);
        d.set("esperas", m.esperas);
        d.set("fim", m.fim > 0.0);
        d.set("bolas", m.bolas);
        d.set("quadro_len", m.quadro_len);
        d
    }

    /// Digest do fim do sorteio em hexadecimal ("" enquanto a thread calcula).
    #[func]
    fn digest_final(&self) -> GString {
        match nucleo_nativo::digest_final() {
            0 => GString::new(),
            d => hex(d),
        }
    }

    /// Digest esperado do caso `i` da referência (o caso 0 é a semente 1 com o rpm padrão).
    #[func]
    fn digest_esperado(&self, i: i64) -> GString {
        hex(nucleo_nativo::nn_referencia_esperado(i as u32))
    }

    /// Roda os casos da referência numa thread própria, um de cada vez.
    #[func]
    fn autoteste_iniciar(&mut self) -> bool {
        {
            let mut a = autoteste();
            if a.rodando {
                return false;
            }
            *a = Autoteste { rodando: true, ..Default::default() };
        }
        let feito = thread::Builder::new().name("autoteste".into()).spawn(|| {
            for i in 0..nucleo_nativo::nn_referencia_quantos() {
                let igual = nucleo_nativo::nn_digest_referencia(i) == nucleo_nativo::nn_referencia_esperado(i);
                let mut a = autoteste();
                a.feitos += 1;
                if igual {
                    a.iguais += 1;
                } else {
                    a.divergentes.push(format!("semente {}", nucleo_nativo::nn_referencia_semente(i)));
                }
            }
            autoteste().rodando = false;
        });
        if feito.is_err() {
            autoteste().rodando = false;
        }
        feito.is_ok()
    }

    /// rodando, feitos, iguais, total, divergentes.
    #[func]
    fn autoteste_estado(&self) -> VarDictionary {
        let a = autoteste().clone();
        let mut d = VarDictionary::new();
        d.set("rodando", a.rodando);
        d.set("feitos", a.feitos as i64);
        d.set("iguais", a.iguais as i64);
        d.set("total", nucleo_nativo::nn_referencia_quantos() as i64);
        d.set("divergentes", a.divergentes.join(", "));
        d
    }
}
