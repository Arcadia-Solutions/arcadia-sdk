namespace Arcadia.ApiClient;

public sealed record AffiliatedArtistHierarchy
{
    [JsonPropertyName("artist")]
    public required Artist Artist { get; init; }

    [JsonPropertyName("artist_id")]
    public required long ArtistId { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("roles")]
    public required List<ArtistRole> Roles { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("nickname")]
    public string? Nickname { get; init; }
}
