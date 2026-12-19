namespace Arcadia.ApiClient;

public sealed record SearchDonationsQuery
{
    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("created_by_id")]
    public int? CreatedById { get; init; }

    [JsonPropertyName("donated_at_end")]
    public DateTimeOffset? DonatedAtEnd { get; init; }

    [JsonPropertyName("donated_at_start")]
    public DateTimeOffset? DonatedAtStart { get; init; }

    [JsonPropertyName("donated_by_id")]
    public int? DonatedById { get; init; }

    [JsonPropertyName("max_amount")]
    public double? MaxAmount { get; init; }

    [JsonPropertyName("min_amount")]
    public double? MinAmount { get; init; }

    [JsonPropertyName("order_by_column")]
    public DonationOrderBy? OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public OrderByDirection? OrderByDirection { get; init; }
}
