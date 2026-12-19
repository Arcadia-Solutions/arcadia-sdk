namespace Arcadia.ApiClient;

public sealed record BuyFreeleechTokensRequest
{
    [JsonPropertyName("quantity")]
    public required int Quantity { get; init; }
}
