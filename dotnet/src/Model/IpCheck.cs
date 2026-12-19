namespace Arcadia.ApiClient;

public sealed record IpCheck
{
    /// <summary>Name of the provider in the configuration.</summary>
    [JsonPropertyName("provider")]
    public required string Provider { get; init; }

    [JsonPropertyName("result")]
    public required IpCheckResult Result { get; init; }
}
