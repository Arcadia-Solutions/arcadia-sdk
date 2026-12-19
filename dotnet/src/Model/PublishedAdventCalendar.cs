namespace Arcadia.ApiClient;

public sealed record PublishedAdventCalendar
{
    [JsonPropertyName("doors")]
    public required List<AdventCalendarDoorForUser> Doors { get; init; }

    [JsonPropertyName("ends_at")]
    public required DateTimeOffset EndsAt { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("starts_at")]
    public required DateTimeOffset StartsAt { get; init; }

    [JsonPropertyName("top_message")]
    public required string TopMessage { get; init; }
}
