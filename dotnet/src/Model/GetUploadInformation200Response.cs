namespace Arcadia.ApiClient;

public sealed record GetUploadInformation200Response
{
    [JsonPropertyName("data")]
    public required UploadInformation Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
