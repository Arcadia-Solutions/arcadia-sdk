namespace Arcadia.ApiClient;

public sealed record DeleteTitleGroupTagRequest
{
    [JsonPropertyName("deletion_reason")]
    public required string DeletionReason { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }
}
