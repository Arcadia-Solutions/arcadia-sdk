namespace Arcadia.ApiClient;

/// <summary>A note a staff member left on the profile of a user, along with the member of the staff who wrote it.</summary>
public sealed record UserStaffNoteWithAuthor
{
    [JsonPropertyName("author_id")]
    public required int AuthorId { get; init; }

    [JsonPropertyName("author_username")]
    public required string AuthorUsername { get; init; }

    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }
}
