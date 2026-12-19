// E11 · TASK-SPIKE-028: estatísticas da rodada medida, no registro comum (benchmark/esquema/registro.schema.json, v1).
// As mesmas contas da Godot (benchmark/engines/godot/projeto/medida.gd) e do Bevy.
#pragma once

#include "CoreMinimal.h"
#include "Dom/JsonObject.h"
#include "Dom/JsonValue.h"

namespace E11Medida
{
	/** Arredonda para o múltiplo de Casas (0,01; 0,1; 1). */
	double Arred(double V, double Casas);

	/** {medio, pico} ou null quando a série está vazia. */
	TSharedPtr<FJsonValue> MediaPico(const TArray<double>& V, double Casas);

	/**
	 * Estatísticas de uma série de quadros em ms: quadros, segundos, fps médio, mediana, 1% e 0,1% baixos
	 * (1000 / média dos quadros mais longos), pior quadro, menor FPS numa janela de 5 s e engasgos (> 16,7 e
	 * > 33,3 ms).
	 */
	TSharedPtr<FJsonObject> Estatisticas(const TArray<double>& Ms);

	/** Pico de memória do processo em MB (VmHWM do /proc/self/status no Linux); negativo se não houver. */
	double PicoProcessoMb();
}
