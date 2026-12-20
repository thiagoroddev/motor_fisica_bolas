// E11 · TASK-SPIKE-028: modo de jogo do benchmark; sem pawn, a vista é a câmera do AE11Principal.
#pragma once

#include "CoreMinimal.h"
#include "GameFramework/GameModeBase.h"
#include "E11GameMode.generated.h"

UCLASS()
class AE11GameMode : public AGameModeBase
{
	GENERATED_BODY()

public:
	AE11GameMode();
	virtual void StartPlay() override;
};
