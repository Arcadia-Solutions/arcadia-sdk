namespace Arcadia.ApiClient;

/// <summary>A deduction of a rip log score, `points` being the amount removed</summary>
public sealed record LogDeduction
{
    [JsonPropertyName("points")]
    public required int Points { get; init; }

    [JsonPropertyName("reason")]
    public required string Reason { get; init; }
}
