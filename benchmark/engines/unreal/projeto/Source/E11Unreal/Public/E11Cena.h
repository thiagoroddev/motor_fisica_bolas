// E11 · TASK-SPIKE-028: dados da cena (JSONs do E2 e do contrato) e a conversão glTF → Unreal.
#pragma once

#include "CoreMinimal.h"
#include "Dom/JsonObject.h"

namespace E11
{
	/** Índice da primeira bola no quadro de estado v1 e quantos números por bola (posição + quaternion). */
	constexpr int32 QuadroBolas = 14;
	constexpr int32 PorBola = 7;
	constexpr int32 BolasPorGlobo = 60;
	/** Distância entre globos vizinhos no eixo X do glTF (metros), a mesma da Unity e da Godot. */
	constexpr double EspacamentoGlobosM = 1.02;

	// glTF (destro, Y para cima, metros) → Unreal (canhoto, Z para cima, centímetros), a mesma troca do importador
	// Interchange (GLTFCore/Private/GLTF/ConversionUtilities.h): posição (x, z, y), quaternion (-x, -z, -y, w).
	inline FVector Pos(double X, double Y, double Z) { return FVector(X, Z, Y) * 100.0; }
	inline FVector Pos(const FVector& G) { return Pos(G.X, G.Y, G.Z); }
	inline FQuat Rot(double X, double Y, double Z, double W) { return FQuat(-X, -Z, -Y, W); }
	inline FQuat Rot(const FQuat& G) { return Rot(G.X, G.Y, G.Z, G.W); }
	inline FVector Escala(const FVector& G) { return FVector(G.X, G.Z, G.Y); }
	/** Direção (sem a escala de metros para centímetros). */
	inline FVector Dir(const FVector& G) { return FVector(G.X, G.Z, G.Y); }

	/** Lê um JSON de Content/E11Dados (copiado pelo preparar.mjs; fora do .pak). Nulo se faltar. */
	TSharedPtr<FJsonObject> LerJson(const FString& Relativo);
	/** Idem para um JSON cuja raiz é uma lista. */
	TArray<TSharedPtr<FJsonValue>> LerJsonLista(const FString& Relativo);
	FString PastaDados();

	FVector Vec3(const TSharedPtr<FJsonObject>& O, const FString& Campo, const FVector& Padrao = FVector::ZeroVector);
	FQuat Quat4(const TSharedPtr<FJsonObject>& O, const FString& Campo);
	double Num(const TSharedPtr<FJsonObject>& O, const FString& Campo, double Padrao = 0.0);

	/** Um nó do glTF (globo_nos.json / estudio_nos.json, gerados pelo preparar.mjs), em eixos do glTF. */
	struct FNoGltf
	{
		FString Nome;
		FString Malha;
		FString Pai;
		FVector T = FVector::ZeroVector;
		FQuat R = FQuat::Identity;
		FVector S = FVector::OneVector;
	};
	TArray<FNoGltf> LerNos(const FString& Arquivo);
}
