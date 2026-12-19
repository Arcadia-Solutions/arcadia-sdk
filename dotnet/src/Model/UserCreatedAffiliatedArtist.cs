namespace Arcadia.ApiClient;

public sealed record UserCreatedAffiliatedArtist
{
    [JsonPropertyName("artist_id")]
    public required long ArtistId { get; init; }

    [JsonPropertyName("roles")]
    public required List<ArtistRole> Roles { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("nickname")]
    public string? Nickname { get; init; }
}
