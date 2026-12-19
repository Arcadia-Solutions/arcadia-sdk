namespace Arcadia.ApiClient;

/// <summary>The data returned by an external source plugin. Artists are given by name, arcadia creates them and turns them into affiliated artists.</summary>
public sealed record ScrapedExternalData
{
    [JsonPropertyName("affiliated_artists")]
    public List<ScrapedAffiliatedArtist>? AffiliatedArtists { get; init; }

    [JsonPropertyName("edition_group")]
    public UserCreatedEditionGroup? EditionGroup { get; init; }

    /// <summary>The isbn-10 of a book, converted into the edition group's isbn-13 when the plugin gave none.</summary>
    [JsonPropertyName("isbn_10")]
    public string? Isbn10 { get; init; }

    /// <summary>The rating found on the scraped page, saved before the title group is created so it does not have to be asked for again.</summary>
    [JsonPropertyName("public_rating")]
    public ScrapedPublicRating? PublicRating { get; init; }

    [JsonPropertyName("title_group")]
    public UserCreatedTitleGroup? TitleGroup { get; init; }
}
