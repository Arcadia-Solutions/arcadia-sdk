namespace Arcadia.ApiClient;

public sealed record AdventCalendarDoorForUser
{
    [JsonPropertyName("ends_at")]
    public required DateTimeOffset EndsAt { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("openable_until")]
    public required DateTimeOffset OpenableUntil { get; init; }

    [JsonPropertyName("position")]
    public required int Position { get; init; }

    [JsonPropertyName("requires_passphrase")]
    public required bool RequiresPassphrase { get; init; }

    [JsonPropertyName("starts_at")]
    public required DateTimeOffset StartsAt { get; init; }

    [JsonPropertyName("state")]
    public required AdventCalendarDoorState State { get; init; }

    [JsonPropertyName("image_url")]
    public string? ImageUrl { get; init; }

    [JsonPropertyName("locked_message")]
    public string? LockedMessage { get; init; }

    [JsonPropertyName("opening")]
    public AdventCalendarDoorOpeningResult? Opening { get; init; }
}
