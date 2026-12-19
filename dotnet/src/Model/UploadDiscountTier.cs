namespace Arcadia.ApiClient;

public sealed record UploadDiscountTier
{
    [JsonPropertyName("discount_percent")]
    public required int DiscountPercent { get; init; }

    [JsonPropertyName("threshold_gb")]
    public required long ThresholdGb { get; init; }
}
