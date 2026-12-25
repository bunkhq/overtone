using System.Text.Json;
using System.Text.Json.Serialization;

namespace Overtone.Platform;

public enum OverlayMode { Pill, Card, Lyrics }

/// <summary>What fills the card behind the text.</summary>
public enum OverlayBackground
{
    /// <summary>The cover, blurred, under a palette scrim.</summary>
    Cover,
    /// <summary>The base colour warming toward the accent in the top-left corner.</summary>
    Gradient,
    /// <summary>The base colour alone.</summary>
    Solid,
    /// <summary>No card and no album colours: the text floats over the desktop.</summary>
    None,
}

/// <summary>Dark card with light text, or a pale card with dark text. Auto picks light only for pale covers.</summary>
public enum OverlayTone { Auto, Dark, Light, System }

/// <summary>Text colour with no background: following what's on screen behind it, or fixed.</summary>
public enum TextOnlyInk
{
    /// <summary>Dark over light screens, light over dark ones.</summary>
    Adapt,
    /// <summary>White (light) text whatever is behind.</summary>
    White,
    /// <summary>Black (dark) text whatever is behind.</summary>
    Black,
}

/// <summary>Word filter for what Overtone sends to Discord. Values match the core's levels.</summary>
public enum DiscordFilter { Off = 0, Offensive = 1, All = 2 }

/// <summary>What the Discord member list shows after "Listening to".</summary>
public enum DiscordStatusLine
{
    Artist,
    Title,
    /// <summary>The lyric being sung (the artist between lines and without lyrics).</summary>
    Lyric,
    /// <summary>The album name (the artist when there is none).</summary>
    Album,
}

/// <summary>Small persisted state in %LOCALAPPDATA%\Overtone\settings.json.</summary>
public sealed class Settings
{
    /// <summary>%LOCALAPPDATA%\Overtone: settings, the error log and caches.</summary>
    public static readonly string DataDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Overtone");
    private static readonly string Dir = DataDir;
    private static readonly string FilePath = Path.Combine(Dir, "settings.json");
    private static readonly JsonSerializerOptions Json = new() { WriteIndented = true, Converters = { new JsonStringEnumConverter() } };

    public OverlayMode Mode { get; set; } = OverlayMode.Pill;

    public OverlayBackground Background { get; set; } = OverlayBackground.Cover;

    public OverlayTone Tone { get; set; } = OverlayTone.Auto;

    /// <summary>Discord Rich Presence on/off (tray menu). Off until the user turns it on.</summary>
    public bool DiscordPresence { get; set; } = false;

    /// <summary>The Discord status line: "Listening to" the artist, the song title or the current lyric (tray menu).</summary>
    public DiscordStatusLine DiscordStatus { get; set; } = DiscordStatusLine.Artist;

    /// <summary>Word filter for the Discord status and card (tray menu). On by default: all swear words.</summary>
    public DiscordFilter DiscordFilter { get; set; } = DiscordFilter.All;

    /// <summary>
    /// Native Windows look (tray menu, on by default): system frame, shadow and corners,
    /// Acrylic tinted with the album colour, Fluent icons. Off: Overtone's own drawn card.
    /// </summary>
    public bool NativeLook { get; set; } = true;

    /// <summary>Tray icon in the track's colours (tray menu, on by default). Off: the brand icon always.</summary>
    public bool ColorTrayIcon { get; set; } = true;

    /// <summary>Show only music: videos and other media in browsers and players are ignored (tray menu).</summary>
    public bool MusicOnly { get; set; } = true;

    /// <summary>A dropped overlay springs to the nearest screen edge (tray menu, on by default). Off: it stays where it's dropped.</summary>
    public bool SnapToEdges { get; set; } = true;

    /// <summary>
    /// Ghost mode was on when Overtone last ran (tray menu, Ctrl+Alt+Shift+G), so it
    /// starts that way again. The tray menu and the shortcut still turn it off.
    /// </summary>
    public bool Ghost { get; set; } = false;

    /// <summary>Ghost mode dims the overlay (tray menu, on by default). Off: it keeps full opacity and only lets clicks through.</summary>
    public bool GhostDims { get; set; } = true;

    /// <summary>
    /// Ghost mode: the overlay turns almost see-through while the pointer is over it,
    /// so what's underneath can be read (tray menu, on by default). The controls still
    /// firm up under the pointer.
    /// </summary>
    public bool GhostSeeThrough { get; set; } = true;

    /// <summary>The overlay is left out of screenshots, recordings and screen sharing (tray menu, off by default).</summary>
    public bool HideFromCapture { get; set; } = false;

    /// <summary>Lyrics in Japanese, Chinese, Korean, Cyrillic and other scripts shown in Latin letters (tray menu, off by default).</summary>
    public bool RomanizeLyrics { get; set; } = false;

    /// <summary>
    /// Seconds a paused song stays on screen before the overlay fades away (tray menu);
    /// it comes back when playback resumes. 0 keeps it on screen while paused.
    /// </summary>
    public int HideWhenPausedSeconds { get; set; } = 30;

    /// <summary>
    /// With no background, the text turns dark over light screens and light over dark
    /// ones (tray menu, on by default), whatever the tone. Off: the tone decides.
    /// </summary>
    public bool MatchBehind { get; set; } = true;

    /// <summary>
    /// With no background, the text adapts to what's behind or stays white or black
    /// (tray menu, Adapt by default). Supersedes <see cref="MatchBehind"/>, which only
    /// seeds it for settings saved before it existed.
    /// </summary>
    public TextOnlyInk TextInk { get; set; } = TextOnlyInk.Adapt;

    /// <summary>With no background, text in the album's colours (tray menu, off by default). Off: plain black or white.</summary>
    public bool TextOnlyColours { get; set; } = false;

    /// <summary>With no background, the subtitle-style shadow behind the text (tray menu, on by default).</summary>
    public bool TextOnlyShadow { get; set; } = true;

    /// <summary>Lyrics only (tray menu): no artwork, song, progress or controls; one line or several by height.</summary>
    public bool LyricsOnly { get; set; } = false;

    /// <summary>
    /// Overrides the Discord application the presence card belongs to (development
    /// only; unset uses Overtone's own, DiscordPresence.DefaultAppId). See docs/DISCORD.md.
    /// </summary>
    public string? DiscordAppId { get; set; }

    /// <summary>The card size the user chose, in DIPs; null until first resized (then the preset for Mode).</summary>
    public double? Width { get; set; }
    public double? Height { get; set; }

    /// <summary>Top-left of the overlay's visible card, in physical screen pixels. Null until first placed.</summary>
    public int? X { get; set; }
    public int? Y { get; set; }

    /// <summary>False when the user hid the overlay from the tray.</summary>
    public bool Visible { get; set; } = true;

    public static Settings Load()
    {
        try
        {
            if (File.Exists(FilePath))
            {
                // "Flat" was the gradient background before Solid existed.
                var text = File.ReadAllText(FilePath).Replace("\"Flat\"", "\"Gradient\"");
                var s = JsonSerializer.Deserialize<Settings>(text, Json) ?? new Settings();
                // Saved before TextInk: matching turned off meant the tone's black or white.
                if (!text.Contains("\"TextInk\"") && !s.MatchBehind)
                    s.TextInk = s.Tone == OverlayTone.Light ? TextOnlyInk.Black : TextOnlyInk.White;
                return s;
            }
        }
        catch (Exception)
        {
            // A corrupt file falls back to defaults rather than blocking startup.
        }
        return new Settings();
    }

    /// <summary>Appends to %LOCALAPPDATA%\Overtone\errors.log; the overlay has nowhere to show errors.</summary>
    public static void LogError(Exception ex)
    {
        try
        {
            Directory.CreateDirectory(Dir);
            File.AppendAllText(Path.Combine(Dir, "errors.log"), $"{DateTime.Now:O}\n{ex}\n\n");
        }
        catch (Exception)
        {
        }
    }

    public void Save()
    {
        try
        {
            Directory.CreateDirectory(Dir);
            File.WriteAllText(FilePath, JsonSerializer.Serialize(this, Json));
        }
        catch (Exception)
        {
            // Losing a remembered position is not worth interrupting the user over.
        }
    }
}
