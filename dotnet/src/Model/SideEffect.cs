namespace Arcadia.ApiClient;

public sealed record SideEffect
{
    [JsonPropertyName("type")]
    public required SideEffectType Type { get; init; }

    [JsonPropertyName("amount")]
    public long? Amount { get; init; }

    [JsonPropertyName("message")]
    public string? Message { get; init; }
}

[JsonConverter(typeof(JsonStringEnumConverter<SideEffectType>))]
public enum SideEffectType
{
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
    [JsonStringEnumMemberName("custom_message")]
    CustomMessage,
}
