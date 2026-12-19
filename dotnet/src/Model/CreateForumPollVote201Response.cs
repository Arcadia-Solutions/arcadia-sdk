namespace Arcadia.ApiClient;

public sealed record CreateForumPollVote201Response
{
    [JsonPropertyName("data")]
    public required ForumPollHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
