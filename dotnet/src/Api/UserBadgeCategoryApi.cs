namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditUserBadgeCategory200Response> CreateUserBadgeCategoryAsync(UserCreatedUserBadgeCategory userCreatedUserBadgeCategory, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditUserBadgeCategory200Response>(new("POST", "/api/user-badge-categories")
        {
            Body = userCreatedUserBadgeCategory,
        }, cancellationToken);

    public Task DeleteUserBadgeCategoryAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/user-badge-categories/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<EditUserBadgeCategory200Response> EditUserBadgeCategoryAsync(EditedUserBadgeCategory editedUserBadgeCategory, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditUserBadgeCategory200Response>(new("PUT", "/api/user-badge-categories")
        {
            Body = editedUserBadgeCategory,
        }, cancellationToken);

    public Task<ListUserBadgeCategories200Response> ListUserBadgeCategoriesAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<ListUserBadgeCategories200Response>(new("GET", "/api/user-badge-categories"), cancellationToken);
}
