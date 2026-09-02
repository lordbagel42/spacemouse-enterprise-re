Part E — SDK / navlib reference: NOT AVAILABLE on this machine.

Searched C:\Program Files\3Dconnexion\ and C:\Program Files (x86)\3Dconnexion\:
  - No navlib SDK headers/docs (no navlib*.h, no "3DxWare SDK" folder, no siapp headers).
  - Only the runtime driver is installed, plus end-user device PDF manuals and a Unity plugin.

Vendor files deliberately NOT committed here (copyrighted, no functional RE value; left in place
on disk for reference):
  - C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\en-US\Manual_3Dconnexion-SpaceMouse-Enterprise.pdf
  - C:\Program Files\3Dconnexion\3DxWare\3DxUnity3D\src\Documentation~\3DxUnity3D.md

The motion-model contract (Q1/Q3/Q4) was therefore established from the wire behaviour itself
(see FINDINGS.md), which is authoritative for what Onshape actually receives. navlib's documented
semantics — view.affine is the camera POSE (camera-to-world), transactions bracket updates — are
consistent with the captured frames.
