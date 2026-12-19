namespace Arcadia.ApiClient;

public sealed record DeleteUserEditChangeLogQuery
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }
}
