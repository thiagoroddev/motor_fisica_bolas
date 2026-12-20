// E11 · TASK-SPIKE-028: acesso do Unreal ao nucleo_nativo (ABI C multi-globo).
//
// A biblioteca calcula cada sorteio numa thread própria; quem chama é só a thread de jogo. Os quadros vêm em
// unidades SI e nos eixos do núcleo (Y para cima, metros); a conversão para o Unreal (Z para cima, centímetros)
// é de quem desenha.
#pragma once

#include "CoreMinimal.h"
#include "nucleo_nativo.h"

namespace E11
{
	/** Quantidade máxima de globos (slots) que a ABI aceita. */
	constexpr int32 MaxSlots = 10;

	/** Métricas de um slot, na ordem de NN_M_*. */
	struct FMetricasFisica
	{
		double CalculadoS = 0.0;
		double CustoS = 0.0;
		double R = 0.0;
		int64 Quadros = 0;
		int64 Esperas = 0;
		bool bFim = false;
		int32 Bolas = 0;
		int32 QuadroLen = 0;
	};

	/** Digest de 64 bits em hexadecimal de 16 dígitos, como o registro v1 grava. Vazio quando 0. */
	inline FString DigestHex(uint64 Digest)
	{
		return Digest == 0 ? FString() : FString::Printf(TEXT("%016llx"), static_cast<unsigned long long>(Digest));
	}

	inline FMetricasFisica MetricasSlot(uint32 Slot)
	{
		double Buf[NN_M_QUANTAS] = {};
		FMetricasFisica M;
		if (nn_metricas_slot(Slot, Buf, NN_M_QUANTAS) < NN_M_QUANTAS)
		{
			return M;
		}
		M.CalculadoS = Buf[NN_M_CALCULADO_S];
		M.CustoS = Buf[NN_M_CUSTO_S];
		M.R = Buf[NN_M_R];
		M.Quadros = static_cast<int64>(Buf[NN_M_QUADROS]);
		M.Esperas = static_cast<int64>(Buf[NN_M_ESPERAS]);
		M.bFim = Buf[NN_M_FIM] > 0.5;
		M.Bolas = static_cast<int32>(Buf[NN_M_BOLAS]);
		M.QuadroLen = static_cast<int32>(Buf[NN_M_QUADRO_LEN]);
		return M;
	}

	/** O globo k roda o caso de referência k do núcleo (contrato v4, medida.semente_por_globo). */
	inline uint64 SementeDoSlot(uint32 Slot)
	{
		const uint32 Quantos = nn_referencia_quantos();
		return Quantos == 0 ? Slot + 1 : nn_referencia_semente(FMath::Min(Slot, Quantos - 1));
	}
}
