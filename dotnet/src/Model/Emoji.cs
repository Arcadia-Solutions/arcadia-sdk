namespace Arcadia.ApiClient;

public sealed record Emoji
{
    /// <summary>Disabled emojis are hidden from the reaction picker, but existing reactions using them are still returned and counted.</summary>
    [JsonPropertyName("enabled")]
    public required bool Enabled { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    /// <summary>Seconds since the unix epoch of the last edit, used to build a cache busting image URL.</summary>
    [JsonPropertyName("image_version")]
    public required long ImageVersion { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("sort_order")]
    public required int SortOrder { get; init; }

    /// <summary>Set when the emoji is a unicode character, null when it is a stored image.</summary>
    [JsonPropertyName("unicode_character")]
    public string? UnicodeCharacter { get; init; }
}
