namespace Arcadia.ApiClient;

public sealed record CreateMassConversation200Response
{
    [JsonPropertyName("data")]
    public required MassMessageResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
