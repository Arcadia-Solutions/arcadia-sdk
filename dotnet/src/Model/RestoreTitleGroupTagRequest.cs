namespace Arcadia.ApiClient;

public sealed record RestoreTitleGroupTagRequest
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }
}
