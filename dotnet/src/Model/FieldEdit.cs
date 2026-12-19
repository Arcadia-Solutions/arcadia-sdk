namespace Arcadia.ApiClient;

/// <summary>The values of an edited field before and after the edit, only documents the entries of `edits`</summary>
public sealed record FieldEdit
{
    [JsonPropertyName("new")]
    public required JsonElement? New { get; init; }

    [JsonPropertyName("old")]
    public required JsonElement? Old { get; init; }
}
