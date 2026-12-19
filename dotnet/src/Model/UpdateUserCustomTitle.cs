namespace Arcadia.ApiClient;

public sealed record UpdateUserCustomTitle
{
    [JsonPropertyName("custom_title")]
    public string? CustomTitle { get; init; }
}
