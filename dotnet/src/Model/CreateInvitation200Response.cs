namespace Arcadia.ApiClient;

public sealed record CreateInvitation200Response
{
    [JsonPropertyName("data")]
    public required Invitation Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
