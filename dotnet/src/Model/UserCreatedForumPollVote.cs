namespace Arcadia.ApiClient;

public sealed record UserCreatedForumPollVote
{
    [JsonPropertyName("forum_poll_id")]
    public required long ForumPollId { get; init; }

    [JsonPropertyName("forum_poll_option_id")]
    public long? ForumPollOptionId { get; init; }
}
