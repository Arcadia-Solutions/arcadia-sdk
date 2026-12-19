namespace Arcadia.ApiClient;

public sealed record NotificationArtistTitleGroup
{
    [JsonPropertyName("artist_id")]
    public required long ArtistId { get; init; }

    [JsonPropertyName("artist_name")]
    public required string ArtistName { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }
}
