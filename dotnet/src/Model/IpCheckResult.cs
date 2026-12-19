namespace Arcadia.ApiClient;

/// <summary>What a provider tells about an ip address. Each field is `None` when the provider does not report it.</summary>
public sealed record IpCheckResult
{
    /// <summary>e.g. `AS15169`</summary>
    [JsonPropertyName("asn")]
    public string? Asn { get; init; }

    [JsonPropertyName("city")]
    public string? City { get; init; }

    [JsonPropertyName("country")]
    public string? Country { get; init; }

    /// <summary>ISO 3166-1 alpha-2</summary>
    [JsonPropertyName("country_code")]
    public string? CountryCode { get; init; }

    /// <summary>The address belongs to a datacenter or a hosting company.</summary>
    [JsonPropertyName("is_hosting")]
    public bool? IsHosting { get; init; }

    [JsonPropertyName("is_proxy")]
    public bool? IsProxy { get; init; }

    [JsonPropertyName("is_tor")]
    public bool? IsTor { get; init; }

    [JsonPropertyName("is_vpn")]
    public bool? IsVpn { get; init; }

    [JsonPropertyName("latitude")]
    public double? Latitude { get; init; }

    [JsonPropertyName("longitude")]
    public double? Longitude { get; init; }

    [JsonPropertyName("organization")]
    public string? Organization { get; init; }

    [JsonPropertyName("region")]
    public string? Region { get; init; }
}
