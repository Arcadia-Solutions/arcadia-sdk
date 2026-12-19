namespace Arcadia.ApiClient;

public sealed record NotificationCollage
{
    [JsonPropertyName("collage_id")]
    public required long CollageId { get; init; }

    [JsonPropertyName("collage_name")]
    public required string CollageName { get; init; }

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
