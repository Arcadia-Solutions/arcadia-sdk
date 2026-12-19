namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTitleGroupTagEnrichedResultsInner
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("synonyms")]
    public required List<string> Synonyms { get; init; }

    [JsonPropertyName("uses")]
    public required int Uses { get; init; }

    [JsonPropertyName("deleted_at")]
    public DateTimeOffset? DeletedAt { get; init; }

    [JsonPropertyName("deleted_by")]
    public UserLite? DeletedBy { get; init; }

    [JsonPropertyName("deletion_reason")]
    public string? DeletionReason { get; init; }
}
