namespace Arcadia.ApiClient;

public sealed record CreateUserStaffNote201Response
{
    [JsonPropertyName("data")]
    public required UserStaffNoteWithAuthor Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
