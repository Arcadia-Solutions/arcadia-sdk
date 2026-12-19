namespace Arcadia.ApiClient;

public sealed record UserCreatedTitleGroupBookmark
{
    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }
}
