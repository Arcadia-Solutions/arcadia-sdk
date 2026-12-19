namespace Arcadia.ApiClient;

public sealed record ForumPollOptionResult
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("votes_amount")]
    public long? VotesAmount { get; init; }
}
