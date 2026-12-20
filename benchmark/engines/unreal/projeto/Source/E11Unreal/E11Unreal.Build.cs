using System.IO;
using UnrealBuildTool;

public class E11Unreal : ModuleRules
{
	public E11Unreal(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PublicDependencyModuleNames.AddRange(new[] { "Core", "CoreUObject", "Engine", "InputCore", "Json", "RenderCore", "RHI", "Slate", "SlateCore" });

		// Física do sorteio: nucleo_nativo (Rust, ABI C multi-globo), o mesmo da Unity e da Godot.
		// O cabeçalho vem direto do repositório; a .so é copiada pelo preparar.mjs para ThirdParty/ (fora do git).
		PublicIncludePaths.Add(Path.GetFullPath(Path.Combine(ModuleDirectory, "../../../../../nucleo_nativo/include")));
		if (Target.Platform == UnrealTargetPlatform.Linux)
		{
			string So = Path.GetFullPath(Path.Combine(ModuleDirectory, "../../ThirdParty/NucleoNativo/Linux/libnucleo_nativo.so"));
			PublicAdditionalLibraries.Add(So);
			// Vai ao lado do executável; o rpath ${ORIGIN} do UBT o acha (a .so tem soname, ver preparar.mjs).
			RuntimeDependencies.Add("$(BinaryOutputDir)/libnucleo_nativo.so", So);
		}
	}
}
