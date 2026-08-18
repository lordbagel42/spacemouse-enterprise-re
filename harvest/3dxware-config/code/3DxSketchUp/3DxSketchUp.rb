#
# Copyright (c) 2006-2025 3Dconnexion. All rights reserved. 
# 
# This software is COMPANY CONFIDENTIAL material. Permission to 
# either use, copy, modify, or distribute this software must be
# granted by 3Dconnexion before any such action takes place.
#
require 'sketchup.rb'
require 'extensions.rb'

module TDx

  # Load 3DxSketchUp extension.
  script_path = "3DxSketchUp/3DxSketchUpExt.rbe"
  if (Sketchup.version.to_f < 16)
    # Use legacy-encrypted script in SU2015 and older.
    script_path = "3DxSketchUp/3DxSketchUpExt.rbs"
  end

  @extension = SketchupExtension.new("3DxSketchUp", script_path)

  @extension.description = "3Dconnexion Extension for SketchUp (3DxSketchUp)"
  @extension.version = "5.8.0"
  @extension.creator = "3Dconnexion"
  @extension.copyright = "© 2006-2025 3Dconnexion. All rights reserved."

  # Register 3DxSketchUp extension.
  Sketchup.register_extension @extension, true

end # module TDx
