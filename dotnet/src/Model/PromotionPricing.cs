namespace Arcadia.ApiClient;

public sealed record PromotionPricing
{
    [JsonPropertyName("cost")]
    public required long Cost { get; init; }

    [JsonPropertyName("next_class_name")]
    public required string NextClassName { get; init; }

    [JsonPropertyName("requirements_met")]
    public required bool RequirementsMet { get; init; }
}
