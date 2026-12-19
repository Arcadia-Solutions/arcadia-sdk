namespace Arcadia.ApiClient;

public sealed record CheckMissingRegistrationIps200Response
{
    [JsonPropertyName("data")]
    public required CheckMissingRegistrationIpsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
