namespace Arcadia.ApiClient;

/// <summary>How many title groups share an attribute value, such as a content type.</summary>
public sealed record TitleGroupAttributeCountDataPoint
{
    [JsonPropertyName("attribute_value")]
    public required string AttributeValue { get; init; }

    [JsonPropertyName("count")]
    public required long Count { get; init; }
}
