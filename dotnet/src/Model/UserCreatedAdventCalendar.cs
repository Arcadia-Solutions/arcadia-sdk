namespace Arcadia.ApiClient;

/// <summary>Used to create and to edit a calendar, the doors' positions are their index in the list</summary>
public sealed record UserCreatedAdventCalendar
{
    [JsonPropertyName("button_text")]
    public required string ButtonText { get; init; }

    [JsonPropertyName("doors")]
    public required List<UserCreatedAdventCalendarDoor> Doors { get; init; }

    [JsonPropertyName("late_opening_grace_hours")]
    public required int LateOpeningGraceHours { get; init; }

    [JsonPropertyName("late_opening_policy")]
    public required AdventCalendarLateOpeningPolicy LateOpeningPolicy { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("published")]
    public required bool Published { get; init; }

    [JsonPropertyName("staff_notes")]
    public required string StaffNotes { get; init; }

    [JsonPropertyName("starts_at")]
    public required DateTimeOffset StartsAt { get; init; }

    [JsonPropertyName("top_message")]
    public required string TopMessage { get; init; }
}
