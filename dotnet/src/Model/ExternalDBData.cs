namespace Arcadia.ApiClient;

public sealed record ExternalDBData
{
    [JsonPropertyName("affiliated_artists")]
    public required List<AffiliatedArtistHierarchy> AffiliatedArtists { get; init; }

    [JsonPropertyName("edition_group")]
    public UserCreatedEditionGroup? EditionGroup { get; init; }

    [JsonPropertyName("existing_title_group_id")]
    public int? ExistingTitleGroupId { get; init; }

    [JsonPropertyName("title_group")]
    public UserCreatedTitleGroup? TitleGroup { get; init; }
}
