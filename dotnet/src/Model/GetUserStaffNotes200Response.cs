namespace Arcadia.ApiClient;

public sealed record GetUserStaffNotes200Response
{
    [JsonPropertyName("data")]
    public required List<UserStaffNoteWithAuthor> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
