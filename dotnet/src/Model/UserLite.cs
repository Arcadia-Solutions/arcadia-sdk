namespace Arcadia.ApiClient;

public sealed record UserLite
{
    [JsonPropertyName("banned")]
    public required bool Banned { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("username")]
    public required string Username { get; init; }

    [JsonPropertyName("warned")]
    public required bool Warned { get; init; }
}
