"""Gera a trilha instrumental de estúdio de TV e 3 efeitos sonoros portáteis em Ogg Vorbis (.ogg).

Uso:
    python3 ferramentas/audio/gerar_audio_sorteio.py

Saídas (100% livres de direitos autorais, loop contínuo sem cliques, portáteis entre Bevy, Godot,
Unreal, Unity e WebGPU):
- `assets/sorteio/audio/trilha_sorteio.ogg` (~17,14 s · 8 compassos a 112 BPM em loop perfeito)
- `assets/sorteio/audio/sfx_inicio.ogg`     (vinheta curta ao iniciar o sorteio)
- `assets/sorteio/audio/sfx_captura.ogg`    (toque cristalino de TV na captura da bola)
- `assets/sorteio/audio/sfx_conclusao.ogg`  (acorde festivo ao concluir as 6 dezenas)
"""

from __future__ import annotations

import array
import math
import os
import random
import subprocess
import tempfile
import wave

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DIR_SAIDA = os.path.join(RAIZ, "assets", "sorteio", "audio")
TAXA = 44_100


def midi_para_hz(midi: float) -> float:
    return 440.0 * (2.0 ** ((midi - 69.0) / 12.0))


def somar_nota_suave(
    esq: array.array,
    dir_: array.array,
    inicio_s: float,
    duracao_s: float,
    freq: float,
    ganho: float,
    pan: float = 0.0,
    ataque_s: float = 0.008,
    decaimento_s: float = 0.45,
    brilho: float = 0.25,
    loop: bool = False,
) -> None:
    """Adiciona uma nota musical quente (fundamental + 2ª/3ª harmônicas suaves) com envelope exponencial."""
    n_total = len(esq)
    i0 = int(inicio_s * TAXA)
    n_amostras = max(1, int(duracao_s * TAXA))
    n_ataque = max(1, int(ataque_s * TAXA))
    inv_dec = 1.0 / max(1e-4, decaimento_s * TAXA)
    w = math.tau * freq / TAXA
    g_e = ganho * (0.5 * (1.0 - pan)) ** 0.5
    g_d = ganho * (0.5 * (1.0 + pan)) ** 0.5
    sin = math.sin
    exp = math.exp

    for k in range(n_amostras):
        idx = i0 + k
        if loop:
            idx %= n_total
        elif idx < 0 or idx >= n_total:
            continue
        env = (k / n_ataque) if k < n_ataque else exp(-(k - n_ataque) * inv_dec)
        # Fade-out curto no fim da janela para zero clique
        if k > n_amostras - 180:
            env *= (n_amostras - k) / 180.0
        fase = w * k
        # Timbre elétrico-cristalino quente (harmônicas mais agudas decaem mais rápido)
        harm = exp(-k * inv_dec * 2.2)
        s = (
            sin(fase)
            + brilho * 0.45 * harm * sin(2.0 * fase)
            + brilho * 0.18 * harm * harm * sin(3.0 * fase)
        ) * env
        esq[idx] += s * g_e
        dir_[idx] += s * g_d


def somar_pad_acorde(
    esq: array.array,
    dir_: array.array,
    inicio_s: float,
    duracao_s: float,
    notas_midi: list[int],
    ganho: float,
    bpm: float,
    loop: bool = True,
) -> None:
    """Pad analógico suave de estúdio de TV com leve respiração no pulso (sidechain sutil)."""
    n_total = len(esq)
    i0 = int(inicio_s * TAXA)
    n_amostras = max(1, int(duracao_s * TAXA))
    fade = int(0.32 * TAXA)
    beat_hz = bpm / 60.0
    sin = math.sin
    tau = math.tau

    freqs_e = [midi_para_hz(m - 0.04) * tau / TAXA for m in notas_midi]
    freqs_d = [midi_para_hz(m + 0.04) * tau / TAXA for m in notas_midi]
    inv_n = ganho / max(1, len(notas_midi))

    for k in range(n_amostras):
        idx = (i0 + k) % n_total if loop else (i0 + k)
        if not loop and (idx < 0 or idx >= n_total):
            continue
        env = 1.0
        if k < fade:
            env = 0.5 - 0.5 * math.cos(math.pi * k / fade)
        elif k > n_amostras - fade:
            env = 0.5 - 0.5 * math.cos(math.pi * (n_amostras - k) / fade)
        # Respiração suave no pulso da batida (efeito broadcast moderno)
        pulso = 0.86 + 0.14 * (0.5 - 0.5 * math.cos(tau * beat_hz * (k / TAXA)))
        ganho_k = inv_n * env * pulso
        se = 0.0
        sd = 0.0
        for we, wd in zip(freqs_e, freqs_d):
            se += sin(we * k) + 0.22 * sin(2.0 * we * k)
            sd += sin(wd * k) + 0.22 * sin(2.0 * wd * k)
        esq[idx] += se * ganho_k
        dir_[idx] += sd * ganho_k


def somar_kick_suave(
    esq: array.array, dir_: array.array, inicio_s: float, ganho: float, loop: bool = True
) -> None:
    """Bumbo abafado e limpo de estúdio (sem distorção)."""
    n_total = len(esq)
    i0 = int(inicio_s * TAXA)
    n_amostras = int(0.16 * TAXA)
    fase = 0.0
    for k in range(n_amostras):
        idx = (i0 + k) % n_total if loop else (i0 + k)
        if not loop and (idx < 0 or idx >= n_total):
            continue
        t = k / TAXA
        freq = 46.0 + 78.0 * math.exp(-t * 28.0)
        fase += math.tau * freq / TAXA
        env = math.exp(-t * 19.0) * min(1.0, k / 60.0)
        s = math.sin(fase) * env * ganho
        esq[idx] += s
        dir_[idx] += s


def somar_shaker(
    esq: array.array,
    dir_: array.array,
    inicio_s: float,
    ganho: float,
    pan: float,
    rng: random.Random,
    loop: bool = True,
) -> None:
    """Shaker suave de alta frequência dando ritmo leve de estúdio de TV."""
    n_total = len(esq)
    i0 = int(inicio_s * TAXA)
    n_amostras = int(0.045 * TAXA)
    g_e = ganho * (0.5 * (1.0 - pan)) ** 0.5
    g_d = ganho * (0.5 * (1.0 + pan)) ** 0.5
    ant = 0.0
    for k in range(n_amostras):
        idx = (i0 + k) % n_total if loop else (i0 + k)
        if not loop and (idx < 0 or idx >= n_total):
            continue
        t = k / TAXA
        ruido = rng.uniform(-1.0, 1.0)
        # Filtro passa-alta simples (diferença de primeira ordem) para brilho arejado
        hp = ruido - 0.82 * ant
        ant = ruido
        env = math.exp(-t * 72.0) * min(1.0, k / 45.0)
        s = hp * env * 0.5
        esq[idx] += s * g_e
        dir_[idx] += s * g_d


def aplicar_eco_estereo(
    esq: array.array,
    dir_: array.array,
    atraso_e_s: float,
    atraso_d_s: float,
    mix: float,
    loop: bool,
) -> None:
    """Eco estéreo sutil (ping-pong) com wrap circular opcional para loop 100% contínuo."""
    n = len(esq)
    de = int(atraso_e_s * TAXA)
    dd = int(atraso_d_s * TAXA)
    orig_e = array.array("f", esq)
    orig_d = array.array("f", dir_)
    for i in range(n):
        if loop:
            esq[i] += orig_d[(i - de) % n] * mix
            dir_[i] += orig_e[(i - dd) % n] * mix
        else:
            if i >= de:
                esq[i] += orig_d[i - de] * mix
            if i >= dd:
                dir_[i] += orig_e[i - dd] * mix


def salvar_ogg(caminho_ogg: str, esq: array.array, dir_: array.array, pico_alvo: float = 0.72) -> None:
    """Normaliza com segurança (soft limiter), grava WAV temporário e codifica Ogg Vorbis via GStreamer."""
    pico = max(
        max((abs(x) for x in esq), default=1e-6),
        max((abs(x) for x in dir_), default=1e-6),
        1e-6,
    )
    escala = pico_alvo / pico
    pcm = array.array("h")
    tanh = math.tanh
    for l_val, r_val in zip(esq, dir_):
        vl = tanh(l_val * escala * 1.15) / tanh(1.15)
        vr = tanh(r_val * escala * 1.15) / tanh(1.15)
        pcm.append(max(-32767, min(32767, int(vl * 32767.0))))
        pcm.append(max(-32767, min(32767, int(vr * 32767.0))))

    os.makedirs(os.path.dirname(caminho_ogg), exist_ok=True)
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
        tmp_wav = tmp.name
    try:
        with wave.open(tmp_wav, "wb") as wf:
            wf.setnchannels(2)
            wf.setsampwidth(2)
            wf.setframerate(TAXA)
            wf.writeframes(pcm.tobytes())
        subprocess.run(
            [
                "gst-launch-1.0",
                "-q",
                "filesrc",
                f"location={tmp_wav}",
                "!",
                "wavparse",
                "!",
                "audioconvert",
                "!",
                "vorbisenc",
                "quality=0.6",
                "!",
                "oggmux",
                "!",
                "filesink",
                f"location={caminho_ogg}",
            ],
            check=True,
        )
    finally:
        if os.path.exists(tmp_wav):
            os.remove(tmp_wav)
    kb = os.path.getsize(caminho_ogg) / 1024.0
    print(f"[AUDIO] Gerado {caminho_ogg} ({len(esq) / TAXA:.2f} s, {kb:.1f} KB)")


def gerar_trilha_sorteio() -> None:
    """Trilha instrumental elegante de programa de sorteio de TV (8 compassos a 112 BPM, loop perfeito)."""
    bpm = 112.0
    beat = 60.0 / bpm
    compasso = 4.0 * beat
    duracao = 8.0 * compasso  # ~17,14 s
    n = int(round(duracao * TAXA))
    esq = array.array("f", [0.0]) * n
    dir_ = array.array("f", [0.0]) * n
    rng = random.Random(2026)

    # Progressão luminosa de estúdio de TV: Cmaj9 -> Am9 -> Fmaj9 -> G6/9 (repetida 2× com variação)
    progressoes = [
        # (baixo_midi, acordes_pad, arpejo_colcheias)
        (48, [60, 64, 67, 71, 74], [72, 76, 79, 83, 79, 76, 74, 79]),  # Cmaj9
        (45, [57, 60, 64, 67, 71], [72, 76, 79, 84, 79, 76, 71, 76]),  # Am9
        (41, [53, 57, 60, 64, 67], [69, 72, 76, 79, 76, 72, 74, 76]),  # Fmaj9
        (43, [55, 59, 62, 64, 69], [71, 74, 79, 81, 79, 74, 76, 74]),  # G6/9
        (48, [60, 64, 67, 71, 74], [72, 76, 79, 86, 83, 79, 76, 79]),  # Cmaj9 (elevado)
        (45, [57, 60, 64, 67, 71], [76, 79, 84, 83, 79, 76, 74, 72]),  # Am9
        (41, [53, 57, 60, 64, 69], [72, 76, 79, 81, 79, 76, 72, 74]),  # Fmaj9
        (43, [55, 59, 62, 67, 71], [74, 79, 83, 86, 83, 79, 76, 74]),  # G9
    ]

    for c_idx, (baixo, pad, arp) in enumerate(progressoes):
        t0 = c_idx * compasso
        # 1. Pad amplo e quente
        somar_pad_acorde(esq, dir_, t0, compasso + 0.20, pad, ganho=0.22, bpm=bpm, loop=True)

        # 2. Pulso de baixo suave em colcheias (padrão clássico de expectativa de TV)
        padrao_baixo = [0.0, 0.5, 1.5, 2.0, 2.5, 3.5]
        for b_off in padrao_baixo:
            nota_b = baixo if b_off != 3.5 else baixo + 7
            somar_nota_suave(
                esq,
                dir_,
                t0 + b_off * beat,
                0.42 * beat,
                midi_para_hz(nota_b),
                ganho=0.24,
                pan=0.0,
                ataque_s=0.008,
                decaimento_s=0.20,
                brilho=0.18,
                loop=True,
            )

        # 3. Arpejo cristalino de marimba/piano elétrico em colcheias com pan alternado
        for step, nota_a in enumerate(arp):
            pan = -0.32 if step % 2 == 0 else 0.32
            ganho_a = 0.16 if step % 2 == 0 else 0.12
            somar_nota_suave(
                esq,
                dir_,
                t0 + step * 0.5 * beat,
                0.85 * beat,
                midi_para_hz(nota_a),
                ganho=ganho_a,
                pan=pan,
                ataque_s=0.005,
                decaimento_s=0.26,
                brilho=0.55,
                loop=True,
            )

        # 4. Pulso rítmico discreto (bumbo suave nos tempos 1 e 3 + shaker leve nas colcheias)
        somar_kick_suave(esq, dir_, t0, ganho=0.22, loop=True)
        somar_kick_suave(esq, dir_, t0 + 2.0 * beat, ganho=0.18, loop=True)
        for s_idx in range(8):
            g_sh = 0.045 if s_idx % 2 == 1 else 0.022
            somar_shaker(esq, dir_, t0 + s_idx * 0.5 * beat, g_sh, 0.25 if s_idx % 2 == 0 else -0.25, rng, loop=True)

    aplicar_eco_estereo(esq, dir_, atraso_e_s=0.75 * beat, atraso_d_s=1.0 * beat, mix=0.24, loop=True)
    salvar_ogg(os.path.join(DIR_SAIDA, "trilha_sorteio.ogg"), esq, dir_, pico_alvo=0.68)


def gerar_sfx_inicio() -> None:
    """Vinheta ascendente limpa ao pressionar [Espaço] e abrir as travas."""
    n = int(1.15 * TAXA)
    esq = array.array("f", [0.0]) * n
    dir_ = array.array("f", [0.0]) * n
    notas = [(0.00, 72, -0.25), (0.09, 76, 0.10), (0.18, 79, -0.10), (0.28, 84, 0.25)]
    for t, midi, pan in notas:
        somar_nota_suave(
            esq, dir_, t, 0.80, midi_para_hz(midi), ganho=0.36, pan=pan, ataque_s=0.005, decaimento_s=0.34, brilho=0.70
        )
    aplicar_eco_estereo(esq, dir_, 0.14, 0.21, mix=0.22, loop=False)
    salvar_ogg(os.path.join(DIR_SAIDA, "sfx_inicio.ogg"), esq, dir_, pico_alvo=0.78)


def gerar_sfx_captura() -> None:
    """Toque quente e equilibrado (região média de marimba/Rhodes) na captura de cada bola."""
    n = int(1.25 * TAXA)
    esq = array.array("f", [0.0]) * n
    dir_ = array.array("f", [0.0]) * n
    # Região média suave (G4 -> C5 + terça E5 bem discreta), ataque macio e sem harmônicos estridentes
    somar_nota_suave(
        esq, dir_, 0.00, 0.65, midi_para_hz(67), ganho=0.32, pan=-0.15, ataque_s=0.012, decaimento_s=0.28, brilho=0.22
    )
    somar_nota_suave(
        esq, dir_, 0.11, 1.05, midi_para_hz(72), ganho=0.38, pan=0.12, ataque_s=0.012, decaimento_s=0.45, brilho=0.24
    )
    somar_nota_suave(
        esq, dir_, 0.11, 0.85, midi_para_hz(76), ganho=0.14, pan=-0.10, ataque_s=0.016, decaimento_s=0.35, brilho=0.15
    )
    aplicar_eco_estereo(esq, dir_, 0.16, 0.24, mix=0.18, loop=False)
    salvar_ogg(os.path.join(DIR_SAIDA, "sfx_captura.ogg"), esq, dir_, pico_alvo=0.58)


def gerar_sfx_conclusao() -> None:
    """Acorde festivo curto de encerramento quando a 6ª bolinha conclui o resultado oficial."""
    n = int(2.35 * TAXA)
    esq = array.array("f", [0.0]) * n
    dir_ = array.array("f", [0.0]) * n
    arpejo = [
        (0.00, 60, -0.30, 0.28),
        (0.07, 67, -0.15, 0.26),
        (0.14, 72, 0.00, 0.30),
        (0.21, 76, 0.15, 0.30),
        (0.28, 79, -0.15, 0.32),
        (0.36, 83, 0.20, 0.26),
        (0.45, 84, 0.00, 0.42),
    ]
    for t, midi, pan, g in arpejo:
        somar_nota_suave(
            esq, dir_, t, 1.75, midi_para_hz(midi), ganho=g, pan=pan, ataque_s=0.006, decaimento_s=0.72, brilho=0.68
        )
    aplicar_eco_estereo(esq, dir_, 0.18, 0.27, mix=0.25, loop=False)
    salvar_ogg(os.path.join(DIR_SAIDA, "sfx_conclusao.ogg"), esq, dir_, pico_alvo=0.84)


def main() -> None:
    gerar_trilha_sorteio()
    gerar_sfx_inicio()
    gerar_sfx_captura()
    gerar_sfx_conclusao()


if __name__ == "__main__":
    main()
