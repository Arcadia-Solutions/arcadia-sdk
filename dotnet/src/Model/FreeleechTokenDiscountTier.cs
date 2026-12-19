namespace Arcadia.ApiClient;

public sealed record FreeleechTokenDiscountTier
{
    [JsonPropertyName("discount_percent")]
    public required int DiscountPercent { get; init; }

    [JsonPropertyName("threshold")]
    public required int Threshold { get; init; }
}
