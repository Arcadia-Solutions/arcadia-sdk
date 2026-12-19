namespace Arcadia.ApiClient;

public sealed record DeletedDonation
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }
}
