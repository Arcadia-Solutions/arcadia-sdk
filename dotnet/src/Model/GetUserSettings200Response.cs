namespace Arcadia.ApiClient;

public sealed record GetUserSettings200Response
{
    [JsonPropertyName("data")]
    public required UserSettingsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
