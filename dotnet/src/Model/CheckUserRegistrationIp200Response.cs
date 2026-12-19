namespace Arcadia.ApiClient;

public sealed record CheckUserRegistrationIp200Response
{
    [JsonPropertyName("data")]
    public required IpCheck Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
