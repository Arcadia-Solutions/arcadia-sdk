namespace Arcadia.ApiClient;

public sealed record FreeleechTokensPriceCalculation
{
    [JsonPropertyName("base_price")]
    public required long BasePrice { get; init; }

    [JsonPropertyName("discount_percent")]
    public required int DiscountPercent { get; init; }

    [JsonPropertyName("final_price")]
    public required long FinalPrice { get; init; }

    [JsonPropertyName("quantity")]
    public required int Quantity { get; init; }
}
