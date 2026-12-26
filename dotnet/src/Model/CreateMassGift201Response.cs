namespace Arcadia.ApiClient;

public sealed record CreateMassGift201Response
{
    [JsonPropertyName("data")]
    public required MassGiftResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
