// E11 · TASK-SPIKE-028: estatísticas da rodada medida (ver E11Medida.h).
#include "E11Medida.h"

#include "HAL/PlatformMemory.h"

namespace E11Medida
{
	double Arred(double V, double Casas)
	{
		return Casas > 0.0 ? FMath::RoundToDouble(V / Casas) * Casas : V;
	}

	TSharedPtr<FJsonValue> MediaPico(const TArray<double>& V, double Casas)
	{
		if (V.Num() == 0) return MakeShared<FJsonValueNull>();
		double Soma = 0.0, Pico = 0.0;
		for (double X : V)
		{
			Soma += X;
			Pico = FMath::Max(Pico, X);
		}
		TSharedPtr<FJsonObject> O = MakeShared<FJsonObject>();
		O->SetNumberField(TEXT("medio"), Arred(Soma / V.Num(), Casas));
		O->SetNumberField(TEXT("pico"), Arred(Pico, Casas));
		return MakeShared<FJsonValueObject>(O);
	}

	static double Baixo(const TArray<double>& Ordenados, double Fracao)
	{
		const int32 N = FMath::Max(1, FMath::CeilToInt(Ordenados.Num() * Fracao));
		double Soma = 0.0;
		for (int32 I = 0; I < N; ++I) Soma += Ordenados[Ordenados.Num() - 1 - I];
		return Arred(1000.0 / (Soma / N), 0.1);
	}

	static double Minimo5s(const TArray<double>& V)
	{
		// Menor FPS médio numa janela deslizante de 5 s de quadros consecutivos.
		double Soma = 0.0;
		for (double X : V) Soma += X;
		if (Soma < 5000.0) return Arred(V.Num() / (Soma / 1000.0), 0.1);
		double Minimo = TNumericLimits<double>::Max();
		int32 Ini = 0;
		double Janela = 0.0;
		for (int32 Fim = 0; Fim < V.Num(); ++Fim)
		{
			Janela += V[Fim];
			while (Janela - V[Ini] >= 5000.0)
			{
				Janela -= V[Ini];
				++Ini;
			}
			if (Janela >= 5000.0) Minimo = FMath::Min(Minimo, (Fim - Ini + 1) / (Janela / 1000.0));
		}
		return Arred(Minimo, 0.1);
	}

	TSharedPtr<FJsonObject> Estatisticas(const TArray<double>& Ms)
	{
		TSharedPtr<FJsonObject> O = MakeShared<FJsonObject>();
		double Soma = 0.0;
		int32 E16 = 0, E33 = 0;
		for (double X : Ms)
		{
			Soma += X;
			E16 += X > 1000.0 / 60.0;
			E33 += X > 1000.0 / 30.0;
		}
		TArray<double> Ordenados = Ms;
		Ordenados.Sort();
		const bool bTem = Ordenados.Num() > 0 && Soma > 0.0;
		O->SetNumberField(TEXT("quadros"), Ms.Num());
		O->SetNumberField(TEXT("segundos"), Arred(Soma / 1000.0, 0.01));
		O->SetNumberField(TEXT("fps_medio"), bTem ? Arred(Ms.Num() / (Soma / 1000.0), 0.1) : 0.0);
		O->SetNumberField(TEXT("mediana_ms"), bTem ? Arred(Ordenados[Ordenados.Num() / 2], 0.01) : 0.0);
		O->SetNumberField(TEXT("fps_1pct_baixo"), bTem ? Baixo(Ordenados, 0.01) : 0.0);
		O->SetNumberField(TEXT("fps_01pct_baixo"), bTem ? Baixo(Ordenados, 0.001) : 0.0);
		O->SetNumberField(TEXT("pior_quadro_ms"), bTem ? Arred(Ordenados.Last(), 0.01) : 0.0);
		O->SetNumberField(TEXT("fps_minimo_5s"), bTem ? Minimo5s(Ms) : 0.0);
		O->SetNumberField(TEXT("engasgos_16ms"), E16);
		O->SetNumberField(TEXT("engasgos_33ms"), E33);
		return O;
	}

	double PicoProcessoMb()
	{
		const uint64 Pico = FPlatformMemory::GetStats().PeakUsedPhysical;
		return Pico > 0 ? Arred(Pico / 1048576.0, 0.1) : -1.0;
	}
}
