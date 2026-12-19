namespace Arcadia.ApiClient;

public sealed record CreateMasterGroup200Response
{
    [JsonPropertyName("data")]
    public required MasterGroup Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
