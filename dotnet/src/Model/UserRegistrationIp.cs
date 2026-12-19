namespace Arcadia.ApiClient;

/// <summary>The registration ip of a user and its stored check, every check field is `None` when it was not checked.</summary>
public sealed record UserRegistrationIp
{
    [JsonPropertyName("registered_from_ip")]
    public required string RegisteredFromIp { get; init; }

    [JsonPropertyName("asn")]
    public string? Asn { get; init; }

    [JsonPropertyName("city")]
    public string? City { get; init; }

    [JsonPropertyName("country")]
    public string? Country { get; init; }

    [JsonPropertyName("country_code")]
    public string? CountryCode { get; init; }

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

    [JsonPropertyName("provider")]
    public string? Provider { get; init; }

    [JsonPropertyName("region")]
    public string? Region { get; init; }
}
