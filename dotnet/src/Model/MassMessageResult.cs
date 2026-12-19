namespace Arcadia.ApiClient;

public sealed record MassMessageResult
{
    [JsonPropertyName("messages_sent")]
    public required long MessagesSent { get; init; }
}
