// SmeShim - re-render the native 3Dconnexion LCD content in a theme of our own.
//
// 3DxService keeps doing what only it can do: motion, buttons, per-application profiles,
// application integration. It also writes a live, structured description of what it wants
// on the LCD to LCDCfg.xml, rewritten whenever the focused application or the button map
// changes. This tool watches that file, resolves every button slot to a label and an icon
// out of the active application profile, and draws the panel itself.
//
// So this is a re-render, not a byte-level intercept of their USB traffic: the same
// information, our pixels. ../PLAN-display-shim.md records why the alternatives were
// rejected - hooking WinUsb_WritePipe needs a native toolchain and can crash the service,
// and theming LCDCfg.xml cooperatively does nothing because 3DxService rewrites the file
// from internal state.
//
// Everything except the final USB write is offline-testable:
//     SmeShim.exe --dump-labels --lcdcfg=..\harvest\LCDCfg.sample.xml
//     SmeShim.exe --preview=out.png --lcdcfg=..\harvest\LCDCfg.sample.xml --images=..\harvest\images\3DxService
//
// Build: csc /unsafe /main:ShimMain /out:SmeShim.exe
//          SmeShim.cs SmePong.cs SmeStream.cs SmeDisplay.cs SmeToolLib.cs DeflateFixed.cs
//          /r:System.Drawing.dll /r:System.Xml.dll
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Xml;

// ============================================================================
//  ini parsing - theme.ini lives next to the exe so retuning needs no rebuild
// ============================================================================
static class Ini
{
    public static Dictionary<string, Dictionary<string, string>> Parse(string text)
    {
        var doc = new Dictionary<string, Dictionary<string, string>>(StringComparer.OrdinalIgnoreCase);
        var cur = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        doc[""] = cur;
        string[] lines = text.Replace("\r\n", "\n").Replace('\r', '\n').Split('\n');
        foreach (string raw in lines)
        {
            string line = raw.Trim();
            if (line.Length == 0 || line[0] == ';' || line[0] == '#') continue;
            if (line[0] == '[')
            {
                int e = line.IndexOf(']');
                string name = (e < 0 ? line.Substring(1) : line.Substring(1, e - 1)).Trim();
                if (!doc.TryGetValue(name, out cur))
                {
                    cur = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
                    doc[name] = cur;
                }
                continue;
            }
            int eq = line.IndexOf('=');
            if (eq <= 0) continue;
            string k = line.Substring(0, eq).Trim();
            string v = line.Substring(eq + 1).Trim();
            int c = v.IndexOf(';');                 // trailing comment
            if (c >= 0) v = v.Substring(0, c).Trim();
            cur[k] = v;
        }
        return doc;
    }

    public static string Get(Dictionary<string, string> sec, string key, string def)
    {
        if (sec == null) return def;
        string v;
        if (sec.TryGetValue(key, out v) && v.Length > 0) return v;
        return def;
    }
}

// ============================================================================
//  colours
// ============================================================================
static class Col
{
    /// Accepts #aarrggbb, #rrggbb, aarrggbb, rrggbb. Alpha is parsed but ignored for
    /// rendering: the LCD is opaque, and 3Dconnexion's own alpha values exist only for
    /// the translucent on-screen 3DxVirtualLCD window.
    public static bool TryParse(string s, out Color c)
    {
        c = Color.Black;
        if (s == null) return false;
        s = s.Trim();
        if (s.StartsWith("#")) s = s.Substring(1);
        if (s.Length != 6 && s.Length != 8) return false;
        uint v;
        if (!uint.TryParse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture, out v)) return false;
        // The low 24 bits are rrggbb either way; a leading aa is simply dropped.
        c = Color.FromArgb(255, (int)((v >> 16) & 0xFF), (int)((v >> 8) & 0xFF), (int)(v & 0xFF));
        return true;
    }

    public static Color Parse(string s, Color def)
    {
        Color c;
        return TryParse(s, out c) ? c : def;
    }

    /// Blend towards another colour; used to derive a dim/disabled shade from a theme
    /// that did not spell one out.
    public static Color Mix(Color a, Color b, double t)
    {
        return Color.FromArgb(255,
            (int)Math.Round(a.R + (b.R - a.R) * t),
            (int)Math.Round(a.G + (b.G - a.G) * t),
            (int)Math.Round(a.B + (b.B - a.B) * t));
    }
}

// ============================================================================
//  theme
// ============================================================================
class Theme
{
    public string Name = "dark";
    public bool FollowNative;            // take colours from LCDCfg.xml instead

    public Color Back, Fore, Dim;
    public Color TileBack, TileFore, TileBorder, TileDimBack, TileDimFore;
    public Color PressBack, PressFore;
    public Color InfoBack, InfoFore, Accent;

    public int Posterize = 1;
    public int Intensity = -1;            // -1 = follow LCDCfg's LCDIntensity
    public string IconMode = "IconsAndText";
    public string TextSizeName = "Small";
    public string FontFamily = "Segoe UI";
    public string InfoPos = "top";        // top | bottom | off
    public int InfoHeight = 26;
    public int Cols = 6;
    public int Pad = 4;
    /// Extra gap after every N columns, mirroring how the twelve function keys are
    /// physically grouped 3+3 on the Enterprise - and how the native panel draws them.
    /// 0 disables the grouping.
    public int GroupEvery = 3;
    public int GroupGap = 10;
    /// above | beside | auto. The native panel stacks the glyph over the label, which
    /// also buys the label most of the tile width instead of roughly half of it.
    public string IconPlacement = "above";
    public string Slots = "keys12";
    public bool ShowUnassigned = true;
    public string ShowBank = "auto";      // auto (hide "Default") | always | never

    // 0x1C codes above 31 are physical keys whose canonical names are not established
    // (see the protocol reference, section 2.5). --learn-keys prints them; this table
    // lets a user pin the mapping down in theme.ini without a rebuild.
    public Dictionary<int, string> ExtendedKeys = new Dictionary<int, string>();

    public const string BuiltIn = @"
[dark]
BackColor            = #ff0d1017
ForeColor            = #ffe6eaf2
DimColor             = #ff69748a
ButtonBackColor      = #ff1b1f27
ButtonForeColor      = #ffe6eaf2
ButtonBorderColor    = #ff2a3040
ButtonPressBackColor = #ff248dcf
ButtonPressForeColor = #ff07121d
InfoLineBackColor    = #ff141821
InfoLineForeColor    = #ffe6eaf2
AccentColor          = #ff5abeff
TextSize             = Small
IconMode             = IconsAndText
FontFamily           = Segoe UI
Posterize            = 1
Intensity            = -1
InfoLine             = top
InfoHeight           = 26
Columns              = 6
Padding              = 4
Slots                = keys12
ShowUnassigned       = true
ShowBank             = auto

[light]
BackColor            = #fff2f4f8
ForeColor            = #ff14171d
DimColor             = #ff7c8595
ButtonBackColor      = #ffffffff
ButtonForeColor      = #ff14171d
ButtonBorderColor    = #ffc9cfda
ButtonPressBackColor = #ff248dcf
ButtonPressForeColor = #ffffffff
InfoLineBackColor    = #ffe3e7ee
InfoLineForeColor    = #ff14171d
AccentColor          = #ff1c74ad
TextSize             = Small
IconMode             = IconsAndText
FontFamily           = Segoe UI
Posterize            = 1
Intensity            = -1
InfoLine             = top
InfoHeight           = 26
Columns              = 6
Padding              = 4
Slots                = keys12
ShowUnassigned       = true
ShowBank             = auto

[native]
FollowNative         = true
BackColor            = #ff484848
ForeColor            = #ffe6e6e6
DimColor             = #ff9a9a9a
ButtonBackColor      = #ffe6e6e6
ButtonForeColor      = #ff000000
ButtonBorderColor    = #ff8c8c8c
ButtonPressBackColor = #ff248dcf
ButtonPressForeColor = #ffffffff
InfoLineBackColor    = #ff3c3c3c
InfoLineForeColor    = #ffe6e6e6
AccentColor          = #ff248dcf
TextSize             = Small
IconMode             = IconsAndText
FontFamily           = Segoe UI
Posterize            = 1
Intensity            = -1
InfoLine             = top
InfoHeight           = 26
Columns              = 6
Padding              = 4
Slots                = keys12
ShowUnassigned       = true
ShowBank             = auto
";

    /// Built-in themes first, then theme.ini on top, so a user file only has to carry the
    /// keys it wants to change.
    public static Theme Load(string name, string iniPath, out string note)
    {
        note = null;
        var docs = new List<Dictionary<string, Dictionary<string, string>>>();
        docs.Add(Ini.Parse(BuiltIn));
        if (iniPath != null && File.Exists(iniPath))
        {
            try { docs.Add(Ini.Parse(File.ReadAllText(iniPath))); note = "theme.ini: " + iniPath; }
            catch (Exception ex) { note = "theme.ini unreadable (" + ex.Message + "), using built-ins"; }
        }

        // merge [<name>] over [dark] over the defaults baked into the fields
        var merged = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        bool nameFound = false;
        foreach (string sect in new string[] { "dark", name })
            foreach (var doc in docs)
            {
                Dictionary<string, string> s;
                if (!doc.TryGetValue(sect, out s)) continue;
                if (sect == name) nameFound = true;
                foreach (var kv in s) merged[kv.Key] = kv.Value;
            }
        if (!nameFound)
        {
            string where = iniPath == null ? "the built-in themes" :
                (File.Exists(iniPath) ? iniPath + " or the built-in themes" : "the built-in themes (no theme.ini found)");
            note = "WARNING: no theme '" + name + "' in " + where + " - falling back to dark";
        }

        var t = new Theme();
        t.Name = name;
        t.FollowNative = Ini.Get(merged, "FollowNative", "false").ToLowerInvariant() == "true";
        t.Back = Col.Parse(Ini.Get(merged, "BackColor", null), Color.FromArgb(13, 16, 23));
        t.Fore = Col.Parse(Ini.Get(merged, "ForeColor", null), Color.FromArgb(230, 234, 242));
        t.Dim = Col.Parse(Ini.Get(merged, "DimColor", null), Col.Mix(t.Fore, t.Back, 0.55));
        t.TileBack = Col.Parse(Ini.Get(merged, "ButtonBackColor", null), Col.Mix(t.Back, t.Fore, 0.08));
        t.TileFore = Col.Parse(Ini.Get(merged, "ButtonForeColor", null), t.Fore);
        t.TileBorder = Col.Parse(Ini.Get(merged, "ButtonBorderColor", null), Col.Mix(t.TileBack, t.Fore, 0.18));
        t.PressBack = Col.Parse(Ini.Get(merged, "ButtonPressBackColor", null), Color.FromArgb(36, 141, 207));
        t.PressFore = Col.Parse(Ini.Get(merged, "ButtonPressForeColor", null), Color.FromArgb(7, 18, 29));
        t.InfoBack = Col.Parse(Ini.Get(merged, "InfoLineBackColor", null), Col.Mix(t.Back, t.Fore, 0.05));
        t.InfoFore = Col.Parse(Ini.Get(merged, "InfoLineForeColor", null), t.Fore);
        t.Accent = Col.Parse(Ini.Get(merged, "AccentColor", null), Color.FromArgb(90, 190, 255));
        t.TileDimBack = Col.Parse(Ini.Get(merged, "ButtonEmptyBackColor", null), Col.Mix(t.Back, t.TileBack, 0.35));
        t.TileDimFore = Col.Parse(Ini.Get(merged, "ButtonEmptyForeColor", null), t.Dim);

        t.Posterize = ParseInt(Ini.Get(merged, "Posterize", "1"), 1);
        t.Intensity = ParseInt(Ini.Get(merged, "Intensity", "-1"), -1);
        t.IconMode = Ini.Get(merged, "IconMode", "IconsAndText");
        t.TextSizeName = Ini.Get(merged, "TextSize", "Small");
        t.FontFamily = Ini.Get(merged, "FontFamily", "Segoe UI");
        t.InfoPos = Ini.Get(merged, "InfoLine", "top").ToLowerInvariant();
        t.InfoHeight = ParseInt(Ini.Get(merged, "InfoHeight", "26"), 26);
        t.Cols = Math.Max(1, ParseInt(Ini.Get(merged, "Columns", "6"), 6));
        t.Pad = Math.Max(0, ParseInt(Ini.Get(merged, "Padding", "4"), 4));
        t.GroupEvery = Math.Max(0, ParseInt(Ini.Get(merged, "GroupEvery", "3"), 3));
        t.GroupGap = Math.Max(0, ParseInt(Ini.Get(merged, "GroupGap", "10"), 10));
        t.IconPlacement = Ini.Get(merged, "IconPlacement", "above").ToLowerInvariant();
        t.Slots = Ini.Get(merged, "Slots", "keys12");
        t.ShowUnassigned = Ini.Get(merged, "ShowUnassigned", "true").ToLowerInvariant() != "false";
        t.ShowBank = Ini.Get(merged, "ShowBank", "auto");

        foreach (var doc in docs)
        {
            Dictionary<string, string> s;
            if (!doc.TryGetValue("extended-keys", out s)) continue;
            foreach (var kv in s)
            {
                int code;
                if (int.TryParse(kv.Key.Trim(), out code)) t.ExtendedKeys[code] = Slots_.Canon(kv.Value.Trim());
            }
        }
        return t;
    }

    static int ParseInt(string s, int def)
    {
        int v;
        return int.TryParse(s, NumberStyles.Integer, CultureInfo.InvariantCulture, out v) ? v : def;
    }

    /// Base label point size. Tile height decides most of it; TextSize nudges it.
    public double TextScale
    {
        get
        {
            switch (TextSizeName.ToLowerInvariant())
            {
                case "medium": return 1.15;
                case "large": return 1.32;
                default: return 1.0;
            }
        }
    }

    public bool WantIcons { get { return IconMode.ToLowerInvariant().IndexOf("icon") >= 0; } }
    public bool WantText { get { return IconMode.ToLowerInvariant() != "icononly"; } }
}

// ============================================================================
//  LCDCfg.xml - 3DxService's own description of the frame it wants
// ============================================================================
class LcdCfgDoc
{
    public string Path;
    public string DeviceName = "";
    public string Vid = "", Pid = "";
    public int Intensity = -1;
    public string ButtonStyle = "", TextSize = "";
    public bool HasBack, HasFore, HasTileBack, HasTileFore, HasPress;
    public Color Back, Fore, TileBack, TileFore, Press;
    public string InfoText = "", AppName = "", InfoImage = "";
    public bool FilterRotation, FilterPanZoom, FilterDominant;
    public List<string> Slots = new List<string>();
    // xmlns:driver_images / xmlns:device_images resolve the [namespace:file] tokens that
    // <Source> uses. They are declared as namespace URIs but hold plain directory paths.
    public Dictionary<string, string> ImageDirs = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);

    static string Text(XmlNode n, string xpath)
    {
        XmlNode c = n.SelectSingleNode(xpath);
        return c == null ? "" : c.InnerText.Trim();
    }

    public static LcdCfgDoc Load(string path)
    {
        var doc = new XmlDocument();
        // 3DxService deletes and rewrites this file, so a watcher can catch it mid-write.
        // Read it into memory first and let the caller retry on failure.
        doc.LoadXml(File.ReadAllText(path));
        var d = new LcdCfgDoc();
        d.Path = path;
        XmlElement root = doc.DocumentElement;
        foreach (XmlAttribute a in root.Attributes)
            if (a.Prefix == "xmlns" && a.LocalName.Length > 0)
                d.ImageDirs[a.LocalName] = a.Value;

        XmlNode dev = root.SelectSingleNode("Device");
        if (dev == null) throw new Exception("no <Device> element");
        d.DeviceName = Text(dev, "Name");
        d.Vid = Text(dev, "VendorID");
        d.Pid = Text(dev, "ProductID");

        XmlNode lay = dev.SelectSingleNode("Layout");
        if (lay != null)
        {
            int iv;
            if (int.TryParse(Text(lay, "LCDIntensity"), out iv)) d.Intensity = iv;
            d.ButtonStyle = Text(lay, "ButtonStyle");
            d.TextSize = Text(lay, "TextSize");
            d.HasBack = Col.TryParse(Text(lay, "BackColor"), out d.Back);
            d.HasFore = Col.TryParse(Text(lay, "ForeColor"), out d.Fore);
            d.HasTileBack = Col.TryParse(Text(lay, "ButtonBackColor"), out d.TileBack);
            d.HasTileFore = Col.TryParse(Text(lay, "ButtonForeColor"), out d.TileFore);
            d.HasPress = Col.TryParse(Text(lay, "ButtonPressBackColor"), out d.Press);
        }

        XmlNode f = dev.SelectSingleNode("Filters");
        if (f != null)
        {
            d.FilterRotation = Text(f, "Rotation").ToLowerInvariant() == "true";
            d.FilterPanZoom = Text(f, "PanZoom").ToLowerInvariant() == "true";
            d.FilterDominant = Text(f, "Dominant").ToLowerInvariant() == "true";
        }

        XmlNode il = dev.SelectSingleNode("InfoLine");
        if (il != null)
        {
            d.InfoText = Text(il, "Text");
            d.AppName = Text(il, "ApplicationName");
            d.InfoImage = Text(il, "Image/Source");
        }

        foreach (XmlNode b in dev.SelectNodes("Button"))
        {
            string v = Text(b, "V3DK");
            if (v.Length > 0) d.Slots.Add(v);
        }
        return d;
    }
}

// ============================================================================
//  3DxServiceState.xml - which profile and which button bank are actually live
// ============================================================================
class StateDoc
{
    public string Path;
    public string AppName = "", CfgName = "", CfgFile = "", Bank = "", BankName = "", Exe = "";

    public static StateDoc Load(string path)
    {
        var doc = new XmlDocument();
        doc.LoadXml(File.ReadAllText(path));
        var s = new StateDoc();
        s.Path = path;
        XmlElement root = doc.DocumentElement;

        // DeviceTypeList carries the profile that is bound to the SpaceMouse right now.
        // Prefer the C633 entry; fall back to whichever device is listed.
        XmlNode dev = null;
        foreach (XmlNode n in root.SelectNodes("DeviceTypeList/Device"))
        {
            XmlNode id = n.SelectSingleNode("ID");
            if (id != null && id.InnerText.IndexOf("C633", StringComparison.OrdinalIgnoreCase) >= 0) { dev = n; break; }
            if (dev == null) dev = n;
        }
        if (dev == null) return s;
        XmlNode c = dev.SelectSingleNode("CfgProperties");
        if (c != null)
        {
            s.CfgName = Get(c, "Name");
            s.CfgFile = Get(c, "FileName");
        }
        XmlNode a = dev.SelectSingleNode("AppInfo");
        if (a != null)
        {
            s.AppName = Get(a, "ApplicationName");
            s.Exe = Get(a, "ExecutableName");
            s.Bank = Get(a, "CurrentButtonBank");
            s.BankName = Get(a, "CurrentButtonBankInfo/Name");
        }
        return s;
    }

    static string Get(XmlNode n, string xpath)
    {
        XmlNode c = n.SelectSingleNode(xpath);
        return c == null ? "" : c.InnerText.Trim();
    }
}

// ============================================================================
//  application profiles - V3DK -> ActionID, plus the labels and icons for actions
// ============================================================================
class Profile
{
    public string Path = "", Id = "", Name = "", InheritsFrom = "";
    /// bank id -> (V3DK -> Output ActionID)
    public Dictionary<string, Dictionary<string, string>> Banks =
        new Dictionary<string, Dictionary<string, string>>(StringComparer.OrdinalIgnoreCase);
    public string DefaultBank = "";
    /// ButtonActions is where an application's own commands carry a human-readable
    /// <Name> and, for AppCommand entries, a base64 PNG icon. This is the real label
    /// source - the harvested 3DxService.en-US.resources.dll turned out to hold only
    /// service messages, no STR_* table.
    public Dictionary<string, string> ActionNames = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
    public Dictionary<string, string> ActionIcons = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
    /// ActionID -> glyph reference, e.g. "[driver_images:HIDMouse_RadialMenu.png]" or a
    /// bare filename, for the entries that point at a file instead of embedding one.
    public Dictionary<string, string> ActionIconRefs = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
    public HashSet<string> Macros = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

    static string Get(XmlNode n, string xpath)
    {
        XmlNode c = n.SelectSingleNode(xpath);
        return c == null ? "" : c.InnerText.Trim();
    }

    public static Profile Load(string path)
    {
        var doc = new XmlDocument();
        doc.LoadXml(File.ReadAllText(path));
        var p = new Profile();
        p.Path = path;
        XmlElement root = doc.DocumentElement;
        XmlNode cp = root.SelectSingleNode("CfgProperties");
        if (cp != null)
        {
            p.Id = Get(cp, "ID");
            p.Name = Get(cp, "Name");
            p.InheritsFrom = Get(cp, "InheritsFromID");
        }

        foreach (XmlNode dev in root.SelectNodes("Devices/Device"))
            foreach (XmlNode bank in dev.SelectNodes("ButtonBank"))
            {
                string id = Get(bank, "ID");
                if (id.Length == 0) id = "Default";
                Dictionary<string, string> map;
                if (!p.Banks.TryGetValue(id, out map))
                {
                    map = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
                    p.Banks[id] = map;
                }
                XmlAttribute def = bank.Attributes == null ? null : bank.Attributes["Default"];
                if (p.DefaultBank.Length == 0 || (def != null && def.Value.ToLowerInvariant() == "true"))
                    p.DefaultBank = id;
                foreach (XmlNode b in bank.SelectNodes("Button"))
                {
                    string inp = Get(b, "Input/ActionID");
                    string outp = Get(b, "Output/ActionID");
                    if (inp.Length > 0 && outp.Length > 0) map[inp] = outp;
                }
            }

        foreach (XmlNode ba in root.SelectNodes("ButtonActions/ButtonAction"))
        {
            string id = Get(ba, "ID");
            if (id.Length == 0) continue;
            string nm = Get(ba, "Name");
            if (nm.Length > 0) p.ActionNames[id] = nm;
            XmlNode data = ba.SelectSingleNode("Image/Data");
            if (data != null && data.InnerText.Trim().Length > 0) p.ActionIcons[id] = data.InnerText.Trim();
            else
            {
                // The other half of the profiles name a glyph file instead of embedding
                // one: <Image><Source>[driver_images:HIDMouse_RadialMenu.png]</Source>.
                // Reading only <Data> dropped every icon carried this way.
                XmlNode src = ba.SelectSingleNode("Image/Source");
                if (src != null && src.InnerText.Trim().Length > 0)
                    p.ActionIconRefs[id] = src.InnerText.Trim();
            }
        }

        foreach (XmlNode me in root.SelectNodes("MacroTable/MacroEntry"))
        {
            string id = Get(me, "ID");
            if (id.Length > 0) p.Macros.Add(id);
        }
        return p;
    }
}

// ============================================================================
//  built-in name and glyph tables
// ============================================================================
static class Names
{
    public static readonly Dictionary<string, string> V3dk = Build(new string[] {
        "V3DK_MENU","Menu", "V3DK_FIT","Fit", "V3DK_TOP","Top", "V3DK_LEFT","Left",
        "V3DK_RIGHT","Right", "V3DK_FRONT","Front", "V3DK_BOTTOM","Bottom", "V3DK_BACK","Back",
        "V3DK_ROLL_CW","Roll CW", "V3DK_ROLL_CCW","Roll CCW", "V3DK_ISO1","ISO 1", "V3DK_ISO2","ISO 2",
        "V3DK_1","1", "V3DK_2","2", "V3DK_3","3", "V3DK_4","4", "V3DK_5","5", "V3DK_6","6",
        "V3DK_7","7", "V3DK_8","8", "V3DK_9","9", "V3DK_10","10", "V3DK_11","11", "V3DK_12","12",
        "V3DK_ESC","Esc", "V3DK_ALT","Alt", "V3DK_SHIFT","Shift", "V3DK_CTRL","Ctrl",
        "V3DK_TAB","Tab", "V3DK_SPACE","Space", "V3DK_ENTER","Enter", "V3DK_DELETE","Delete",
        "V3DK_ROTATE","Rotate", "V3DK_PANZOOM","Pan/Zoom", "V3DK_DOMINANT","Dominant",
        "V3DK_SAVE_VIEW_1","Save View 1", "V3DK_SAVE_VIEW_2","Save View 2", "V3DK_SAVE_VIEW_3","Save View 3",
        "V3DK_VIEW_1","View 1", "V3DK_VIEW_2","View 2", "V3DK_VIEW_3","View 3",
        "V3DK_PLUS","+", "V3DK_MINUS","-",
    });

    /// Labels for driver-internal actions. Prettifying the ActionID gets most of the way,
    /// but these read better on a 100 px tile.
    public static readonly Dictionary<string, string> Actions = Build(new string[] {
        "Driver_ToggleRotations","Rotations", "Driver_ShowDriverGUI","Settings",
        "Driver_ShowHeadsUpDisplay","HUD", "Driver_Toggle_3DxNumPad","NumPad",
        "Driver_VolumeUp","Vol +", "Driver_VolumeDown","Vol -", "Driver_VolumeMute","Mute",
        "Driver_Media_PlayPause","Play", "Driver_Media_Forward","Next", "Driver_Media_Backward","Prev",
        "Driver_Start_Browser","Browser", "Driver_Start_FileManager","Files",
        "DriverFunctions_MuteMicrophone","Mic",
        "Driver_FastTransScale","Speed ++", "Driver_ModerateTransScale","Speed +",
        "Driver_SlowTransScale","Speed -", "Driver_VerySlowTransScale","Speed --",
        "Driver_VeryFastTransScale","Speed +++",
        "Driver_LowSpeedAppScale","App Speed -", "Driver_ModerateSpeedAppScale","App Speed",
        "Driver_FastSpeedAppScale","App Speed +",
        "ButtonBankNext","Bank >", "ButtonBankPrev","Bank <", "ButtonBankPush","Bank Push",
        "ButtonBankPop","Bank Pop", "ButtonBankPushPop","Bank Push/Pop", "ButtonBankGoTo","Bank",
    });

    /// V3DK -> glyph file. The harvested glyph set names most of these directly; the
    /// keyboard-style keys live under KB_*. V3DK_MENU and V3DK_ROTATE are inferred from
    /// what the key does, not from a filename match - flagged in the docs as unverified.
    public static readonly Dictionary<string, string> Glyphs = Build(new string[] {
        "V3DK_FIT","V3DK_FIT", "V3DK_TOP","V3DK_TOP", "V3DK_LEFT","V3DK_LEFT",
        "V3DK_RIGHT","V3DK_RIGHT", "V3DK_FRONT","V3DK_FRONT", "V3DK_BOTTOM","V3DK_BOTTOM",
        "V3DK_BACK","V3DK_BACK", "V3DK_ROLL_CW","V3DK_ROLL_CW", "V3DK_ROLL_CCW","V3DK_ROLL_CCW",
        "V3DK_ISO1","V3DK_ISO1", "V3DK_ISO2","V3DK_ISO2",
        "V3DK_SAVE_VIEW_1","V3DK_SAVE_VIEW_1", "V3DK_SAVE_VIEW_2","V3DK_SAVE_VIEW_2",
        "V3DK_SAVE_VIEW_3","V3DK_SAVE_VIEW_3",
        "V3DK_VIEW_1","V3DK_VIEW_1", "V3DK_VIEW_2","V3DK_VIEW_2", "V3DK_VIEW_3","V3DK_VIEW_3",
        "V3DK_ESC","KB_Esc", "V3DK_ALT","KB_Alt", "V3DK_SHIFT","KB_Shift", "V3DK_CTRL","KB_Ctrl",
        "V3DK_TAB","KB_Tab", "V3DK_SPACE","KB_Space", "V3DK_ENTER","KB_Enter", "V3DK_DELETE","KB_Delete",
        "V3DK_ROTATE","Driver_ToggleRotations", "V3DK_MENU","Driver_ShowDriverGUI",
    });

    static Dictionary<string, string> Build(string[] pairs)
    {
        var d = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        for (int i = 0; i + 1 < pairs.Length; i += 2) d[pairs[i]] = pairs[i + 1];
        return d;
    }

    /// Fallback when nothing knows a friendly name: turn an ActionID into something
    /// readable. Macro_Onshape_Fit -> Fit, AppCommand_Part Studio-revolve -> Revolve.
    public static string Prettify(string actionId, string appName)
    {
        if (actionId == null || actionId.Length == 0) return "";
        string s = actionId;
        if (s.StartsWith("AppCommand_", StringComparison.OrdinalIgnoreCase))
        {
            s = s.Substring("AppCommand_".Length);
            int dash = s.LastIndexOf('-');
            if (dash >= 0 && dash + 1 < s.Length) s = s.Substring(dash + 1);
        }
        else
        {
            // longest prefix first: "Driver_" would otherwise eat the front of
            // "DriverFunctions_MuteMicrophone" and leave "Functions Mute Microphone"
            foreach (string pre in new string[] { "DriverFunctions_", "Driver_", "Macro_", "V3DCMD_", "V3DK_", "HIDMouse_", "KB_" })
                if (s.StartsWith(pre, StringComparison.OrdinalIgnoreCase)) { s = s.Substring(pre.Length); break; }
            if (appName != null && appName.Length > 0 &&
                s.StartsWith(appName + "_", StringComparison.OrdinalIgnoreCase))
                s = s.Substring(appName.Length + 1);
        }
        s = s.Replace('_', ' ').Trim();
        if (s.Length == 0) return actionId;
        // camelCase -> spaced, so "ruledSurface" reads as "ruled Surface"
        var sb = new StringBuilder();
        for (int i = 0; i < s.Length; i++)
        {
            if (i > 0 && char.IsUpper(s[i]) && char.IsLower(s[i - 1])) sb.Append(' ');
            sb.Append(s[i]);
        }
        s = sb.ToString();
        return char.ToUpperInvariant(s[0]) + s.Substring(1);
    }
}

// ============================================================================
//  STR_* localization table
// ============================================================================
/// The shipped profiles do not carry display text. Base.xml and friends name every
/// action with a resource token - <Name>STR_MACRO_ALIGNWINDOWLEFT</Name> - and the
/// text lives in a separate per-locale table in the same Cfg directory. Without this
/// the panel renders the token itself, which is what it did for every navlib
/// application (Onshape Drawings, FreeCAD, Rhino) because those inherit their whole
/// button set from Base.xml rather than defining names inline.
static class Strings
{
    static Dictionary<string, string> table;
    static readonly object gate = new object();
    public static string LoadedFrom = "";

    /// en-US is the fallback because it is the one table guaranteed to be installed;
    /// the localized files are optional components.
    static string[] Candidates()
    {
        var names = new List<string>();
        try
        {
            string ui = System.Globalization.CultureInfo.CurrentUICulture.Name;
            if (ui != null && ui.Length > 0) names.Add(ui + ".xml");
        }
        catch { }
        names.Add("en-US.xml");
        return names.ToArray();
    }

    static Dictionary<string, string> Table()
    {
        lock (gate)
        {
            if (table != null) return table;
            table = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
            foreach (string name in Candidates())
            {
                foreach (string dir in Paths.CfgDirs)
                {
                    string p = Path.Combine(dir, name);
                    if (!File.Exists(p)) continue;
                    if (Load(p)) { LoadedFrom = p; return table; }
                }
            }
            return table;
        }
    }

    static bool Load(string path)
    {
        try
        {
            var doc = new XmlDocument();
            doc.Load(path);
            XmlNodeList entries = doc.GetElementsByTagName("StringEntry");
            foreach (XmlNode e in entries)
            {
                string k = null, v = null;
                foreach (XmlNode c in e.ChildNodes)
                {
                    if (string.Equals(c.Name, "Key", StringComparison.OrdinalIgnoreCase)) k = c.InnerText;
                    else if (string.Equals(c.Name, "Value", StringComparison.OrdinalIgnoreCase)) v = c.InnerText;
                }
                if (k != null && k.Length > 0 && v != null) table[k.Trim()] = v;
            }
            return table.Count > 0;
        }
        catch { return false; }
    }

    /// Pass non-token text straight through. Return "" for a token with no entry so
    /// the caller can fall back to a built-in name or to prettifying the ActionID,
    /// both of which read better than the raw token.
    public static string Resolve(string s)
    {
        if (s == null || s.Length == 0) return "";
        if (!s.StartsWith("STR_", StringComparison.OrdinalIgnoreCase)) return s;
        string v;
        if (Table().TryGetValue(s.Trim(), out v) && v.Length > 0) return v;
        return "";
    }

    public static int Count { get { return Table().Count; } }
}

// ============================================================================
//  slot-set expressions for --slots
// ============================================================================
static class Slots_
{
    public static string Canon(string s)
    {
        if (s == null) return "";
        s = s.Trim();
        if (s.Length == 0) return "";
        if (s.StartsWith("V3DK_", StringComparison.OrdinalIgnoreCase)) return s.ToUpperInvariant();
        return "V3DK_" + s.ToUpperInvariant();
    }

    static readonly string[] Keys12 = {
        "V3DK_1","V3DK_2","V3DK_3","V3DK_4","V3DK_5","V3DK_6",
        "V3DK_7","V3DK_8","V3DK_9","V3DK_10","V3DK_11","V3DK_12" };
    static readonly string[] Views = {
        "V3DK_MENU","V3DK_FIT","V3DK_TOP","V3DK_LEFT","V3DK_RIGHT","V3DK_FRONT",
        "V3DK_BOTTOM","V3DK_BACK","V3DK_ROLL_CW","V3DK_ROLL_CCW","V3DK_ISO1","V3DK_ISO2" };
    static readonly string[] Mods = {
        "V3DK_ESC","V3DK_ALT","V3DK_SHIFT","V3DK_CTRL","V3DK_TAB","V3DK_SPACE",
        "V3DK_ENTER","V3DK_DELETE" };
    static readonly string[] Saved = {
        "V3DK_VIEW_1","V3DK_VIEW_2","V3DK_VIEW_3",
        "V3DK_SAVE_VIEW_1","V3DK_SAVE_VIEW_2","V3DK_SAVE_VIEW_3" };

    /// spec is a '+' / ',' separated list of group names, or of V3DK names.
    /// Groups: keys12 views mods saved all assigned
    public static List<string> Expand(string spec, LcdCfgDoc cfg, Dictionary<string, string> actions)
    {
        var outp = new List<string>();
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        if (spec == null || spec.Trim().Length == 0) spec = "keys12";
        foreach (string tokRaw in spec.Split(new char[] { '+', ',' }, StringSplitOptions.RemoveEmptyEntries))
        {
            string tok = tokRaw.Trim();
            string[] group = null;
            switch (tok.ToLowerInvariant())
            {
                case "keys12": group = Keys12; break;
                case "views": group = Views; break;
                case "mods": group = Mods; break;
                case "saved": group = Saved; break;
                case "all":
                    group = cfg != null ? cfg.Slots.ToArray() : Keys12;
                    break;
                case "assigned":
                {
                    var list = new List<string>();
                    var order = cfg != null && cfg.Slots.Count > 0 ? cfg.Slots : new List<string>(Keys12);
                    foreach (string v in order)
                        if (actions != null && actions.ContainsKey(v)) list.Add(v);
                    group = list.ToArray();
                    break;
                }
            }
            if (group == null) group = new string[] { Canon(tok) };
            foreach (string v in group)
                if (v.Length > 0 && seen.Add(v)) outp.Add(v);
        }
        return outp;
    }
}

// ============================================================================
//  resolution: V3DK -> action -> label + icon
// ============================================================================
class SlotInfo
{
    public string V3dk = "";
    public string Action = "";        // resolved Output ActionID, "" if unassigned
    public string Label = "";
    public string IconKey = "";       // file path, or "data:" + base64
    public string Source = "";        // where the action came from, for --dump-labels
}

class Resolver
{
    public List<string> CfgDirs = new List<string>();
    public List<string> ImageDirs = new List<string>();
    public string AppName = "";
    public List<string> Warnings = new List<string>();

    Dictionary<string, List<string>> idIndex;    // profile ID -> files, priority order

    // Shared across Resolver instances and keyed by path + last-write time. A reload
    // happens every time 3DxServiceState.xml is touched, and that file churns on its own
    // (it carries LastSeen timestamps), so re-parsing the whole profile chain each time
    // would be pure waste. A changed file gets a new key and is re-read.
    static readonly Dictionary<string, Profile> profileCache =
        new Dictionary<string, Profile>(StringComparer.OrdinalIgnoreCase);

    /// Chain of profiles consulted, nearest first.
    public List<Profile> Chain = new List<Profile>();

    public void BuildChain(string startFile, string globalFile)
    {
        Chain.Clear();
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        string file = startFile;
        // A per-user profile and the shipped profile of the same ID form an overlay pair:
        // %APPDATA%\...\Onshape.xml holds only what the user personally rebound and
        // declares InheritsFromID == its own ID, while Program Files\...\Onshape.xml
        // carries the real content - every bank, ~93 named ButtonActions with embedded
        // icons, and the radial menus - and points on at ID_Default_S80_Navlib_Cfg.
        //
        // So exhaust same-ID files before following InheritsFromID. That also disposes of
        // the self-referential case without a special guard: once every file with that ID
        // has been consumed there is nowhere left to go and the walk ends. Reading the
        // self-reference as "stop here" was what left Onshape showing generic Base.xml
        // macros instead of its Assembly and Sketch banks.
        for (int depth = 0; depth < 12 && file != null && file.Length > 0; depth++)
        {
            if (!File.Exists(file) || !seen.Add(file)) break;
            Profile p = LoadCached(file);
            if (p == null) break;
            Chain.Add(p);

            string next = NextUnseen(FindAllById(p.Id), seen);
            if (next == null && p.InheritsFrom.Length > 0 &&
                !string.Equals(p.InheritsFrom, p.Id, StringComparison.OrdinalIgnoreCase))
                next = NextUnseen(FindAllById(p.InheritsFrom), seen);
            file = next;
        }
        // Global.xml carries device-wide settings and any global button assignments.
        if (globalFile != null && File.Exists(globalFile) && seen.Add(globalFile))
        {
            Profile g = LoadCached(globalFile);
            if (g != null) Chain.Add(g);
        }
        // ID_Default_Cfg is the documented root of the inheritance tree. It was not
        // present at the expected path on the harvest machine, so treat it as optional.
        // Only the genuinely-missing case is worth a warning. seen.Add() also returns
        // false when the inheritance walk above already pulled AppDefCfg.xml into the
        // chain, which is the normal case for navlib apps - warning there claimed a
        // profile was missing while listing it in the chain two lines further up.
        string def = FindById("ID_Default_Cfg");
        if (def == null)
        {
            if (Chain.Count > 0) Warnings.Add("ID_Default_Cfg profile not found - unassigned slots stay unassigned");
        }
        else if (seen.Add(def))
        {
            Profile p = LoadCached(def);
            if (p != null) Chain.Add(p);
        }
    }

    Profile LoadCached(string file)
    {
        string key = file;
        try { key = file + "|" + File.GetLastWriteTimeUtc(file).Ticks; }
        catch { }
        Profile p;
        lock (profileCache)
            if (profileCache.TryGetValue(key, out p)) return p;
        try { p = Profile.Load(file); }
        catch (Exception ex) { Warnings.Add("profile " + Path.GetFileName(file) + ": " + ex.Message); p = null; }
        lock (profileCache)
        {
            if (profileCache.Count > 64) profileCache.Clear();   // stale mtime keys accumulate
            profileCache[key] = p;
        }
        return p;
    }

    /// Index profile ID -> path by scanning the head of every Cfg XML. Reading the whole
    /// tree with XmlDocument would be several hundred parses; the ID always sits in the
    /// first <CfgProperties> block, so a text scan of the first few kB is enough.
    string FindById(string id)
    {
        List<string> all = FindAllById(id);
        return all.Count > 0 ? all[0] : null;
    }

    static string NextUnseen(List<string> candidates, HashSet<string> seen)
    {
        foreach (string c in candidates) if (!seen.Contains(c)) return c;
        return null;
    }

    /// Every file carrying this ID, highest priority first. More than one is normal and
    /// meaningful: a per-user profile in %APPDATA% and the shipped profile in Program
    /// Files share an ID, and the user file *overlays* the shipped one rather than
    /// replacing it. Keeping only the first hit loses every assignment the user has not
    /// personally overridden - for Onshape that is the entire Assembly and Sketch banks.
    List<string> FindAllById(string id)
    {
        var empty = new List<string>();
        if (id == null || id.Length == 0) return empty;
        if (idIndex == null)
        {
            idIndex = new Dictionary<string, List<string>>(StringComparer.OrdinalIgnoreCase);
            foreach (string dir in CfgDirs)   // ordered user-overrides-first
            {
                if (!Directory.Exists(dir)) continue;
                string[] files;
                try { files = Directory.GetFiles(dir, "*.xml"); }
                catch { continue; }
                Array.Sort(files, StringComparer.OrdinalIgnoreCase);   // stable across runs
                foreach (string f in files)
                {
                    string pid = PeekId(f);
                    if (pid == null) continue;
                    List<string> lst;
                    if (!idIndex.TryGetValue(pid, out lst)) { lst = new List<string>(); idIndex[pid] = lst; }
                    lst.Add(f);
                }
            }
        }
        List<string> hit;
        return idIndex.TryGetValue(id, out hit) ? hit : empty;
    }

    static string PeekId(string file)
    {
        try
        {
            var buf = new char[4096];
            int n;
            using (var r = new StreamReader(file)) n = r.Read(buf, 0, buf.Length);
            string head = new string(buf, 0, n);
            int cp = head.IndexOf("<CfgProperties", StringComparison.OrdinalIgnoreCase);
            if (cp < 0) return null;
            int a = head.IndexOf("<ID>", cp, StringComparison.OrdinalIgnoreCase);
            if (a < 0) return null;
            int b = head.IndexOf("</ID>", a, StringComparison.OrdinalIgnoreCase);
            if (b < 0) return null;
            return head.Substring(a + 4, b - a - 4).Trim();
        }
        catch { return null; }
    }

    /// V3DK -> ActionID across the chain, nearest profile wins.
    ///
    /// The bank *is* the mode, so a profile that does not carry the live bank must
    /// contribute nothing mode-specific. Only the literally-named "Default" bank is
    /// merged underneath, because that is the genuine catch-all for assignments made
    /// outside any mode.
    ///
    /// Falling back to a profile's own first-listed bank instead is what made buttons
    /// appear stuck: a user profile holding three personal overrides in its "Part Studio"
    /// bank has DefaultBank = "Part Studio", so those three leaked into Assembly, Sketch
    /// and everything else, overwriting the real assignment and never changing with the
    /// mode. That fallback is now used only when the live bank is nowhere in the chain,
    /// which is the one case where a guess beats a blank tile.
    public Dictionary<string, string> Actions(string bank)
    {
        var map = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        bool named = bank != null && bank.Length > 0;
        bool haveBank = false;
        if (named)
            foreach (Profile p in Chain) if (p.Banks.ContainsKey(bank)) { haveBank = true; break; }
        if (named && !haveBank && Chain.Count > 0)
            Warnings.Add("live button bank '" + bank + "' is not in the profile chain - labels come from the default bank");

        foreach (Profile p in Chain)
        {
            var order = new List<string>();
            if (haveBank) order.Add(bank);
            else if (p.DefaultBank.Length > 0) order.Add(p.DefaultBank);
            order.Add("Default");
            foreach (string b in order)
            {
                Dictionary<string, string> m;
                if (!p.Banks.TryGetValue(b, out m)) continue;
                foreach (var kv in m) if (!map.ContainsKey(kv.Key)) map[kv.Key] = kv.Value;
            }
        }
        return map;
    }

    public SlotInfo Resolve(string v3dk, Dictionary<string, string> actions)
    {
        var si = new SlotInfo();
        si.V3dk = v3dk;
        string action;
        if (actions.TryGetValue(v3dk, out action)) si.Action = action;

        // --- label ---
        if (si.Action.Length > 0)
        {
            foreach (Profile p in Chain)
            {
                string nm;
                if (!p.ActionNames.TryGetValue(si.Action, out nm) || nm.Length == 0) continue;
                // A STR_* token with no entry in the locale table is worse than useless
                // on a tile, so leave the label empty and let the built-in names or
                // Prettify() below have a go at it instead.
                string disp = Strings.Resolve(nm);
                if (disp.Length == 0) continue;
                si.Label = disp;
                si.Source = "ButtonActions:" + Path.GetFileName(p.Path);
                break;
            }
            if (si.Label.Length == 0)
            {
                string nm;
                if (Names.Actions.TryGetValue(si.Action, out nm)) { si.Label = nm; si.Source = "built-in"; }
            }
            if (si.Label.Length == 0)
            {
                foreach (Profile p in Chain)
                    if (p.Macros.Contains(si.Action))
                    { si.Label = si.Action; si.Source = "MacroTable:" + Path.GetFileName(p.Path); break; }
            }
            if (si.Label.Length == 0) { si.Label = Names.Prettify(si.Action, AppName); si.Source = "prettified"; }
        }
        else
        {
            string nm;
            si.Label = Names.V3dk.TryGetValue(v3dk, out nm) ? nm : Names.Prettify(v3dk, null);
            si.Source = "unassigned";
        }

        // --- icon ---
        if (si.Action.Length > 0)
        {
            foreach (Profile p in Chain)
            {
                string b64;
                if (p.ActionIcons.TryGetValue(si.Action, out b64)) { si.IconKey = "data:" + b64; break; }
                string iref;
                if (p.ActionIconRefs.TryGetValue(si.Action, out iref))
                {
                    string f = GlyphFile(GlyphNameFromRef(iref));
                    if (f.Length > 0) { si.IconKey = f; break; }
                }
            }
            if (si.IconKey.Length == 0) si.IconKey = GlyphFile(si.Action);
            // A user-defined radial menu carries no icon of its own - the ~15 GUID-named
            // menus in the Onshape profile have no <Image> at all - and the native panel
            // draws the driver's generic radial-menu glyph for them.
            if (si.IconKey.Length == 0 &&
                si.Action.StartsWith("RadialMenu_", StringComparison.OrdinalIgnoreCase))
                si.IconKey = GlyphFile("HIDMouse_RadialMenu");
        }
        if (si.IconKey.Length == 0)
        {
            string g;
            if (Names.Glyphs.TryGetValue(v3dk, out g)) si.IconKey = GlyphFile(g);
        }
        return si;
    }

    /// "[driver_images:HIDMouse_RadialMenu.png]" -> "HIDMouse_RadialMenu". The namespace
    /// prefix is dropped rather than resolved: it points into the same driver image tree
    /// GlyphFile already searches, and profiles declare it on their own root element
    /// rather than in LCDCfg.xml where ResolveSource looks.
    static string GlyphNameFromRef(string iref)
    {
        if (iref == null || iref.Length == 0) return "";
        string s = iref.Trim();
        if (s.StartsWith("[") && s.EndsWith("]")) s = s.Substring(1, s.Length - 2);
        int colon = s.IndexOf(':');
        if (colon > 0 && colon + 1 < s.Length) s = s.Substring(colon + 1);
        s = s.Replace('\\', '/');
        int slash = s.LastIndexOf('/');
        if (slash >= 0 && slash + 1 < s.Length) s = s.Substring(slash + 1);
        int dot = s.LastIndexOf('.');
        if (dot > 0) s = s.Substring(0, dot);
        return s.Trim();
    }

    /// A glyph name resolves to <name>.png / .ico / .svg in any of the image dirs. SVG is
    /// skipped: GDI+ cannot rasterise it, and about a dozen driver glyphs are SVG-only.
    public string GlyphFile(string name)
    {
        if (name == null || name.Length == 0) return "";
        foreach (string dir in ImageDirs)
        {
            if (dir == null || dir.Length == 0) continue;
            foreach (string ext in new string[] { ".png", ".ico" })
            {
                string p = Path.Combine(dir, name + ext);
                try { if (File.Exists(p)) return p; }
                catch { }
            }
        }
        return "";
    }
}

// ============================================================================
//  icon loading
// ============================================================================
static class Icons
{
    static readonly Dictionary<string, Bitmap> cache = new Dictionary<string, Bitmap>();
    public static List<string> Warnings = new List<string>();

    public static Bitmap Get(string key)
    {
        if (key == null || key.Length == 0) return null;
        Bitmap b;
        if (cache.TryGetValue(key, out b)) return b;
        b = LoadUncached(key);
        cache[key] = b;
        return b;
    }

    public static void Clear()
    {
        foreach (var kv in cache) if (kv.Value != null) kv.Value.Dispose();
        cache.Clear();
    }

    static Bitmap LoadUncached(string key)
    {
        try
        {
            if (key.StartsWith("data:", StringComparison.Ordinal))
            {
                byte[] raw = Convert.FromBase64String(key.Substring(5));
                using (var ms = new MemoryStream(raw)) return new Bitmap(new Bitmap(ms));
            }
            if (key.EndsWith(".svg", StringComparison.OrdinalIgnoreCase)) return null;
            if (key.EndsWith(".exe", StringComparison.OrdinalIgnoreCase) ||
                key.EndsWith(".dll", StringComparison.OrdinalIgnoreCase))
            {
                // <Source> can be a literal executable path, in which case the driver
                // extracts the app icon from the binary. Windows only.
                Icon ic = Icon.ExtractAssociatedIcon(key);
                if (ic == null) return null;
                using (ic) return ic.ToBitmap();
            }
            if (!File.Exists(key)) return null;
            using (var fs = new FileStream(key, FileMode.Open, FileAccess.Read))
                return new Bitmap(new Bitmap(fs));
        }
        catch (Exception ex)
        {
            Warnings.Add("icon " + Shorten(key) + ": " + ex.Message);
            return null;
        }
    }

    static string Shorten(string k)
    {
        if (k.StartsWith("data:", StringComparison.Ordinal)) return "(embedded)";
        return Path.GetFileName(k);
    }
}

// ============================================================================
//  the frame
// ============================================================================
class ShimRenderer
{
    public Theme T;
    public LcdCfgDoc Cfg;
    public StateDoc State;
    public List<SlotInfo> SlotList = new List<SlotInfo>();
    public HashSet<string> Pressed = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
    public string StatusNote = "";
    public int Truncated = 0;

    Bitmap surface;
    Graphics gfx;
    readonly Dictionary<string, Font> fonts = new Dictionary<string, Font>();
    readonly Dictionary<int, SolidBrush> brushes = new Dictionary<int, SolidBrush>();
    readonly Dictionary<int, Pen> pens = new Dictionary<int, Pen>();

    // Colours actually used: theme, unless --theme=native, in which case LCDCfg's own
    // values win so the result can be compared against the real thing side by side.
    Color CBack { get { return T.FollowNative && Cfg != null && Cfg.HasBack ? Cfg.Back : T.Back; } }
    Color CFore { get { return T.FollowNative && Cfg != null && Cfg.HasFore ? Cfg.Fore : T.Fore; } }
    Color CTileBack { get { return T.FollowNative && Cfg != null && Cfg.HasTileBack ? Cfg.TileBack : T.TileBack; } }
    Color CTileFore { get { return T.FollowNative && Cfg != null && Cfg.HasTileFore ? Cfg.TileFore : T.TileFore; } }
    Color CPress { get { return T.FollowNative && Cfg != null && Cfg.HasPress ? Cfg.Press : T.PressBack; } }

    Font F(double pt, FontStyle st)
    {
        string key = pt.ToString("f2", CultureInfo.InvariantCulture) + "/" + (int)st;
        Font f;
        if (fonts.TryGetValue(key, out f)) return f;
        try { f = new Font(T.FontFamily, (float)pt, st); }
        catch { f = new Font(FontFamily.GenericSansSerif, (float)pt, st); }
        fonts[key] = f;
        return f;
    }

    SolidBrush B(Color c)
    {
        SolidBrush b;
        if (brushes.TryGetValue(c.ToArgb(), out b)) return b;
        b = new SolidBrush(c);
        brushes[c.ToArgb()] = b;
        return b;
    }

    Pen P(Color c)
    {
        Pen p;
        if (pens.TryGetValue(c.ToArgb(), out p)) return p;
        p = new Pen(c);
        pens[c.ToArgb()] = p;
        return p;
    }

    public Bitmap Render()
    {
        if (surface == null)
        {
            surface = new Bitmap(Display.W, Display.H, PixelFormat.Format24bppRgb);
            gfx = Graphics.FromImage(surface);
            // Flat edges and grid-fit text: antialiasing invents dozens of near-identical
            // shades, and fixed-Huffman deflate spends 8-9 bits on each one. Payload size
            // is the only thing that limits frame rate on this panel.
            gfx.SmoothingMode = SmoothingMode.None;
            gfx.InterpolationMode = InterpolationMode.NearestNeighbor;
            gfx.PixelOffsetMode = PixelOffsetMode.Half;
            gfx.TextRenderingHint = TextRenderingHint.SingleBitPerPixelGridFit;
        }
        Graphics g = gfx;
        g.FillRectangle(B(CBack), 0, 0, Display.W, Display.H);

        int top = 0, avail = Display.H;
        bool info = T.InfoPos != "off" && T.InfoHeight > 0;
        int ih = Math.Max(0, Math.Min(Display.H - 20, T.InfoHeight));
        var infoRect = Rectangle.Empty;
        if (info)
        {
            if (T.InfoPos == "bottom") { infoRect = new Rectangle(0, Display.H - ih, Display.W, ih); avail = Display.H - ih; }
            else { infoRect = new Rectangle(0, 0, Display.W, ih); top = ih; avail = Display.H - ih; }
        }
        // Plan the grid before drawing the info line: the "+N did not fit" indicator lives
        // in the info line, so the overflow count has to be known first.
        TileLayout lay = Plan(new Rectangle(0, top, Display.W, avail));
        if (info) DrawInfo(g, infoRect);
        DrawTiles(g, lay);

        // GDI+ batches drawing, and this Graphics is cached across frames rather than
        // disposed, so nothing else forces the batch out before LockBits reads it.
        g.Flush(FlushIntention.Sync);
        return surface;
    }

    void DrawInfo(Graphics g, Rectangle r)
    {
        g.FillRectangle(B(T.FollowNative ? Col.Mix(CBack, CFore, 0.06) : T.InfoBack), r);
        g.FillRectangle(B(T.Accent), r.X, T.InfoPos == "bottom" ? r.Y : r.Bottom - 1, r.Width, 1);

        int x = r.X + 6;
        double pt = Math.Max(6.5, Math.Min(11.0, (r.Height - 10) * 0.62)) * T.TextScale;
        Font f = F(pt, FontStyle.Regular);
        int textY = r.Y + (r.Height - (int)Math.Ceiling(f.GetHeight(g))) / 2;

        Bitmap icon = Cfg == null ? null : Icons.Get(ResolveInfoImage());
        if (icon != null)
        {
            int s = Math.Min(16, r.Height - 6);
            g.DrawImage(icon, new Rectangle(x, r.Y + (r.Height - s) / 2, s, s));
            x += s + 5;
        }

        string app = "";
        if (Cfg != null && Cfg.InfoText.Length > 0) app = Cfg.InfoText;
        else if (Cfg != null && Cfg.AppName.Length > 0) app = Cfg.AppName;
        else if (State != null) app = State.AppName;
        if (app.Length == 0) app = "3Dconnexion";

        // right-hand side first, so the app name can be clipped against it
        var right = new List<string>();
        if (Truncated > 0) right.Add("+" + Truncated);
        if (StatusNote.Length > 0) right.Add(StatusNote);
        string rightText = string.Join("  -  ", right.ToArray());
        int rightW = 0;
        if (rightText.Length > 0) rightW = (int)Math.Ceiling(g.MeasureString(rightText, f).Width) + 8;

        // Filter indicators, if there is room for them.
        //
        // Two chips, not three. The rotation lock - the Rot key, V3DK_ROTATE, bound to
        // Driver_ToggleRotations - toggles <PanZoom>, not <Rotation>: across repeated
        // presses on hardware <Rotation> stayed true throughout and <PanZoom> flipped in
        // lockstep with the lock, false while rotations worked. So <PanZoom> is the lock
        // indicator and is labelled LOCK, lit when rotations are locked.
        //
        // <Rotation> has been true in every sample seen and nothing is known to move it,
        // which made its chip a light that never goes out - worse than no chip, because it
        // sits where someone checking the lock will read it. It is still parsed and still
        // printed by --dump-labels, and it gets a chip back if something is ever found to
        // change it. See RUNBOOK.md 10.7.
        string[] chipLabel = null;
        bool[] chipOn = null;
        int chipsW = 0;
        if (Cfg != null && r.Height >= 16)
        {
            chipLabel = new string[] { "LOCK", "DOM" };
            chipOn = new bool[] { Cfg.FilterPanZoom, Cfg.FilterDominant };
            chipsW = 8;
            for (int i = 0; i < chipLabel.Length; i++) chipsW += ChipW(g, chipLabel[i]) + 2;
            if (r.Width - x - rightW < chipsW + 40) chipsW = 0;
        }

        // Mode - the button bank, i.e. Part Studio / Assembly / Drawing. This is what the
        // native panel shows and it changes as you move between an application's modes, so
        // it sits next to the application name rather than being tucked away with the
        // diagnostics on the right. It lives ONLY in 3DxServiceState.xml, so when that file
        // is missing say so instead of quietly rendering no mode at all.
        string mode = BankLabel();
        int modeW = 0;
        if (mode.Length > 0) modeW = (int)Math.Ceiling(g.MeasureString(mode, f).Width) + 12;

        int appMax = r.Width - x - rightW - chipsW - modeW - 6;
        string appText = FitText(g, app, f, appMax);
        g.DrawString(appText, f, B(T.FollowNative ? CFore : T.InfoFore), x, textY);

        if (mode.Length > 0 && appMax > 0)
        {
            int mx = x + (int)Math.Ceiling(g.MeasureString(appText, f).Width) + 6;
            int sepH = Math.Max(6, r.Height - 12);
            g.FillRectangle(B(Col.Mix(T.InfoBack, T.Dim, 0.75)), mx, r.Y + (r.Height - sepH) / 2, 1, sepH);
            g.DrawString(mode, f, B(ModeMissing ? T.Dim : T.Accent), mx + 5, textY);
        }

        int cx = r.Right - rightW - chipsW;
        if (chipsW > 0)
        {
            cx += 4;
            for (int i = 0; i < chipLabel.Length; i++) cx = Chip(g, cx, r, chipLabel[i], chipOn[i]);
        }
        if (rightText.Length > 0)
            g.DrawString(rightText, f, B(T.Dim), r.Right - rightW + 4, textY);
    }

    /// True when the mode shown is a placeholder rather than a real bank name.
    public bool ModeMissing;

    /// The active button bank, as the panel should label it.
    ///
    /// 3DxService reports it in two places and they can disagree: DeviceTypeList carries
    /// the bank bound to the SpaceMouse itself, AppStatusList the per-application one. The
    /// device-bound value is the one that matches what the buttons actually do, and it is
    /// what StateDoc reads.
    ///
    /// CurrentButtonBankInfo/Name is sometimes a raw STR_* token rather than a name
    /// (STR_DEFAULT_BUTTONBANK), in which case the bank ID reads better.
    string BankLabel()
    {
        ModeMissing = false;
        string show = T.ShowBank.ToLowerInvariant();
        if (show == "never") return "";

        if (State == null)
        {
            // No 3DxServiceState.xml at all. The mode is genuinely unknown, and saying so
            // is more use than an info line that looks complete but is not.
            ModeMissing = true;
            return show == "always" ? "no mode" : "";
        }

        string bank = State.BankName;
        if (bank.Length == 0 || bank.StartsWith("STR_", StringComparison.OrdinalIgnoreCase)) bank = State.Bank;
        if (bank.Length == 0)
        {
            ModeMissing = true;
            return show == "always" ? "no mode" : "";
        }
        // Most applications only ever have the one bank, so "Default" is noise, not mode.
        if (show != "always" && bank.Equals("Default", StringComparison.OrdinalIgnoreCase)) return "";
        return bank;
    }

    /// The mode string the info line will draw, annotated for --dump-labels.
    public string ModeLabelForDump()
    {
        string m = BankLabel();
        if (m.Length == 0)
            return ModeMissing ? "(none - no bank reported)"
                               : "(hidden - bank is 'Default'; ShowBank=always overrides)";
        return "'" + m + "'" + (ModeMissing ? "  (placeholder)" : "");
    }

    /// The chip font. Shared by Chip and ChipW so the width reserved is the width drawn.
    Font ChipFont() { return F(6.5 * T.TextScale, FontStyle.Regular); }

    /// Width of one chip: wide enough for its label, never below the 24px that three-letter
    /// labels have always used. A fixed 24 was fine for ROT/PAN/DOM at the base text size
    /// and nowhere else - LOCK fills it exactly with no inset, and TextSize=medium/large
    /// pushes even DOM past the edge of the box.
    int ChipW(Graphics g, string label)
    {
        return Math.Max(24, (int)Math.Ceiling(g.MeasureString(label, ChipFont()).Width) + 6);
    }

    int Chip(Graphics g, int x, Rectangle r, string label, bool on)
    {
        int h = Math.Min(14, r.Height - 4), w = ChipW(g, label);
        int y = r.Y + (r.Height - h) / 2;
        g.FillRectangle(B(on ? T.Accent : Col.Mix(CBack, CFore, 0.10)), x, y, w, h);
        Font f = ChipFont();
        var sz = g.MeasureString(label, f);
        g.DrawString(label, f, B(on ? CBack : T.Dim),
                     x + (w - sz.Width) / 2, y + (h - sz.Height) / 2 + 1);
        return x + w + 2;
    }

    string ResolveInfoImage()
    {
        if (Cfg == null || Cfg.InfoImage.Length == 0) return "";
        return ResolveSource(Cfg.InfoImage, Cfg);
    }

    /// <Source> is either a literal path or a [namespace:file] token resolved against the
    /// xmlns declarations at the top of LCDCfg.xml.
    public static string ResolveSource(string src, LcdCfgDoc cfg)
    {
        if (src == null || src.Length == 0) return "";
        src = src.Trim();
        if (src.StartsWith("[") && src.EndsWith("]"))
        {
            string inner = src.Substring(1, src.Length - 2);
            int colon = inner.IndexOf(':');
            if (colon > 0)
            {
                string ns = inner.Substring(0, colon), file = inner.Substring(colon + 1);
                string dir;
                if (cfg != null && cfg.ImageDirs.TryGetValue(ns, out dir))
                {
                    try { return Path.Combine(dir.Replace('/', Path.DirectorySeparatorChar), file); }
                    catch { return ""; }
                }
                return file;
            }
            return inner;
        }
        return src;
    }

    class TileLayout
    {
        public Rectangle Area;
        public int Cols, Rows, TileW, TileH, Pad, Shown;
        public int GroupEvery, GroupGap;

        /// Total extra width consumed by group gaps to the left of `col`.
        public int GapsBefore(int col)
        {
            if (GroupEvery <= 0 || GroupGap <= 0) return 0;
            return (col / GroupEvery) * GroupGap;
        }

        /// Grouping is a nicety; drop it rather than squeeze tiles below legibility.
        public bool TileWWouldUnderflow(Rectangle area, int gapTotal)
        {
            return (area.Width - Pad * (Cols + 1) - gapTotal) / Cols < 24;
        }
    }

    TileLayout Plan(Rectangle area)
    {
        var l = new TileLayout();
        l.Area = area;
        l.Pad = T.Pad;
        Truncated = 0;
        if (SlotList.Count == 0) return l;
        l.Cols = Math.Max(1, Math.Min(T.Cols, SlotList.Count));
        l.Rows = (SlotList.Count + l.Cols - 1) / l.Cols;

        // A 640x150 panel cannot show 39 slots legibly at any column count. Cap the rows at
        // whatever keeps a tile at least 15 px tall and report the overflow in the info
        // line rather than silently dropping it.
        int maxRows = Math.Max(1, (area.Height - l.Pad) / (15 + l.Pad));
        if (l.Rows > maxRows) { l.Rows = maxRows; Truncated = SlotList.Count - l.Rows * l.Cols; }

        // The group gaps sit between columns, so there is one fewer than the naive count
        // when the column total is an exact multiple of the group size.
        l.GroupEvery = T.GroupEvery;
        l.GroupGap = T.GroupGap;
        int gapTotal = l.GapsBefore(l.Cols - 1);
        if (l.Cols - 1 <= 0 || l.TileWWouldUnderflow(area, gapTotal)) { l.GroupEvery = 0; l.GroupGap = 0; gapTotal = 0; }

        l.TileW = (area.Width - l.Pad * (l.Cols + 1) - gapTotal) / l.Cols;
        l.TileH = (area.Height - l.Pad * (l.Rows + 1)) / l.Rows;
        if (l.TileW < 8 || l.TileH < 8) return l;
        l.Shown = Math.Min(SlotList.Count, l.Rows * l.Cols);
        return l;
    }

    void DrawTiles(Graphics g, TileLayout l)
    {
        for (int i = 0; i < l.Shown; i++)
        {
            int c = i % l.Cols, rw = i / l.Cols;
            var rect = new Rectangle(l.Area.X + l.Pad + c * (l.TileW + l.Pad) + l.GapsBefore(c),
                                     l.Area.Y + l.Pad + rw * (l.TileH + l.Pad), l.TileW, l.TileH);
            DrawTile(g, rect, SlotList[i]);
        }
    }

    void DrawTile(Graphics g, Rectangle r, SlotInfo si)
    {
        bool press = Pressed.Contains(si.V3dk);
        bool empty = si.Action.Length == 0;
        Color back = press ? CPress : (empty ? T.TileDimBack : CTileBack);
        Color fore = press ? T.PressFore : (empty ? T.TileDimFore : CTileFore);
        g.FillRectangle(B(back), r);
        g.DrawRectangle(P(press ? T.Accent : (empty ? Col.Mix(back, CBack, 0.4) : T.TileBorder)),
                        r.X, r.Y, r.Width - 1, r.Height - 1);

        double pt = Math.Max(6.0, Math.Min(10.5, r.Height * 0.30)) * T.TextScale;
        if (r.Width < 60) pt = Math.Min(pt, 7.5 * T.TextScale);
        Font f = F(pt, FontStyle.Regular);

        Bitmap icon = null;
        if (T.WantIcons) icon = Icons.Get(si.IconKey);
        string text = T.WantText ? si.Label : "";

        int inner = 3;
        if (icon != null && text.Length > 0)
        {
            int isz = Math.Min(20, Math.Min(r.Height - 6, r.Width - 8));
            bool canStack = r.Height >= 30 && isz >= 10;
            bool canBeside = r.Width >= 64 && isz >= 10;
            // "above" matches the native panel and leaves the label the full tile width,
            // so a name like "Create Part Studio in context" truncates far later.
            bool stack = T.IconPlacement == "above" ? canStack
                       : T.IconPlacement == "beside" ? false
                       : !canBeside && canStack;
            if (stack)
            {
                isz = Math.Min(isz, Math.Max(10, r.Height / 2 - 4));
                int th2 = (int)Math.Ceiling(f.GetHeight(g));
                g.DrawImage(icon, new Rectangle(r.X + (r.Width - isz) / 2, r.Y + 4, isz, isz));
                DrawTextIn(g, text, f, fore, new Rectangle(r.X + 2, r.Y + 4 + isz, r.Width - 4, Math.Max(th2, r.Height - isz - 8)), true);
            }
            else if (canBeside)
            {
                isz = Math.Min(16, isz);
                int tx = r.X + inner + isz + 4;
                g.DrawImage(icon, new Rectangle(r.X + inner + 1, r.Y + (r.Height - isz) / 2, isz, isz));
                DrawTextIn(g, text, f, fore, new Rectangle(tx, r.Y, r.Right - tx - inner, r.Height), false);
            }
            else DrawTextIn(g, text, f, fore, Rectangle.Inflate(r, -inner, 0), true);
        }
        else if (icon != null)
        {
            int isz = Math.Min(24, Math.Min(r.Height - 4, r.Width - 4));
            g.DrawImage(icon, new Rectangle(r.X + (r.Width - isz) / 2, r.Y + (r.Height - isz) / 2, isz, isz));
        }
        else if (text.Length > 0)
            DrawTextIn(g, text, f, fore, Rectangle.Inflate(r, -inner, 0), true);
    }

    void DrawTextIn(Graphics g, string text, Font f, Color c, Rectangle r, bool center)
    {
        string s = FitText(g, text, f, r.Width);
        var sz = g.MeasureString(s, f);
        float x = center ? r.X + (r.Width - sz.Width) / 2 : r.X;
        float y = r.Y + (r.Height - sz.Height) / 2;
        g.DrawString(s, f, B(c), x, y);
    }

    /// Trim to fit, with a single-character ellipsis so a clipped label still reads as
    /// clipped. Two-line wrapping was tried and is worse: 15-20 px of tile height only
    /// fits one line of legible text.
    string FitText(Graphics g, string s, Font f, int maxW)
    {
        if (s == null) return "";
        if (maxW <= 4) return "";
        if (g.MeasureString(s, f).Width <= maxW) return s;
        for (int n = s.Length - 1; n > 0; n--)
        {
            string t = s.Substring(0, n) + ".";
            if (g.MeasureString(t, f).Width <= maxW) return t;
        }
        return "";
    }
}

// ============================================================================
//  HID button code -> V3DK
// ============================================================================
static class KeyMap
{
    // HID button usage n  ->  V3DK name. Report 0x03 bit n (0-based) is usage n+1, and
    // report 0x1C carries the usage as a scalar. See the protocol reference, section 2.5.
    static readonly string[] ByUsage = {
        null,
        "V3DK_MENU","V3DK_FIT","V3DK_TOP","V3DK_LEFT","V3DK_RIGHT","V3DK_FRONT",
        "V3DK_BOTTOM","V3DK_BACK","V3DK_ROLL_CW","V3DK_ROLL_CCW","V3DK_ISO1","V3DK_ISO2",
        "V3DK_1","V3DK_2","V3DK_3","V3DK_4","V3DK_5","V3DK_6","V3DK_7","V3DK_8",
        "V3DK_9","V3DK_10","V3DK_ESC","V3DK_ALT","V3DK_SHIFT","V3DK_CTRL",
        "V3DK_ROTATE","V3DK_PANZOOM","V3DK_DOMINANT","V3DK_PLUS","V3DK_MINUS" };

    public static string FromUsage(int usage)
    {
        if (usage >= 1 && usage < ByUsage.Length) return ByUsage[usage];
        return null;
    }

    /// Codes above 31 are the Enterprise's extra keys (Tab, Space, Enter, Delete, 11, 12,
    /// the View keys). They use a separate code space that is not mapped to names yet -
    /// observed values are 36, 37, 77, 78, 103, 104, 175, 176. --learn-keys plus the
    /// [extended-keys] section of theme.ini is how a user pins them down.
    public static string FromCode(int code, Dictionary<int, string> ext)
    {
        if (code <= 0) return null;
        if (code <= 31) return FromUsage(code);
        string v;
        if (ext != null && ext.TryGetValue(code, out v)) return v;
        return null;
    }
}

// ============================================================================
//  where 3DxWare keeps its files
// ============================================================================
static class Paths
{
    public static string LcdCfg, State, GlobalProfile;
    public static List<string> CfgDirs = new List<string>();
    public static List<string> ImageDirs = new List<string>();

    static string Env(string n)
    {
        string v = Environment.GetEnvironmentVariable(n);
        return v == null ? "" : v;
    }

    public static void Discover()
    {
        // LCDCfg.xml and 3DxServiceState.xml have been seen under LOCALAPPDATA; the
        // per-application profiles live under APPDATA with the shipped defaults in
        // Program Files. Search both roots for both files rather than assuming.
        //
        // The two files are NOT siblings. On 10.8.x LCDCfg.xml is written into the Cfg
        // subdirectory but 3DxServiceState.xml is written one level up, in 3DxWare
        // itself. Searching only Cfg finds the config and silently misses the state,
        // which costs the live button bank - i.e. the mode - and makes every button
        // label resolve against whatever bank the profile defaults to. Search both
        // levels under both roots.
        var roots = new List<string>();      // searched for the individual files
        var cfgRoots = new List<string>();   // searched for per-application profiles
        foreach (string e in new string[] { "LOCALAPPDATA", "APPDATA" })
        {
            string v = Env(e);
            if (v.Length == 0) continue;
            string bas = Path.Combine(v, Path.Combine("3Dconnexion", "3DxWare"));
            string cfg = Path.Combine(bas, "Cfg");
            cfgRoots.Add(cfg);
            roots.Add(cfg);
            roots.Add(bas);
        }
        string pf = Env("ProgramFiles");
        if (pf.Length == 0) pf = @"C:\Program Files";
        string core = Path.Combine(pf, Path.Combine("3Dconnexion", Path.Combine("3DxWare", "3DxWinCore")));
        string coreCfg = Path.Combine(core, "Cfg");

        foreach (string r in roots)
        {
            if (LcdCfg == null && Exists(Path.Combine(r, "LCDCfg.xml"))) LcdCfg = Path.Combine(r, "LCDCfg.xml");
            if (State == null && Exists(Path.Combine(r, "3DxServiceState.xml"))) State = Path.Combine(r, "3DxServiceState.xml");
            if (GlobalProfile == null && Exists(Path.Combine(r, "Global.xml"))) GlobalProfile = Path.Combine(r, "Global.xml");
        }
        // user profiles win over the shipped ones
        foreach (string r in cfgRoots) if (Directory.Exists(r)) CfgDirs.Add(r);
        if (Directory.Exists(coreCfg)) CfgDirs.Add(coreCfg);
        if (GlobalProfile == null && Exists(Path.Combine(coreCfg, "Global.xml"))) GlobalProfile = Path.Combine(coreCfg, "Global.xml");

        string glyphs = Path.Combine(coreCfg, Path.Combine("images", "3DxService"));
        if (Directory.Exists(glyphs)) ImageDirs.Add(glyphs);
        string devImages = Path.Combine(core, "images");
        if (Directory.Exists(devImages)) ImageDirs.Add(devImages);

        // Offline fallback: a copy of the glyph set next to the exe, or the harvest tree
        // in this repository. Lets --preview work with no 3DxWare installed at all.
        string here = AppDir();
        foreach (string rel in new string[] {
            Path.Combine("images", "3DxService"),
            Path.Combine("..", Path.Combine("harvest", Path.Combine("images", "3DxService"))) })
        {
            string p = Path.Combine(here, rel);
            if (Directory.Exists(p)) ImageDirs.Add(p);
        }
    }

    public static string AppDir()
    {
        try
        {
            string p = System.Reflection.Assembly.GetExecutingAssembly().Location;
            string d = Path.GetDirectoryName(p);
            if (d != null && d.Length > 0) return d;
        }
        catch { }
        return Directory.GetCurrentDirectory();
    }

    static bool Exists(string p)
    {
        try { return File.Exists(p); }
        catch { return false; }
    }
}

// ============================================================================
//  brightness (HID feature report 0x11, 0..100)
// ============================================================================
static class Backlight
{
    [DllImport("hid.dll", SetLastError = true)]
    static extern bool HidD_SetFeature(IntPtr h, byte[] b, int n);

    public static bool Set(int pct)
    {
        if (pct < 0) return false;
        if (pct > 100) pct = 100;
        var hidGuid = new Guid("4D1E55B2-F16F-11CF-88CB-001111000030");
        foreach (string p in Usb.FindPaths(hidGuid))
        {
            if (p.IndexOf("vid_256f&pid_c633", StringComparison.OrdinalIgnoreCase) < 0) continue;
            IntPtr h = W.CreateFile(p, W.GENERIC_READ | W.GENERIC_WRITE,
                W.FILE_SHARE_READ | W.FILE_SHARE_WRITE, IntPtr.Zero, W.OPEN_EXISTING, 0, IntPtr.Zero);
            if (h == (IntPtr)(-1)) continue;
            try { return HidD_SetFeature(h, new byte[] { 0x11, (byte)pct }, 2); }
            finally { W.CloseHandle(h); }
        }
        return false;
    }
}

// ============================================================================
//  main
// ============================================================================
/// A cross-process "please stop now" signal.
///
/// Ctrl+C and closing the console window are fine when there *is* a console, but the tray
/// app runs the shim hidden, and a hidden process has no window to close. Killing it is not
/// an option: a writer killed mid-payload leaves the panel counting down bytes that never
/// arrive, and only re-enumerating the device clears that. So the shim waits on a named
/// event, and anything that wants it to stop sets that event and waits for the exit.
///
/// The name is Local\ rather than Global\ deliberately - this is per-session, needs no
/// privileges, and two users switched on one machine do not stop each other's shim.
static class StopSignal
{
    public const string Name = @"Local\SmeShim.Stop.v1";

    public static EventWaitHandle CreateForOwner()
    {
        bool created;
        var h = new EventWaitHandle(false, EventResetMode.ManualReset, Name, out created);
        h.Reset();      // a stale set state from a previous run would stop us instantly
        return h;
    }

    /// True if a shim was running and has been asked to stop.
    public static bool SignalRunning()
    {
        EventWaitHandle h;
        try { h = EventWaitHandle.OpenExisting(Name); }
        catch (WaitHandleCannotBeOpenedException) { return false; }
        catch (Exception) { return false; }
        using (h) { h.Set(); return true; }
    }

    /// Signal, then wait for the shim to actually go.
    ///
    /// Stopping is not instant and must not be hurried. The signal is polled at the top of
    /// the render loop, but the loop can be inside a frame submit when it arrives, and the
    /// shim correctly finishes that frame and drains the writer before exiting rather than
    /// tearing a payload in half. Under USB backpressure that has taken several seconds.
    /// So the caller waits; it never kills.
    ///
    /// Returns 0 stopped, 3 nothing was running, 4 asked but still running.
    public static int StopAndWait(int timeoutMs)
    {
        var before = System.Diagnostics.Process.GetProcessesByName("SmeShim");
        var others = new List<System.Diagnostics.Process>();
        int me = System.Diagnostics.Process.GetCurrentProcess().Id;
        foreach (var p in before) if (p.Id != me) others.Add(p);

        if (!SignalRunning())
        {
            Console.WriteLine(others.Count == 0
                ? "nothing to stop."
                : "no shim is listening for a stop signal (an older build?).");
            return 3;
        }
        if (others.Count == 0) { Console.WriteLine("stop signalled."); return 0; }

        var sw = System.Diagnostics.Stopwatch.StartNew();
        foreach (var p in others)
        {
            int left = timeoutMs - (int)sw.ElapsedMilliseconds;
            if (left > 0) try { p.WaitForExit(left); } catch { }
        }
        bool alive = false;
        foreach (var p in others) try { if (!p.HasExited) alive = true; } catch { }
        if (alive)
        {
            Console.WriteLine("still running after {0} ms.", sw.ElapsedMilliseconds);
            Console.WriteLine("Do NOT kill it: a writer killed mid-payload leaves the panel showing");
            Console.WriteLine("noise until the device is unplugged and replugged. Give it longer.");
            return 4;
        }
        Console.WriteLine("stopped cleanly in {0} ms.", sw.ElapsedMilliseconds);
        return 0;
    }
}

class ShimMain
{
    static Theme theme;
    static Resolver resolver;
    static ShimRenderer renderer;
    static LcdCfgDoc cfg;
    static StateDoc state;
    static string slotSpec, forcedProfile;
    static bool verbose;
    static readonly object modelLock = new object();
    static volatile bool modelDirty = true;
    static string modelSig = "";

    static int Main(string[] args)
    {
        string themeName = "dark", themeFile = null, preview = null;
        bool dumpLabels = false, learnKeys = false, once = false, noHid = false;
        string fakePress = null;
        // Frames only go out when something actually changes, so this is not a continuous
        // stream: it caps how fast a burst of changes is allowed to redraw. Kept modest
        // because a full-frame redraw of this content is ~6 kB, and sustained ~130 kB/s on
        // a shared USB controller is what made the whole machine stutter during testing.
        double fps = 15;
        long refreshMs = 30000;
        int posterize = -1, brightness = -1, cols = -1;
        string infoPos = null;
        var extraImages = new List<string>();
        var extraCfgDirs = new List<string>();
        string lcdcfgPath = null, statePath = null;

        foreach (string a in args)
        {
            if (!a.StartsWith("--")) { Console.WriteLine("unexpected argument: " + a); return 1; }
            int eq = a.IndexOf('=');
            string k = (eq < 0 ? a.Substring(2) : a.Substring(2, eq - 2)).ToLowerInvariant();
            string v = eq < 0 ? "" : a.Substring(eq + 1);
            switch (k)
            {
                case "help": Usage(); return 0;
                case "theme": themeName = v; break;
                case "theme-file": themeFile = v; break;
                case "follow-native": themeName = "native"; break;
                case "lcdcfg": lcdcfgPath = v; break;
                case "state": statePath = v; break;
                case "profile": forcedProfile = v; break;
                case "cfgdir": extraCfgDirs.Add(v); break;
                case "images": extraImages.Add(v); break;
                case "slots": slotSpec = v; break;
                case "cols": case "columns": cols = int.Parse(v); break;
                case "info": infoPos = v.ToLowerInvariant(); break;
                case "posterize": case "quality": posterize = int.Parse(v); break;
                case "brightness": brightness = int.Parse(v); break;
                case "fps": fps = double.Parse(v, CultureInfo.InvariantCulture); break;
                case "refresh": refreshMs = (long)(double.Parse(v, CultureInfo.InvariantCulture) * 1000); break;
                case "preview": preview = v.Length > 0 ? v : "shim-preview.png"; break;
                case "press": fakePress = v; break;
                case "dump-labels": dumpLabels = true; break;
                case "learn-keys": learnKeys = true; break;
                case "once": once = true; break;
                case "no-hid": noHid = true; break;
                case "verbose": verbose = true; break;
                case "stop": return StopSignal.StopAndWait(20000);
                default: Console.WriteLine("unknown option --" + k); return 1;
            }
        }

        string themeNote;
        if (themeFile == null)
            foreach (string dir in new string[] { Paths.AppDir(), Directory.GetCurrentDirectory() })
            {
                string p = Path.Combine(dir, "theme.ini");
                if (File.Exists(p)) { themeFile = p; break; }
            }
        theme = Theme.Load(themeName, themeFile, out themeNote);
        if (posterize >= 0) theme.Posterize = posterize;
        if (cols > 0) theme.Cols = cols;
        if (infoPos != null) theme.InfoPos = infoPos;
        if (slotSpec == null) slotSpec = theme.Slots;
        if (themeNote != null && (verbose || themeNote.StartsWith("WARNING"))) Console.WriteLine(themeNote);

        Paths.Discover();
        if (lcdcfgPath != null) Paths.LcdCfg = lcdcfgPath;
        if (statePath != null) Paths.State = statePath;
        foreach (string d in extraCfgDirs) Paths.CfgDirs.Insert(0, d);
        foreach (string d in extraImages) Paths.ImageDirs.Insert(0, d);

        if (learnKeys) return LearnKeys();

        Display.Fit = Display.FitMode.Native;      // we render at exactly 640x150
        Display.Posterize = Math.Max(0, Math.Min(3, theme.Posterize));

        renderer = new ShimRenderer();
        renderer.T = theme;
        if (!Reload(true)) return 2;

        if (fakePress != null)
            foreach (string v in fakePress.Split(new char[] { ',', '+' }, StringSplitOptions.RemoveEmptyEntries))
                renderer.Pressed.Add(Slots_.Canon(v));

        if (dumpLabels) { DumpLabels(); return 0; }
        if (preview != null) return Preview(preview);

        // ---- live ----
        bool opened;
        try { opened = Usb.Open(); }
        catch (Exception ex)
        {
            // setupapi / winusb are Windows-only; the offline paths above are not, so say
            // so plainly instead of throwing a stack trace at a curious user.
            Console.WriteLine("ERROR: cannot reach WinUSB (" + ex.Message + ")");
            Console.WriteLine("Live streaming is Windows-only. --preview and --dump-labels work anywhere.");
            return 2;
        }
        if (!opened)
        {
            Console.WriteLine();
            Console.WriteLine("The vendor interface is exclusive and 3DxService claims it while it is running.");
            Console.WriteLine("Use shim.ps1, which stops 3DxService, starts this, then restarts 3DxService.");
            return 2;
        }

        int wantBright = theme.Intensity;
        if (brightness >= 0) wantBright = brightness;
        else if (wantBright < 0 && cfg != null) wantBright = cfg.Intensity;
        if (wantBright >= 0)
        {
            bool ok = Backlight.Set(wantBright);
            if (verbose) Console.WriteLine("brightness {0} -> {1}", wantBright, ok ? "ok" : "failed");
        }

        PuckReader puck = null;
        if (!noHid)
        {
            puck = new PuckReader();
            if (!puck.Open())
            {
                Console.WriteLine("warning: could not open the HID interface - no live press highlight");
                puck = null;
            }
        }

        var watchers = new List<FileSystemWatcher>();
        WatchFile(watchers, Paths.LcdCfg);
        WatchFile(watchers, Paths.State);

        var stream = new Streamer();
        stream.TargetFps = fps;
        stream.MaxKBps = 0;
        stream.Start();

        Console.WriteLine("SmeShim - theme '{0}', {1} slots, {2:f0} fps target. Ctrl+C to stop.",
            theme.Name, renderer.SlotList.Count, fps);
        Console.WriteLine("watching {0}", Paths.LcdCfg == null ? "(no LCDCfg.xml found)" : Paths.LcdCfg);

        bool stop = false;
        Console.CancelKeyPress += delegate(object s, ConsoleCancelEventArgs e) { e.Cancel = true; stop = true; };
        // Also stoppable without a console, so the tray app can shut a hidden shim down
        // gracefully instead of killing it. See StopSignal.
        EventWaitHandle stopEvent = null;
        try { stopEvent = StopSignal.CreateForOwner(); } catch { }

        var fbPool = new byte[][] { new byte[Display.RAW], new byte[Display.RAW] };
        int fbIndex = 0;
        var sw = System.Diagnostics.Stopwatch.StartNew();
        long lastReport = 0, lastReload = 0, lastSent = 0;
        var pressed = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        string lastSig = null;

        while (!stop)
        {
            if (stopEvent != null && stopEvent.WaitOne(0)) break;
            long now = sw.ElapsedMilliseconds;

            // Debounced reload: 3DxService deletes LCDCfg.xml and regenerates it, so a
            // watcher event can arrive while the file is half-written or absent.
            if (modelDirty && now - lastReload > 250)
            {
                lastReload = now;
                modelDirty = false;
                bool ok = Reload(false);
                if (!ok && verbose) Console.WriteLine("reload failed, keeping the last good frame");
                renderer.StatusNote = ok ? "" : "stale";
            }

            // Nothing is sent while nothing changes, which is the point - an idle shim uses
            // no bus at all. But that also means a frame lost to a hiccup would stay lost,
            // so resend periodically. At ~6 kB every 30 s this costs about 0.2 kB/s.
            if (refreshMs > 0 && now - lastSent > refreshMs) lastSig = null;

            pressed.Clear();
            if (puck != null)
            {
                uint bits = puck.Buttons;
                for (int i = 0; i < 31; i++)
                    if ((bits & (1u << i)) != 0)
                    {
                        string v = KeyMap.FromUsage(i + 1);
                        if (v != null) pressed.Add(v);
                    }
                // extended keys exist only in report 0x1C
                string ev = KeyMap.FromCode(puck.Code1C, theme.ExtendedKeys);
                if (ev != null) pressed.Add(ev);
            }

            string sig;
            lock (modelLock) sig = modelSig + "\x01" + renderer.StatusNote + "\x01" + Signature(pressed);
            if (sig != lastSig && stream.WantsFrame)
            {
                lastSig = sig;
                lastSent = now;
                lock (modelLock)
                {
                    renderer.Pressed = new HashSet<string>(pressed, StringComparer.OrdinalIgnoreCase);
                    byte[] fb = fbPool[fbIndex]; fbIndex ^= 1;
                    Display.FromBitmapInto(renderer.Render(), fb);
                    stream.Submit(fb);
                }
                if (once) { Thread.Sleep(600); break; }
            }
            else Thread.Sleep(4);

            if (now - lastReport > 2000)
            {
                lastReport = now;
                Console.Write("\r  {0}  -  {1}   ", stream.StatusLine(),
                    cfg == null ? "(no config)" : Truncate(cfg.InfoText.Length > 0 ? cfg.InfoText : cfg.AppName, 24));
            }
        }

        Console.WriteLine();
        Console.WriteLine("stopping: {0}", stream.StatusLine());

        // This is the part that must complete: it drains the encoder and writer so the
        // device is never left mid-payload. Its joins are bounded, so it always returns.
        stream.Stop();

        // Everything below is ordinary handle cleanup and is NOT payload-critical - the
        // panel is already safe. It can still block indefinitely, though: closing the HID
        // reader can sit on a ReadFile that never completes, and a shim stuck there is
        // unstoppable and holds the exclusive interface forever, which is exactly the
        // state that forces a user to kill it and risk the panel. So give it a moment on
        // another thread and then leave regardless.
        var cleanup = new Thread(delegate()
        {
            foreach (var w in watchers) try { w.EnableRaisingEvents = false; w.Dispose(); } catch { }
            if (puck != null) try { puck.Close(); } catch { }
            try { Usb.Close(); } catch { }
            if (stopEvent != null) try { stopEvent.Close(); } catch { }
        });
        cleanup.IsBackground = true;
        cleanup.Start();
        if (!cleanup.Join(3000))
            Console.WriteLine("(cleanup did not finish; exiting anyway - the frame stream was already drained)");

        Console.Out.Flush();
        // Not `return 0`: a foreground thread parked in a driver call would keep the
        // process alive after Main returns, which is the hang this avoids.
        Environment.Exit(0);
        return 0;
    }

    static string Truncate(string s, int n)
    {
        if (s == null) return "";
        return s.Length <= n ? s : s.Substring(0, n - 1) + ".";
    }

    static string Signature(HashSet<string> pressed)
    {
        var l = new List<string>(pressed);
        l.Sort(StringComparer.OrdinalIgnoreCase);
        return string.Join(",", l.ToArray());
    }

    static void WatchFile(List<FileSystemWatcher> list, string path)
    {
        if (path == null) return;
        try
        {
            string dir = Path.GetDirectoryName(path);
            if (dir == null || !Directory.Exists(dir)) return;
            var w = new FileSystemWatcher(dir, Path.GetFileName(path));
            w.NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.Size | NotifyFilters.FileName | NotifyFilters.CreationTime;
            FileSystemEventHandler h = delegate(object s, FileSystemEventArgs e) { modelDirty = true; };
            w.Changed += h; w.Created += h; w.Deleted += h;
            w.Renamed += delegate(object s, RenamedEventArgs e) { modelDirty = true; };
            w.EnableRaisingEvents = true;
            list.Add(w);
        }
        catch (Exception ex) { Console.WriteLine("warning: cannot watch " + path + ": " + ex.Message); }
    }

    /// Re-read the config and rebuild the slot list. Keeps the previous model on failure,
    /// because a failed read is usually a half-written file rather than a real problem.
    static bool Reload(bool firstTime)
    {
        LcdCfgDoc newCfg = null;
        StateDoc newState = null;
        string err = null;

        if (Paths.LcdCfg != null)
        {
            for (int attempt = 0; attempt < 3 && newCfg == null; attempt++)
            {
                try { newCfg = LcdCfgDoc.Load(Paths.LcdCfg); }
                catch (Exception ex) { err = ex.Message; Thread.Sleep(120); }
            }
        }
        else if (firstTime) err = "LCDCfg.xml not found";

        if (Paths.State != null)
        {
            try { newState = StateDoc.Load(Paths.State); }
            catch (Exception ex) { if (verbose) Console.WriteLine("state: " + ex.Message); }
        }

        if (newCfg == null && cfg == null && !firstTime) return false;
        if (newCfg == null && firstTime && Paths.LcdCfg == null)
        {
            Console.WriteLine("ERROR: no LCDCfg.xml found. 3DxService writes it to");
            Console.WriteLine("  %LOCALAPPDATA%\\3Dconnexion\\3DxWare\\Cfg\\LCDCfg.xml");
            Console.WriteLine("Pass --lcdcfg=<path> to point at one (a harvested sample works offline).");
            return false;
        }
        if (newCfg == null && firstTime)
        {
            Console.WriteLine("ERROR: could not read " + Paths.LcdCfg + ": " + err);
            return false;
        }
        if (newCfg == null) return false;

        var r = new Resolver();
        r.CfgDirs.AddRange(Paths.CfgDirs);
        r.ImageDirs.AddRange(Paths.ImageDirs);
        // The image directories LCDCfg.xml itself declares are authoritative on a machine
        // with 3DxWare installed; keep ours as fallbacks behind them.
        int ins = 0;
        foreach (var kv in newCfg.ImageDirs)
        {
            string d = kv.Value;
            if (d == null || d.Length == 0) continue;
            try { d = Path.GetFullPath(d.Replace('/', Path.DirectorySeparatorChar)); }
            catch { continue; }
            if (Directory.Exists(d)) r.ImageDirs.Insert(ins++, d);
        }
        r.AppName = newCfg.AppName.Length > 0 ? newCfg.AppName : (newState == null ? "" : newState.AppName);

        string profile = forcedProfile;
        if (profile == null && newState != null && newState.CfgFile.Length > 0) profile = newState.CfgFile;
        if (profile == null && r.AppName.Length > 0)
        {
            // no state file: guess <AppName>.xml in the profile dirs
            foreach (string dir in r.CfgDirs)
            {
                string p = Path.Combine(dir, r.AppName + ".xml");
                if (File.Exists(p)) { profile = p; break; }
            }
        }
        r.BuildChain(profile, Paths.GlobalProfile);

        string bank = newState == null ? "" : newState.Bank;
        var actions = r.Actions(bank);
        var slots = Slots_.Expand(slotSpec, newCfg, actions);
        var list = new List<SlotInfo>();
        foreach (string v in slots)
        {
            SlotInfo si = r.Resolve(v, actions);
            if (!theme.ShowUnassigned && si.Action.Length == 0) continue;
            list.Add(si);
        }

        // What the frame will actually look like. 3DxServiceState.xml is rewritten for
        // reasons that change nothing on screen, so compare rendered content rather than
        // treating every reload as a reason to push a frame down the bus.
        var sb = new StringBuilder();
        sb.Append(newCfg.InfoText).Append('\x1f').Append(newCfg.AppName).Append('\x1f')
          .Append(newCfg.InfoImage).Append('\x1f').Append(newCfg.Intensity).Append('\x1f')
          .Append(newCfg.FilterRotation).Append(newCfg.FilterPanZoom).Append(newCfg.FilterDominant).Append('\x1f')
          .Append(newState == null ? "-" : newState.Bank).Append('\x1f')
          .Append(newState == null ? "-" : newState.BankName).Append('\x1e');
        foreach (SlotInfo si in list)
            sb.Append(si.V3dk).Append('\x1f').Append(si.Action).Append('\x1f')
              .Append(si.Label).Append('\x1f').Append(si.IconKey.Length).Append('\x1e');

        lock (modelLock)
        {
            cfg = newCfg;
            state = newState;
            resolver = r;
            renderer.Cfg = newCfg;
            renderer.State = newState;
            renderer.SlotList = list;
            modelSig = sb.ToString();
        }
        if (verbose)
            foreach (string wr in r.Warnings) Console.WriteLine("  note: " + wr);
        return true;
    }

    // ---- offline paths ------------------------------------------------------

    static void DumpLabels()
    {
        Console.WriteLine("LCDCfg      : {0}", cfg.Path);
        Console.WriteLine("device      : {0} ({1}:{2})", cfg.DeviceName, cfg.Vid, cfg.Pid);
        Console.WriteLine("info line   : text='{0}' app='{1}'", cfg.InfoText, cfg.AppName);
        Console.WriteLine("info image  : {0}", cfg.InfoImage.Length == 0 ? "(none)" : cfg.InfoImage);
        Console.WriteLine("             -> {0}", ShimRenderer.ResolveSource(cfg.InfoImage, cfg));
        Console.WriteLine("layout      : style={0} textsize={1} intensity={2}", cfg.ButtonStyle, cfg.TextSize, cfg.Intensity);
        Console.WriteLine("native cols : back={0} fore={1} tile={2} tilefore={3} press={4}",
            Hex(cfg.HasBack, cfg.Back), Hex(cfg.HasFore, cfg.Fore), Hex(cfg.HasTileBack, cfg.TileBack),
            Hex(cfg.HasTileFore, cfg.TileFore), Hex(cfg.HasPress, cfg.Press));
        // All three are still reported here even though the panel draws two: <PanZoom> is
        // the rotation lock, so the panel labels it LOCK, and <Rotation> has never been seen
        // to change. RUNBOOK 10.7.
        Console.WriteLine("filters     : rotation={0} panzoom={1} dominant={2}  (LOCK chip = panzoom)",
            cfg.FilterRotation, cfg.FilterPanZoom, cfg.FilterDominant);
        Console.WriteLine("slots in file: {0}", cfg.Slots.Count);
        if (state != null)
            Console.WriteLine("state       : app='{0}' exe='{1}' bank='{2}' bankname='{3}'",
                state.AppName, state.Exe, state.Bank, state.BankName);
        else
            Console.WriteLine("state       : (no 3DxServiceState.xml - the mode cannot be shown)");
        if (state != null) Console.WriteLine("profile     : {0}", state.CfgFile);
        // The mode - Part Studio / Assembly / Drawing - is what the info line shows next to
        // the application name, so print exactly what will be drawn.
        renderer.Cfg = cfg; renderer.State = state;
        Console.WriteLine("mode shown  : {0}", renderer.ModeLabelForDump());
        Console.WriteLine("profile chain:");
        if (resolver.Chain.Count == 0) Console.WriteLine("  (none - labels fall back to V3DK names)");
        foreach (Profile p in resolver.Chain)
        {
            var banks = new List<string>(p.Banks.Keys);
            Console.WriteLine("  {0}  id={1} banks=[{2}] actions={3} icons={4} macros={5}",
                Path.GetFileName(p.Path), p.Id, string.Join(",", banks.ToArray()),
                p.ActionNames.Count, p.ActionIcons.Count, p.Macros.Count);
        }
        foreach (string w in resolver.Warnings) Console.WriteLine("  note: " + w);
        Console.WriteLine();
        Console.WriteLine("{0,-18} {1,-34} {2,-16} {3,-8} {4}", "V3DK", "ActionID", "Label", "Icon", "Source");
        Console.WriteLine(new string('-', 104));
        int withAction = 0, withIcon = 0;
        foreach (SlotInfo si in renderer.SlotList)
        {
            if (si.Action.Length > 0) withAction++;
            string icon = "-";
            if (si.IconKey.StartsWith("data:", StringComparison.Ordinal)) icon = "embedded";
            else if (si.IconKey.Length > 0) icon = Path.GetFileName(si.IconKey);
            bool ok = Icons.Get(si.IconKey) != null;
            if (ok) withIcon++;
            else if (si.IconKey.Length > 0) icon = icon + "!";
            Console.WriteLine("{0,-18} {1,-34} {2,-16} {3,-8} {4}",
                si.V3dk, si.Action.Length == 0 ? "-" : si.Action, si.Label, icon, si.Source);
        }
        Console.WriteLine(new string('-', 104));
        Console.WriteLine("{0} slots shown, {1} assigned, {2} with a loadable icon",
            renderer.SlotList.Count, withAction, withIcon);
        foreach (string w in Icons.Warnings) Console.WriteLine("  icon note: " + w);
        Console.WriteLine("images searched:");
        foreach (string d in resolver.ImageDirs) Console.WriteLine("  " + d + (Directory.Exists(d) ? "" : "   (missing)"));
        // Labels inherited from Base.xml are STR_* tokens; if this table is empty they
        // all fall back to prettified ActionIDs, which is a visible downgrade.
        Console.WriteLine("string table: " + (Strings.Count > 0
            ? Strings.Count + " entries from " + Strings.LoadedFrom
            : "(none found - STR_* labels will fall back to prettified ActionIDs)"));
    }

    static string Hex(bool has, Color c)
    {
        if (!has) return "-";
        return "#" + c.R.ToString("x2") + c.G.ToString("x2") + c.B.ToString("x2");
    }

    /// Render one frame through the real BGR565 + posterize + deflate path and write the
    /// result as a PNG. What comes out is exactly what the panel would show, including the
    /// colour loss, and the payload size says whether the frame rate is achievable.
    static int Preview(string outPath)
    {
        Bitmap frame = renderer.Render();
        var fb = new byte[Display.RAW];
        Display.FromBitmapInto(frame, fb);
        byte[] payload = Display.Payload(fb, "fixed");
        double ms = 13.3 + payload.Length / (270.0 * 1024.0) * 1000.0;

        using (Bitmap decoded = Decode(fb))
            decoded.Save(outPath, ImageFormat.Png);

        Console.WriteLine("wrote {0}  ({1}x{2}, exactly what the panel would show)", outPath, Display.W, Display.H);
        Console.WriteLine("theme '{0}'  posterize {1}  slots {2}{3}",
            theme.Name, Display.Posterize, renderer.SlotList.Count,
            renderer.Truncated > 0 ? " (+" + renderer.Truncated + " did not fit)" : "");
        Console.WriteLine("payload {0} bytes ({1:f1}x compression) -> {2:f1} ms/frame, ceiling {3:f1} fps",
            payload.Length, (double)Display.RAW / payload.Length, ms, 1000.0 / ms);
        if (payload.Length > 5 * 1024)
            Console.WriteLine("note: over ~5 kB per frame, so 30 fps is out of reach for this content");
        return 0;
    }

    /// BGR565 back to RGB, so a preview shows the real quantisation.
    static Bitmap Decode(byte[] fb)
    {
        var bmp = new Bitmap(Display.W, Display.H, PixelFormat.Format24bppRgb);
        BitmapData bd = bmp.LockBits(new Rectangle(0, 0, Display.W, Display.H),
                                     ImageLockMode.WriteOnly, PixelFormat.Format24bppRgb);
        try
        {
            unsafe
            {
                byte* p = (byte*)bd.Scan0;
                for (int y = 0; y < Display.H; y++)
                {
                    byte* row = p + y * bd.Stride;
                    int o = y * Display.W * 2;
                    for (int x = 0; x < Display.W; x++)
                    {
                        int v = fb[o + x * 2] | (fb[o + x * 2 + 1] << 8);
                        int b5 = (v >> 11) & 0x1F, g6 = (v >> 5) & 0x3F, r5 = v & 0x1F;
                        row[x * 3 + 0] = (byte)((b5 << 3) | (b5 >> 2));
                        row[x * 3 + 1] = (byte)((g6 << 2) | (g6 >> 4));
                        row[x * 3 + 2] = (byte)((r5 << 3) | (r5 >> 2));
                    }
                }
            }
        }
        finally { bmp.UnlockBits(bd); }
        return bmp;
    }

    /// The extended keys (Tab, Space, Enter, Delete, 11, 12, View 1-3) are delivered only
    /// in report 0x1C and their code space is not mapped to names. This prints codes as
    /// they arrive so the mapping can be written into theme.ini once and for all.
    static int LearnKeys()
    {
        var puck = new PuckReader();
        if (!puck.Open()) { Console.WriteLine("ERROR: could not open the HID interface"); return 2; }
        Console.WriteLine("Press keys one at a time. Codes 1-31 are already named; anything else is new.");
        Console.WriteLine("Put the results in theme.ini:");
        Console.WriteLine();
        Console.WriteLine("  [extended-keys]");
        Console.WriteLine("  77 = V3DK_TAB");
        Console.WriteLine();
        Console.WriteLine("Ctrl+C to stop.");
        bool stop = false;
        Console.CancelKeyPress += delegate(object s, ConsoleCancelEventArgs e) { e.Cancel = true; stop = true; };
        int last = 0;
        var seen = new Dictionary<int, int>();
        while (!stop)
        {
            int c = puck.Code1C;
            if (c != last)
            {
                last = c;
                if (c != 0)
                {
                    int n;
                    seen.TryGetValue(c, out n);
                    seen[c] = n + 1;
                    string known = KeyMap.FromCode(c, theme.ExtendedKeys);
                    Console.WriteLine("  0x1C code {0,3}  0x{0:x2}   {1}", c,
                        known != null ? known : "UNMAPPED - name this one");
                }
            }
            Thread.Sleep(4);
        }
        puck.Close();
        Console.WriteLine();
        Console.WriteLine("codes seen: {0}", seen.Count);
        return 0;
    }

    static void Usage()
    {
        Console.WriteLine("SmeShim - re-render the native 3Dconnexion LCD content in your own theme.");
        Console.WriteLine();
        Console.WriteLine("  SmeShim [--theme=dark|light|native] [--fps=N] [--slots=SPEC] [--cols=N]");
        Console.WriteLine("          [--info=top|bottom|off] [--posterize=0..3] [--brightness=0..100]");
        Console.WriteLine();
        Console.WriteLine("offline (no hardware, no 3DxWare needed):");
        Console.WriteLine("  --preview=out.png       render one frame to a PNG, and report its payload size");
        Console.WriteLine("  --dump-labels          print the resolved V3DK -> label/icon table");
        Console.WriteLine("  --press=V3DK_6,V3DK_1  force a pressed state, to preview the highlight");
        Console.WriteLine("  --lcdcfg=PATH          read this LCDCfg.xml instead of the live one");
        Console.WriteLine("  --state=PATH           read this 3DxServiceState.xml");
        Console.WriteLine("  --profile=PATH         force an application profile");
        Console.WriteLine("  --cfgdir=DIR           extra profile directory (repeatable)");
        Console.WriteLine("  --images=DIR           extra glyph directory (repeatable)");
        Console.WriteLine();
        Console.WriteLine("hardware:");
        Console.WriteLine("  --learn-keys           print report 0x1C codes as keys are pressed, to name");
        Console.WriteLine("                         the extended keys in theme.ini's [extended-keys]");
        Console.WriteLine("  --no-hid               skip the HID open (no live press highlight)");
        Console.WriteLine("  --refresh=SECONDS      resend the frame this often as insurance (default 30,");
        Console.WriteLine("                         0 = off). Frames otherwise go out only on a change.");
        Console.WriteLine("  --once                 send a single frame and exit");
        Console.WriteLine();
        Console.WriteLine("  --theme-file=PATH      ini file (default theme.ini beside the exe, then cwd)");
        Console.WriteLine("  --follow-native        same as --theme=native: use LCDCfg's own colours");
        Console.WriteLine("  --verbose");
        Console.WriteLine();
        Console.WriteLine("SPEC for --slots is '+'-joined groups or V3DK names:");
        Console.WriteLine("  keys12 (default) views mods saved all assigned");
        Console.WriteLine("  e.g. --slots=keys12+views --cols=8   or   --slots=assigned");
        Console.WriteLine();
        Console.WriteLine("The vendor interface is exclusive: use shim.ps1 so 3DxService hands it over.");
    }
}
