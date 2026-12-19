using UnrealBuildTool;

public class E11UnrealTarget : TargetRules
{
	public E11UnrealTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Game;
		DefaultBuildSettings = BuildSettingsVersion.Latest;
		IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
		ExtraModuleNames.AddRange(new[] { "E11Unreal", "E11Shaders" });
	}
}
