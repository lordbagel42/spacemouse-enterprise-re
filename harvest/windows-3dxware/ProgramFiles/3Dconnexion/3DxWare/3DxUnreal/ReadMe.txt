
3Dconnexion Plugin for Unreal Editor (3DxUnreal)


1. SUMMARY
----------
This plugin adds 2D and 3D mouse navigation features to the "Editor" application of Epic Games' Unreal Engine. Additionally, the plugin exports a categorized list of Unreal Editor commands that can be assigned to a device button in the 3Dconnexion driver configuration panel.


2. REQUIREMENTS
---------------
Operating system: Microsoft Windows and Apple macOS.

Input device: version 10.7.0 or newer of 3Dconnexion 3DxWare 10 for Windows, version 10.8.4 of 3DxWare 10 for macOS and a supported 3Dconnexion device.

Application:
- Versions 4.23 to 4.27 and 5.0 to 5.3 of Epic Games Unreal Editor for Windows.
- Versions 4.27 and 5.0 to 5.3 of Epic Games Unreal Editor for macOS.

Note: 3Dconnexion Plugin for Unreal Editor 5.4 and later is available to download from the Fab marketplace.


3. MANUAL INSTALLATION ON WINDOWS
---------------------------------
If the automatic plugin installation is disabled or otherwise unavailable, the following instructions describe the process of manually installing the required plugin files.

Ensure the required software (driver and "3DxUnreal" plugin) is installed and the 3Dconnexion device is connected.

Exit Unreal Editor, go to the plugin installation folder (see note below) and copy the "3Dconnexion" directory for the corresponding Unreal Engine version (and all its contents) to the following location:

Unreal Engine 4.x:
  "Plugins" sub-directory of the Engine's installation directory.
 
Unreal Engine 5.x:
  "Plugins/Marketplace" sub-directory of the Engine's installation directory.
  It may be necessary to create the "Marketplace" sub-directory if it is not present.
  
Note: on Windows, the plugin default installation directory is C:\Program Files\3Dconnexion\3DxWare\3DxUnreal

Example, to manually install the plugin for Unreal Editor 4.27, copy the directory (and all its contents):
<Plugin installation>\Plugins\4.27\3Dconnexion

to:
<Epic Games installation>\UE_4.27\Engine\Plugins\3Dconnexion

For Unreal Engine 5.0, copy the directory (and all its contents):
<Plugin installation>\Plugins\5.0\3Dconnexion

to:
<Epic Games installation>\UE_5.0\Engine\Plugins\Marketplace\3Dconnexion

After copying the directory, start Unreal Editor and confirm if the plugin is enabled in the "Plugins" panel (menu Edit > "Plugins...") under the "Input Devices" category. Restart Unreal Editor if prompted.


4. ABOUT 3DCONNEXION
--------------------
Web site: http://www.3Dconnexion.com/


5. COPYRIGHT NOTICE
-------------------
Copyright © 3Dconnexion. All rights reserved.