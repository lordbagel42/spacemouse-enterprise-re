                                  3DxNX
                                    *
                          3Dconnexion Plug-in for NX
                          ==========================



IMPORTANT:
----------


* Loading the plug-in

 - First use of the plug-in:
   i) In order to use the 3DxConnexion device, you must make sure that 3DxWare/Xdriver is running;
  ii) Start NX.

 NX automatically loads the 3DxNX.men, 3DxNXpopup.men etc. customizations which creates shortcuts for a number of views. These are required by 3DxWare for the enhanced 
 SpacePilot and SpaceMouse view features.
 
* Environment variables (set in the system environment) needed to find and load the 3DxNX library and UI files:
   
  ·  UGII_3DCONNEXION_DIR   – used to find the localization and bitmaps used in the UI.
                              this also points to the base of the x64 ui customizations
  ·  UGII_3DCONNEXION_DIR32 – used to find the x86 ui customizations 


The following only applies to NX 10.0.0 or earlier. In NX 10.0.1 and later the entries will be in the defaults for NX, however, the latter can be 
overwritten by adding similar entries to the files mentioned below.

* Environment variables (set in the NX ugii_env.dat file) needed to find and load the 3DxNX library (this only apples to NX 10.0.0 and earlier)

  ·  UGII_3DCONNEXION_LIBRARY – defines the full path to the 3DxNX library that implements the 3D device’s button action interface.
                                For x64 NX installations this set as
                                UGII_3DCONNEXION_LIBRARY=${UGII_3DCONNEXION_DIR}\${UGII_VERSION}\startup\3DxNX.dll
                                For win32 NX installations this set as
                                UGII_3DCONNEXION_LIBRARY=${UGII_3DCONNEXION_DIR32}\${UGII_VERSION}\startup\3DxNX.dll

* Entries added to the NX custom_dirs.dat file needed to find and load the UI files  (this only apples to NX 10.0.0 and earlier)

  ·  $UGII_3DCONNEXION_DIR/$UGII_VERSION – added in NX x64 versions
  ·  $UGII_3DCONNEXION_DIR32/$UGII_VERSION – added in NX win32 versions


 Without having these environment variables set properly prior to running NX, the 3DxNX files will not be found or loaded correctly.
 For a local installation of NX, these will be normally correctly set by the installer.



1. CHANGES FROM PREVIOUS VERSIONS
---------------------------------
For change information, please refer to the "Release Notes" documentation available with software downloads at http://www.3dconnexion.com/support.


2. USING 3DxNX
------------------

 We highly recommend that newcomers to 3Dconnexion devices reduce the sensitivity of the device
 and possibly even activate the dominant axis filter in the 3DxWare driver control panel (found in the system tray).
 Before making changes here, please insure that the 3DxWare control panel is displaying "Unigraphics NX Configuration" as the active
 configuration.
 
 
3. TROUBLESHOOTING
------------------

 All of us at 3Dconnexion are committed to providing you, our customers, with a positive experience and outstanding customer support.

 In case of problems or questions regarding this 3Dconnexion plug-in, please contact one of our 3Dconnexion Support Representatives. 
 We’re here to help! We welcome your feedback so that we may continue to improve our products and our services.

 Web site: http://www.3dconnexion.com
 Support: http://www.3dconnexion.com/support


4. YOUR FEEDBACK
----------------

 3Dconnexion would like to express our appreciation for your interest in using our 3D input devices.
 We are waiting for your feedback on this version: what is missing, 
 what is working well, and what is not, if settings are useful or not  .....
 Feel free to contact us.

 The Development Team

 Copyright © 2000 - 2015 3Dconnexion. All rights reserved.
