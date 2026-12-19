namespace Arcadia.ApiClient;

public sealed record EditDonation200Response
{
    [JsonPropertyName("data")]
    public required Donation Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
