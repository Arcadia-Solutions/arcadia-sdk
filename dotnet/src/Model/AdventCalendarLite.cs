namespace Arcadia.ApiClient;

public sealed record AdventCalendarLite
{
    [JsonPropertyName("door_count")]
    public required long DoorCount { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("published")]
    public required bool Published { get; init; }

    [JsonPropertyName("starts_at")]
    public required DateTimeOffset StartsAt { get; init; }

    [JsonPropertyName("total_duration_minutes")]
    public required long TotalDurationMinutes { get; init; }
}
