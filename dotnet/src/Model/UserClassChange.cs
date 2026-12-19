namespace Arcadia.ApiClient;

public sealed record UserClassChange
{
    [JsonPropertyName("class_name")]
    public required string ClassName { get; init; }
}
