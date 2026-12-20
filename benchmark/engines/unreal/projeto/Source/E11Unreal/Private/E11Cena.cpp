#include "E11Cena.h"

#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "Serialization/JsonReader.h"
#include "Serialization/JsonSerializer.h"

namespace E11
{
	FString PastaDados()
	{
		return FPaths::Combine(FPaths::ProjectContentDir(), TEXT("E11Dados"));
	}

	TSharedPtr<FJsonObject> LerJson(const FString& Relativo)
	{
		FString Texto;
		if (!FFileHelper::LoadFileToString(Texto, *FPaths::Combine(PastaDados(), Relativo)))
		{
			UE_LOG(LogTemp, Error, TEXT("E11: falta %s em %s"), *Relativo, *PastaDados());
			return nullptr;
		}
		TSharedPtr<FJsonObject> Raiz;
		FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(Texto), Raiz);
		return Raiz;
	}

	TArray<TSharedPtr<FJsonValue>> LerJsonLista(const FString& Relativo)
	{
		FString Texto;
		TArray<TSharedPtr<FJsonValue>> Lista;
		if (FFileHelper::LoadFileToString(Texto, *FPaths::Combine(PastaDados(), Relativo)))
		{
			FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(Texto), Lista);
		}
		return Lista;
	}

	FVector Vec3(const TSharedPtr<FJsonObject>& O, const FString& Campo, const FVector& Padrao)
	{
		const TArray<TSharedPtr<FJsonValue>>* A = nullptr;
		if (!O.IsValid() || !O->TryGetArrayField(Campo, A) || A->Num() < 3)
		{
			return Padrao;
		}
		return FVector((*A)[0]->AsNumber(), (*A)[1]->AsNumber(), (*A)[2]->AsNumber());
	}

	FQuat Quat4(const TSharedPtr<FJsonObject>& O, const FString& Campo)
	{
		const TArray<TSharedPtr<FJsonValue>>* A = nullptr;
		if (!O.IsValid() || !O->TryGetArrayField(Campo, A) || A->Num() < 4)
		{
			return FQuat::Identity;
		}
		return FQuat((*A)[0]->AsNumber(), (*A)[1]->AsNumber(), (*A)[2]->AsNumber(), (*A)[3]->AsNumber());
	}

	double Num(const TSharedPtr<FJsonObject>& O, const FString& Campo, double Padrao)
	{
		double V = Padrao;
		return O.IsValid() && O->TryGetNumberField(Campo, V) ? V : Padrao;
	}

	TArray<FNoGltf> LerNos(const FString& Arquivo)
	{
		TArray<FNoGltf> Nos;
		for (const TSharedPtr<FJsonValue>& V : LerJsonLista(Arquivo))
		{
			const TSharedPtr<FJsonObject> O = V->AsObject();
			FNoGltf N;
			N.Nome = O->GetStringField(TEXT("nome"));
			O->TryGetStringField(TEXT("malha"), N.Malha);
			O->TryGetStringField(TEXT("pai"), N.Pai);
			N.T = Vec3(O, TEXT("t"));
			N.R = Quat4(O, TEXT("r"));
			N.S = Vec3(O, TEXT("s"), FVector::OneVector);
			Nos.Add(MoveTemp(N));
		}
		return Nos;
	}
}
