namespace Arcadia.ApiClient;

public sealed record GetUserRegistrationIp200Response
{
    [JsonPropertyName("data")]
    public required UserRegistrationIp Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
