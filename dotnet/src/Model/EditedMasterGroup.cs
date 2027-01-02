namespace Arcadia.ApiClient;

public sealed record EditedMasterGroup
{
    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
