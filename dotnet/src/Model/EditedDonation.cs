namespace Arcadia.ApiClient;

public sealed record EditedDonation
{
    [JsonPropertyName("amount")]
    public required double Amount { get; init; }

    [JsonPropertyName("donated_at")]
    public required DateTimeOffset DonatedAt { get; init; }

    [JsonPropertyName("donated_by_id")]
    public required int DonatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("note")]
    public string? Note { get; init; }
}
