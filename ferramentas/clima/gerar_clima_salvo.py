"""Grava em cada cidade do catálogo do sorteio o clima salvo: médias históricas reais do Open-Meteo.

Uso:
    python3 ferramentas/clima/gerar_clima_salvo.py

Para cada cidade de `assets/sorteio/localidades_base.json`, consulta:
- Open-Meteo Histórico (reanálise ERA5), médias diárias de 2024: temperatura a 2 m, umidade
  relativa e pressão de superfície;
- Open-Meteo Qualidade do Ar (modelo CAMS), médias horárias de 2024: PM2.5, PM10 e poeira.

E grava o bloco `clima_salvo` da cidade, usado pelo modo `--sorteio` quando o clima ao vivo não
responde (`TASK-RF-048`). Sem chave de API. Um ano por cidade porque o plano gratuito conta
consulta longa como várias chamadas (600 por minuto, 5.000 por hora); ao receber 429, o script
espera e tenta de novo; em falha de rede, tenta de novo mais cedo. Grava o catálogo a cada cidade
e, se for interrompido, retoma pulando as cidades que já têm clima salvo do mesmo período.
"""

from __future__ import annotations

import json
import os
import time
import urllib.error
import urllib.parse
import urllib.request

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
CATALOGO = os.path.join(RAIZ, "assets", "sorteio", "localidades_base.json")

URL_HISTORICO = "https://archive-api.open-meteo.com/v1/archive"
URL_QUALIDADE_DO_AR = "https://air-quality-api.open-meteo.com/v1/air-quality"
PERIODO_CLIMA = ("2024-01-01", "2024-12-31")
PERIODO_AR = ("2024-01-01", "2024-12-31")
FONTE = "Open-Meteo: ERA5 (temperatura, umidade, pressão) e CAMS (PM2.5, PM10, poeira)"
PERIODO = "2024"
PAUSA_ENTRE_CONSULTAS_S = 0.3
ESPERA_APOS_LIMITE_S = 65
ESPERA_APOS_FALHA_DE_REDE_S = 10
# Cobre a virada do limite por hora (5.000 chamadas) sem intervenção.
TENTATIVAS = 70
ORDEM_DOS_CAMPOS = ["pais", "codigo_pais", "estado", "uf", "cidade", "lat", "lon", "altitude_m", "clima_salvo"]


def consultar(url: str, parametros: dict[str, str]) -> dict:
    endereco = f"{url}?{urllib.parse.urlencode(parametros)}"
    for tentativa in range(1, TENTATIVAS + 1):
        try:
            with urllib.request.urlopen(endereco, timeout=30) as resposta:
                return json.load(resposta)
        except urllib.error.HTTPError as erro:
            if erro.code != 429 or tentativa == TENTATIVAS:
                raise
            motivo = erro.read().decode("utf-8", "replace")[:120]
            print(f"    429 {motivo}; esperando {ESPERA_APOS_LIMITE_S} s ({tentativa}/{TENTATIVAS})", flush=True)
            time.sleep(ESPERA_APOS_LIMITE_S)
        except (urllib.error.URLError, TimeoutError) as erro:
            if tentativa == TENTATIVAS:
                raise
            print(f"    falha de rede ({erro}); nova tentativa em {ESPERA_APOS_FALHA_DE_REDE_S} s", flush=True)
            time.sleep(ESPERA_APOS_FALHA_DE_REDE_S)
    raise AssertionError("inalcançável: o laço retorna ou relança")


def media(valores: list[float | None], nome: str, cidade: str) -> float:
    validos = [v for v in valores if v is not None]
    if not validos:
        raise ValueError(f"{cidade}: a API não devolveu nenhum valor de {nome}")
    return sum(validos) / len(validos)


def clima_salvo(cidade: dict) -> dict:
    local = {"latitude": str(cidade["lat"]), "longitude": str(cidade["lon"])}
    nome = cidade["cidade"]
    diario = consultar(
        URL_HISTORICO,
        local
        | {
            "start_date": PERIODO_CLIMA[0],
            "end_date": PERIODO_CLIMA[1],
            "daily": "temperature_2m_mean,relative_humidity_2m_mean,surface_pressure_mean",
            "timezone": "UTC",
        },
    )["daily"]
    time.sleep(PAUSA_ENTRE_CONSULTAS_S)
    horario = consultar(
        URL_QUALIDADE_DO_AR,
        local | {"start_date": PERIODO_AR[0], "end_date": PERIODO_AR[1], "hourly": "pm2_5,pm10,dust"},
    )["hourly"]
    time.sleep(PAUSA_ENTRE_CONSULTAS_S)
    return {
        "temperatura_c": round(media(diario["temperature_2m_mean"], "temperatura", nome), 1),
        "umidade_pct": round(media(diario["relative_humidity_2m_mean"], "umidade", nome), 1),
        "pressao_sup_hpa": round(media(diario["surface_pressure_mean"], "pressão", nome), 1),
        "pm2_5_ug_m3": round(media(horario["pm2_5"], "PM2.5", nome), 1),
        "pm10_ug_m3": round(media(horario["pm10"], "PM10", nome), 1),
        "poeira_ug_m3": round(media(horario["dust"], "poeira", nome), 1),
        "periodo": PERIODO,
        "fonte": FONTE,
    }


def linha_json(cidade: dict) -> str:
    ordenada = {campo: cidade[campo] for campo in ORDEM_DOS_CAMPOS if campo in cidade}
    return "  " + json.dumps(ordenada, ensure_ascii=False)


def gravar(cidades: list[dict]) -> None:
    with open(CATALOGO, "w", encoding="utf-8") as arquivo:
        arquivo.write("[\n" + ",\n".join(linha_json(c) for c in cidades) + "\n]\n")


def main() -> None:
    with open(CATALOGO, encoding="utf-8") as arquivo:
        cidades = json.load(arquivo)
    for indice, cidade in enumerate(cidades, start=1):
        if cidade.get("clima_salvo", {}).get("periodo") == PERIODO:
            continue
        cidade["clima_salvo"] = clima_salvo(cidade)
        gravar(cidades)
        c = cidade["clima_salvo"]
        print(
            f"[{indice:2d}/{len(cidades)}] {cidade['cidade']}, {cidade['uf']}: "
            f"{c['temperatura_c']} °C · {c['umidade_pct']}% · {c['pressao_sup_hpa']} hPa · PM10 {c['pm10_ug_m3']}",
            flush=True,
        )


if __name__ == "__main__":
    main()
