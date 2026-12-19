namespace Arcadia.ApiClient;

public sealed record UploadImage200Response
{
    [JsonPropertyName("data")]
    public required UploadImageResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
