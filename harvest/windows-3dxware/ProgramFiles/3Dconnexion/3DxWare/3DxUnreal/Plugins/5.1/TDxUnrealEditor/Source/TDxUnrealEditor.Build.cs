// Copyright 3Dconnexion. All rights reserved.

using UnrealBuildTool;
using System.IO;

public class TDxUnrealEditor : ModuleRules
{
	public TDxUnrealEditor(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs;

		PublicDependencyModuleNames.AddRange(
			new string[]
			{
				"Core",
				"Projects",
				"MainFrame",
				"LevelEditor",
				"UnrealEd",
				"LandscapeEditor",
			}
			);


		PrivateDependencyModuleNames.AddRange(
			new string[]
			{
				"ApplicationCore",
				"CoreUObject",
				"Engine",
				"InputCore",
				"Slate",
				"SlateCore",
				"InputDevice",
			}
			);

		if (Target.Version.MajorVersion >= 5)
		{
			PrivateDependencyModuleNames.Add("EditorFramework");
		}
	}
}
