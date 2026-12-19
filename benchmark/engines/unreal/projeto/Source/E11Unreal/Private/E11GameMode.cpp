#include "E11GameMode.h"

#include "E11Principal.h"
#include "Engine/World.h"

AE11GameMode::AE11GameMode()
{
	DefaultPawnClass = nullptr;
}

void AE11GameMode::StartPlay()
{
	Super::StartPlay();
	GetWorld()->SpawnActor<AE11Principal>();
}
