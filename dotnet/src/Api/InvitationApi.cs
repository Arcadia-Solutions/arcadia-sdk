namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateInvitation200Response> CreateInvitationAsync(SentInvitation sentInvitation, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateInvitation200Response>(new("POST", "/api/invitations")
        {
            Body = sentInvitation,
        }, cancellationToken);

    public Task<SearchSentInvitations200Response> SearchSentInvitationsAsync(string inviterNotes, int page, int pageSize, InvitationSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, bool showForeignInvitations, string? receiverUsername = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchSentInvitations200Response>(new("GET", "/api/invitations")
        {
            Query =
            [
                ("inviter_notes", inviterNotes),
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("show_foreign_invitations", showForeignInvitations),
                ("receiver_username", receiverUsername),
            ],
        }, cancellationToken);
}
