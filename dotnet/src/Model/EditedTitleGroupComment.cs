namespace Arcadia.ApiClient;

public sealed record EditedTitleGroupComment
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }
}
