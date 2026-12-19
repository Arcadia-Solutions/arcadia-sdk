namespace Arcadia.ApiClient;

public sealed record SearchDonationsResponse
{
    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("results")]
    public required List<DonationSearchResult> Results { get; init; }

    [JsonPropertyName("total_amount")]
    public required double TotalAmount { get; init; }

    [JsonPropertyName("total_items")]
    public required long TotalItems { get; init; }

    [JsonPropertyName("unique_donors_count")]
    public required long UniqueDonorsCount { get; init; }
}
