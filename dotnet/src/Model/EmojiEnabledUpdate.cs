namespace Arcadia.ApiClient;

public sealed record EmojiEnabledUpdate
{
    [JsonPropertyName("enabled")]
    public required bool Enabled { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }
}
