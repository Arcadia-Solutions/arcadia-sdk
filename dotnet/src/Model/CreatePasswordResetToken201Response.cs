namespace Arcadia.ApiClient;

public sealed record CreatePasswordResetToken201Response
{
    [JsonPropertyName("data")]
    public required GeneratedPasswordResetToken Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
