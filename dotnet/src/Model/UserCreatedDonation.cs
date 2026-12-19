namespace Arcadia.ApiClient;

public sealed record UserCreatedDonation
{
    [JsonPropertyName("amount")]
    public required double Amount { get; init; }

    [JsonPropertyName("donated_by_id")]
    public required int DonatedById { get; init; }

    [JsonPropertyName("donated_at")]
    public DateTimeOffset? DonatedAt { get; init; }

    [JsonPropertyName("note")]
    public string? Note { get; init; }
}
