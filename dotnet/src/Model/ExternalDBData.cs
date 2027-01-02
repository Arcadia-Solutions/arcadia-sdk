namespace Arcadia.ApiClient;

public sealed record ExternalDBData
{
    [JsonPropertyName("affiliated_artists")]
    public required List<AffiliatedArtistHierarchy> AffiliatedArtists { get; init; }

    [JsonPropertyName("edition_group")]
    public UserCreatedEditionGroup? EditionGroup { get; init; }

    /// <summary>The title group already having the link. When `title_group` is given as well, the link is one shared by its master group, so the title can still be uploaded for another platform.</summary>
    [JsonPropertyName("existing_title_group_id")]
    public int? ExistingTitleGroupId { get; init; }

    [JsonPropertyName("title_group")]
    public UserCreatedTitleGroup? TitleGroup { get; init; }
}
