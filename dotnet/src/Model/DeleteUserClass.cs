namespace Arcadia.ApiClient;

public sealed record DeleteUserClass
{
    [JsonPropertyName("target_class_name")]
    public required string TargetClassName { get; init; }
}
