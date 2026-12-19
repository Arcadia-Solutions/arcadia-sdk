namespace Arcadia.ApiClient;

public sealed record PaginatedResultsUserEditChangeLogResultResultsInner
{
    [JsonPropertyName("edited_at")]
    public required DateTimeOffset EditedAt { get; init; }

    [JsonPropertyName("edited_by")]
    public required UserLiteAvatar EditedBy { get; init; }

    [JsonPropertyName("edits")]
    public required Dictionary<string, FieldEdit> Edits { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("item_id")]
    public required long ItemId { get; init; }

    [JsonPropertyName("item_type")]
    public required string ItemType { get; init; }
}
