namespace Arcadia.ApiClient;

public sealed record DonationSearchResult
{
    [JsonPropertyName("amount")]
    public required double Amount { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLiteAvatar CreatedBy { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("donated_at")]
    public required DateTimeOffset DonatedAt { get; init; }

    [JsonPropertyName("donated_by")]
    public required UserLiteAvatar DonatedBy { get; init; }

    [JsonPropertyName("donated_by_id")]
    public required int DonatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("note")]
    public string? Note { get; init; }
}
