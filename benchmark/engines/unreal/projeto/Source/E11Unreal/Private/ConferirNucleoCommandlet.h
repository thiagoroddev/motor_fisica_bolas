// E11 · TASK-SPIKE-028: microteste da ponte C++ → nucleo_nativo.
#pragma once

#include "Commandlets/Commandlet.h"
#include "ConferirNucleoCommandlet.generated.h"

/**
 * Roda os casos de referência 0..N-1 em paralelo, um por slot, pela mesma ABI que o jogo usa, e confere o digest
 * final de cada um contra o esperado do núcleo. Sai com 0 só se todos baterem.
 *
 *   UnrealEditor-Cmd E11Unreal.uproject -run=ConferirNucleo [-globos=7]
 */
UCLASS()
class UConferirNucleoCommandlet : public UCommandlet
{
	GENERATED_BODY()

public:
	virtual int32 Main(const FString& Params) override;
};
