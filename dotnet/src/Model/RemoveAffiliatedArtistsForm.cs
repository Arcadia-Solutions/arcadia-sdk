namespace Arcadia.ApiClient;

public sealed record RemoveAffiliatedArtistsForm
{
    [JsonPropertyName("affiliation_ids")]
    public required List<long> AffiliationIds { get; init; }
}
