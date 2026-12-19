namespace Arcadia.ApiClient;

public sealed record ShopPricing
{
    [JsonPropertyName("freeleech_token_base_price")]
    public long? FreeleechTokenBasePrice { get; init; }

    [JsonPropertyName("freeleech_token_discount_tiers")]
    public List<FreeleechTokenDiscountTier>? FreeleechTokenDiscountTiers { get; init; }

    [JsonPropertyName("promotion")]
    public PromotionPricing? Promotion { get; init; }

    [JsonPropertyName("upload_base_price_per_gb")]
    public long? UploadBasePricePerGb { get; init; }

    [JsonPropertyName("upload_discount_tiers")]
    public List<UploadDiscountTier>? UploadDiscountTiers { get; init; }
}
