#include "ConferirNucleoCommandlet.h"

#include "FisicaNativa.h"
#include "HAL/PlatformProcess.h"
#include "HAL/PlatformTime.h"
#include "Misc/Parse.h"

DEFINE_LOG_CATEGORY_STATIC(LogE11Nucleo, Log, All);

int32 UConferirNucleoCommandlet::Main(const FString& Params)
{
	const int32 Casos = static_cast<int32>(nn_referencia_quantos());
	int32 Globos = 7;
	FParse::Value(*Params, TEXT("globos="), Globos);
	Globos = FMath::Clamp(Globos, 1, FMath::Min(Casos, E11::MaxSlots));

	const double Inicio = FPlatformTime::Seconds();
	for (int32 Slot = 0; Slot < Globos; ++Slot)
	{
		const uint32 Bolas = nn_iniciar_slot(Slot, E11::SementeDoSlot(Slot), 0.0);
		if (Bolas == 0)
		{
			UE_LOG(LogE11Nucleo, Error, TEXT("slot %d: a thread da física não iniciou"), Slot);
			nn_encerrar_todos();
			return 2;
		}
	}

	// A thread de cada slot calcula o sorteio inteiro sozinha; aqui só se espera o estado 2 (calculado).
	const double Limite = 600.0;
	bool bTodos = false;
	while (!bTodos && FPlatformTime::Seconds() - Inicio < Limite)
	{
		FPlatformProcess::Sleep(0.25f);
		bTodos = true;
		for (int32 Slot = 0; Slot < Globos; ++Slot)
		{
			bTodos &= nn_estado_slot(Slot) == 2;
		}
	}

	int32 Iguais = 0;
	for (int32 Slot = 0; Slot < Globos; ++Slot)
	{
		const E11::FMetricasFisica M = E11::MetricasSlot(Slot);
		const FString Obtido = E11::DigestHex(nn_digest_final_slot(Slot));
		const FString Esperado = E11::DigestHex(nn_referencia_esperado(Slot));
		const bool bIgual = !Obtido.IsEmpty() && Obtido == Esperado;
		Iguais += bIgual ? 1 : 0;
		UE_LOG(LogE11Nucleo, Display, TEXT("slot %d semente %llu: digest %s, esperado %s %s · %d bolas, %.1f s simulados, r %.3f"),
			Slot, static_cast<unsigned long long>(E11::SementeDoSlot(Slot)),
			Obtido.IsEmpty() ? TEXT("(não terminou)") : *Obtido, *Esperado, bIgual ? TEXT("= referência") : TEXT("≠ REFERÊNCIA"),
			M.Bolas, M.CalculadoS, M.R);
	}
	nn_encerrar_todos();

	UE_LOG(LogE11Nucleo, Display, TEXT("E11 conferir núcleo: %d de %d digests iguais em %.1f s"),
		Iguais, Globos, FPlatformTime::Seconds() - Inicio);
	return Iguais == Globos ? 0 : 1;
}
