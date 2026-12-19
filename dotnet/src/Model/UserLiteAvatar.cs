namespace Arcadia.ApiClient;

public sealed record UserLiteAvatar
{
    [JsonPropertyName("banned")]
    public required bool Banned { get; init; }

    [JsonPropertyName("class_name")]
    public required string ClassName { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("username")]
    public required string Username { get; init; }

    [JsonPropertyName("warned")]
    public required bool Warned { get; init; }

    [JsonPropertyName("avatar")]
    public string? Avatar { get; init; }

    [JsonPropertyName("custom_title")]
    public string? CustomTitle { get; init; }
}
