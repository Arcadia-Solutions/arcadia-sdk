namespace Arcadia.ApiClient;

public sealed record UploadPriceCalculation
{
    [JsonPropertyName("base_price")]
    public required long BasePrice { get; init; }

    [JsonPropertyName("bytes")]
    public required long Bytes { get; init; }

    [JsonPropertyName("discount_percent")]
    public required int DiscountPercent { get; init; }

    [JsonPropertyName("final_price")]
    public required long FinalPrice { get; init; }
}
