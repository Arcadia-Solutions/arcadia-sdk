namespace Arcadia.ApiClient;

public sealed record SideEffect
{
    [JsonPropertyName("amount")]
    public required long Amount { get; init; }

    [JsonPropertyName("type")]
    public required SideEffectType Type { get; init; }
}

[JsonConverter(typeof(JsonStringEnumConverter<SideEffectType>))]
public enum SideEffectType
{
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
}
