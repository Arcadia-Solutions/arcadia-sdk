namespace Arcadia.ApiClient;

public sealed record CreateForumPoll201Response
{
    [JsonPropertyName("data")]
    public required ForumPoll Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
