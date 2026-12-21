namespace Arcadia.ApiClient;

public sealed record SearchSentInvitationsQuery
{
    [JsonPropertyName("inviter_notes")]
    public required string InviterNotes { get; init; }

    [JsonPropertyName("order_by_column")]
    public required InvitationSearchOrderByColumn OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("show_foreign_invitations")]
    public required bool ShowForeignInvitations { get; init; }

    [JsonPropertyName("receiver_username")]
    public string? ReceiverUsername { get; init; }
}
