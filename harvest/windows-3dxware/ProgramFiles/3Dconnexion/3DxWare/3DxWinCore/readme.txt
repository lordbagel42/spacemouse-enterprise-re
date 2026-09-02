
3DxWinCore Version 17.9.13

March 25, 2026
Windows 10 version 2004 or newer (64-bit only)
Windows 11


IMPORTANT - PLEASE READ :
--------------------------------------------------------------------------------
Users MUST have administrative privileges to install 3DxWare.
--------------------------------------------------------------------------------

SUPPORTED DEVICES

This version of the driver supports the following USB-only devices:
Keyboard Pro, Numpad Pro,
SpaceMouse Pro, SpaceMouse Wireless, SpaceMouse Pro Wireless,
CadMouse, SpaceMouse Enterprise, CadMouse Wireless, SpaceMouse Compact, SpaceMouse Module,
CadMouse Pro Wireless, CadMouse Pro Wireless Left, CadMouse Compact Wireless,
CadMouse Compact, CadMouse Pro.

The following languages are supported: Chinese, English, French, German and Japanese.


PRODUCTS IN EXTENDED SUPPORT PERIOD

The following devices are in the extended support period:
SpaceNavigator, SpaceNavigator for Notebooks, SpacePilot Pro.


INSTALLATION

Log into the system as a user with administrative privileges.  Then, run the
Setup program found with the 3DxWare distribution.

If installing using MSI packages, the following two public properties are available.

Property CLEANSETTINGS: setting this property to value 1 (one) will configure the
driver to delete its respective user settings upon driver start after installation.
The user settings are deleted once when the driver is started in each separate user
session. The property is set to 0 (zero) by default (user settings not deleted).
Example: msiexec /i 3DxWinCore64.msi CLEANSETTINGS=1

Property AUTOCHECKFORUPDATES: setting the property to value 0 (zero) configures the
driver to not attempt to check if a new version of the 3Dconnexion software is 
available. The user can re-enable the automatic check by ticking the corresponding
option on the 3Dconnexion Settings "About" panel. The property is set to value 1
(one) by default (automatic check is available upon driver start).
Example: msiexec /i 3DxWinCore64.msi AUTOCHECKUPDATES=0


RELEASE NOTES

The following program files will be installed on your system after installation
is completed:

The 3DxWare Driver (3DxService.exe)
This program establishes the communication between the 3D Motion Controller
and the applications.

3DxSmartUi.exe
This is the profile editor GUI program.

Demos
This release includes: Jet, Puzzle, Chicken and Cube3D (jet.exe,
puzzle.exe, chicken.exe and cube3d.exe). Use these demos to practice using the 3D
motion control device.


UPDATED/FIXED IN THIS RELEASE

For change information, please refer to the Release Notes documentation 
available with software downloads at:

http://www.3dconnexion.com/support


THIRD-PARTY SOFTWARE CREDITS

- vvvv SVG.NET
This software uses the "SVG Renderer Library" (https://github.com/vvvv/SVG), a
public fork of the C# SVG rendering library on codeplex https://svg.codeplex.com/.
The "SVG Renderer Library" is licensed under the terms of the Microsoft Public
License (https://opensource.org/licenses/MS-PL).


TECHNICAL SUPPORT

See the on-line help (or www.3Dconnexion.com/support) for the most up-to-date
information on technical support.


Copyright (c) 1995-2026 3Dconnexion.  All rights reserved.
