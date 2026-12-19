namespace Arcadia.ApiClient;

public sealed record SearchDonations200Response
{
    [JsonPropertyName("data")]
    public required SearchDonationsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
