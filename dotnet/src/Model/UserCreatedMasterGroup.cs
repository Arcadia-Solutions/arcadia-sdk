namespace Arcadia.ApiClient;

public sealed record UserCreatedMasterGroup
{
    [JsonPropertyName("name")]
    public string? Name { get; init; }
}
