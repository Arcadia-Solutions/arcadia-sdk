namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<AwardUserBadge201Response> AwardUserBadgeAsync(UserBadgeManualAward userBadgeManualAward, CancellationToken cancellationToken = default) =>
        SendJsonAsync<AwardUserBadge201Response>(new("POST", "/api/user-badges/award")
        {
            Body = userBadgeManualAward,
        }, cancellationToken);

    public Task<EditUserBadge200Response> CreateUserBadgeAsync(UserCreatedUserBadge userCreatedUserBadge, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditUserBadge200Response>(new("POST", "/api/user-badges")
        {
            Body = userCreatedUserBadge,
        }, cancellationToken);

    public Task DeleteUserBadgeAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/user-badges/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<EditUserBadge200Response> EditUserBadgeAsync(EditedUserBadge editedUserBadge, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditUserBadge200Response>(new("PUT", "/api/user-badges")
        {
            Body = editedUserBadge,
        }, cancellationToken);

    /// <summary>The secret badges are hidden from the viewers lacking the `view_invisible_user_badges` permission</summary>
    public Task<ListUserBadges200Response> ListUserBadgesAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<ListUserBadges200Response>(new("GET", "/api/user-badges"), cancellationToken);

    /// <summary>The user and every badge they earned, most recently earned first</summary>
    public Task<ListUserEarnedBadges200Response> ListUserEarnedBadgesAsync(int userId, CancellationToken cancellationToken = default) =>
        SendJsonAsync<ListUserEarnedBadges200Response>(new("GET", "/api/user-badges/earned")
        {
            Query =
            [
                ("user_id", userId),
            ],
        }, cancellationToken);

    public Task ReorderUserBadgesAsync(ReorderUserBadges reorderUserBadges, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/user-badges/reorder")
        {
            Body = reorderUserBadges,
        }, cancellationToken);

    public Task RevokeUserEarnedBadgeAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/user-badges/award/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);
}
