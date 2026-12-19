namespace Arcadia.ApiClient;

public sealed record ForumPollHierarchy
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("has_voted")]
    public required bool HasVoted { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("options")]
    public required List<ForumPollOptionResult> Options { get; init; }

    [JsonPropertyName("question")]
    public required string Question { get; init; }

    [JsonPropertyName("blank_votes_amount")]
    public long? BlankVotesAmount { get; init; }
}
