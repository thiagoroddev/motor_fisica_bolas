"""Gera um mapa de ambiente HDRI (Radiance .hdr equiretangular 1024×512) de estúdio de TV claro.

Uso:
    python3 ferramentas/blender/gerar_estudio_ibl.py [--saida assets/sorteio/estudio_tv_ibl.hdr]

Padrão aberto (Radiance RGBE 32-bit, sem direitos autorais):
- Compatível diretamente com Bevy (via leitor equiretangular → cubemap para GeneratedEnvironmentMapLight),
  Blender, Godot 4, Unreal Engine 5, Unity e Three.js.
- Projetado para realçar acrílico transparente (reflexos especulares brancos nítidos de softboxes),
  aço inox / alumínio escovado (contraste limpo entre painéis claros e faixas arquiteturais do estúdio)
  e bolas de borracha acetinada sem escurecer a leitura dos números.
"""

import math
import os
import struct
import sys

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SAIDA_PADRAO = os.path.join(RAIZ, "assets", "sorteio", "estudio_tv_ibl.hdr")

LARGURA = 512
ALTURA = 256


def smoothstep(edge0: float, edge1: float, x: float) -> float:
    t = max(0.0, min(1.0, (x - edge0) / (edge1 - edge0)))
    return t * t * (3.0 - 2.0 * t)


def softbox_rect(az: float, el: float, az0: float, el0: float, meia_az: float, meia_el: float, borda: float) -> float:
    daz = abs(((az - az0 + math.pi) % (2.0 * math.pi)) - math.pi)
    delv = abs(el - el0)
    fx = 1.0 - smoothstep(meia_az - borda, meia_az + borda, daz)
    fy = 1.0 - smoothstep(meia_el - borda, meia_el + borda, delv)
    return fx * fy


def avaliar_estudio(az: float, el: float) -> tuple[float, float, float]:
    """Avalia a radiância linear RGB em azimute `az` ∈ [-π, π] e elevação `el` ∈ [-π/2, π/2].
    Convenção: az = 0 aponta para +Z (câmera/frente do globo), +π/2 para +X (direita).
    """
    sin_el = math.sin(el)

    # 1. Sala de estúdio de TV claro com contraste real entre painéis luminosos e estrutura/sanca:
    #    esse contraste é o que faz aço inox, alumínio escovado e acrílico brilharem de verdade.
    if sin_el >= 0.0:
        t = sin_el ** 0.70
        r = 0.28 + 0.34 * t
        g = 0.31 + 0.34 * t
        b = 0.36 + 0.32 * t
    else:
        t = (-sin_el) ** 0.60
        # Piso claro-médio acetinado de estúdio (rebote equilibrado sem lavar sombras).
        r = 0.34 - 0.14 * t
        g = 0.33 - 0.14 * t
        b = 0.34 - 0.13 * t

    # Faixas arquiteturais do estúdio (pilares claros e vãos escuros no horizonte → gradiente real no cromo).
    faixa_horizonte = 1.0 - smoothstep(0.03, 0.30, abs(el))
    pilares = 0.5 + 0.5 * math.cos(az * 6.0)
    contraste_parede = 1.0 - faixa_horizonte * (0.72 - 0.52 * (pilares ** 2))
    r *= contraste_parede
    g *= contraste_parede
    b *= contraste_parede

    # 2. Softboxes de estúdio de TV (alta faixa dinâmica concentrada → reflexos brancos nítidos no acrílico e aço).
    # Softbox principal frontal-esquerda (Key quente, alinhado ao key light da cena).
    w_key = softbox_rect(az, el, math.radians(-38.0), math.radians(34.0), math.radians(20.0), math.radians(13.0), math.radians(3.5))
    r += w_key * 13.0
    g += w_key * 12.4
    b += w_key * 11.4

    # Softbox vertical lateral-direita (Fill frio limpo: gera o reflexo curvo clássico no acrílico).
    w_fill = softbox_rect(az, el, math.radians(52.0), math.radians(18.0), math.radians(10.0), math.radians(24.0), math.radians(3.0))
    r += w_fill * 8.5
    g += w_fill * 9.1
    b += w_fill * 10.0

    # Banco de luzes no teto (softbox zenital compacto).
    w_teto = smoothstep(math.radians(64.0), math.radians(76.0), el)
    r += w_teto * 7.0
    g += w_teto * 6.9
    b += w_teto * 6.6

    # Duas faixas de recorte traseiras (Rim lights: destacam bordas do acrílico e aros metálicos).
    w_rim_l = softbox_rect(az, el, math.radians(-130.0), math.radians(22.0), math.radians(14.0), math.radians(12.0), math.radians(3.0))
    w_rim_r = softbox_rect(az, el, math.radians(130.0), math.radians(22.0), math.radians(14.0), math.radians(12.0), math.radians(3.0))
    w_rim = w_rim_l + w_rim_r
    r += w_rim * 9.5
    g += w_rim * 9.9
    b += w_rim * 10.5

    # Sanca quente discreta ao redor do estúdio (toque acolhedor de estúdio de TV).
    w_led = softbox_rect(az, el, math.radians(180.0), math.radians(44.0), math.radians(58.0), math.radians(3.0), math.radians(1.5))
    r += w_led * 4.2
    g += w_led * 3.55
    b += w_led * 2.60

    return (r, g, b)


def rgb_para_rgbe(r: float, g: float, b: float) -> bytes:
    m = max(r, g, b)
    if m < 1e-32:
        return b"\x00\x00\x00\x00"
    mant, exp = math.frexp(m)
    escala = (mant * 256.0) / m
    return bytes((
        min(255, int(r * escala)),
        min(255, int(g * escala)),
        min(255, int(b * escala)),
        min(255, max(0, exp + 128)),
    ))


def gerar(saida: str) -> None:
    os.makedirs(os.path.dirname(saida), exist_ok=True)
    cabecalho = (
        "#?RADIANCE\n"
        "# Studio de TV claro gerado proceduralmente (CC0 / autoral)\n"
        "FORMAT=32-bit_rle_rgbe\n"
        "\n"
        f"-Y {ALTURA} +X {LARGURA}\n"
    ).encode("ascii")

    buf = bytearray(cabecalho)
    for y in range(ALTURA):
        # y = 0 -> topo (+π/2), y = ALTURA-1 -> base (-π/2)
        v = (y + 0.5) / ALTURA
        el = (0.5 - v) * math.pi
        for x in range(LARGURA):
            u = (x + 0.5) / LARGURA
            az = (u - 0.5) * 2.0 * math.pi
            r, g, b = avaliar_estudio(az, el)
            buf.extend(rgb_para_rgbe(r, g, b))

    with open(saida, "wb") as f:
        f.write(buf)
    print(f"[IBL] Gerado {saida} ({LARGURA}x{ALTURA}, {len(buf) / 1024:.1f} KB)")


def main() -> None:
    saida = SAIDA_PADRAO
    if "--saida" in sys.argv:
        i = sys.argv.index("--saida")
        saida = os.path.abspath(os.path.expanduser(sys.argv[i + 1]))
    gerar(saida)


if __name__ == "__main__":
    main()
