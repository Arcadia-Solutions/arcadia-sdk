namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditTitleGroup200Response> CreateTitleGroupAsync(UserCreatedTitleGroup userCreatedTitleGroup, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTitleGroup200Response>(new("POST", "/api/title-groups")
        {
            Body = userCreatedTitleGroup,
        }, cancellationToken);

    public Task<CreateTitleGroupComment201Response> CreateTitleGroupCommentAsync(UserCreatedTitleGroupComment userCreatedTitleGroupComment, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTitleGroupComment201Response>(new("POST", "/api/title-groups/comments")
        {
            Body = userCreatedTitleGroupComment,
        }, cancellationToken);

    public Task<CreateTitleGroupRating201Response> CreateTitleGroupRatingAsync(UserCreatedTitleGroupRating userCreatedTitleGroupRating, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTitleGroupRating201Response>(new("POST", "/api/title-groups/ratings")
        {
            Body = userCreatedTitleGroupRating,
        }, cancellationToken);

    public Task DeleteTitleGroupAsync(int titleGroupId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/title-groups")
        {
            Query =
            [
                ("title_group_id", titleGroupId),
            ],
        }, cancellationToken);

    public Task DeleteTitleGroupCommentAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/title-groups/comments/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task DeleteTitleGroupRatingAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/title-groups/ratings/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<EditTitleGroup200Response> EditTitleGroupAsync(EditedTitleGroup editedTitleGroup, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTitleGroup200Response>(new("PUT", "/api/title-groups")
        {
            Body = editedTitleGroup,
        }, cancellationToken);

    public Task<CreateTitleGroupComment201Response> EditTitleGroupCommentAsync(long id, EditedTitleGroupComment editedTitleGroupComment, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTitleGroupComment201Response>(new("PUT", "/api/title-groups/comments/{id}")
        {
            PathParameters = [("id", id)],
            Body = editedTitleGroupComment,
        }, cancellationToken);

    public Task<CreateTitleGroupRating201Response> EditTitleGroupRatingAsync(long id, EditedTitleGroupRating editedTitleGroupRating, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTitleGroupRating201Response>(new("PUT", "/api/title-groups/ratings/{id}")
        {
            PathParameters = [("id", id)],
            Body = editedTitleGroupRating,
        }, cancellationToken);

    public Task<GetTitleGroup200Response> GetTitleGroupAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTitleGroup200Response>(new("GET", "/api/title-groups")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<SearchTitleGroupInfo200Response> GetTitleGroupInfoLiteAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTitleGroupInfo200Response>(new("GET", "/api/title-groups/lite")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task LinkSimilarTitleGroupsAsync(SimilarTitleGroupsLink similarTitleGroupsLink, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/title-groups/similar")
        {
            Body = similarTitleGroupsLink,
        }, cancellationToken);

    public Task MergeTitleGroupsAsync(int sourceTitleGroupId, int targetTitleGroupId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/title-groups/merge")
        {
            Query =
            [
                ("source_title_group_id", sourceTitleGroupId),
                ("target_title_group_id", targetTitleGroupId),
            ],
        }, cancellationToken);

    /// <summary>Asks the providers for the ratings, and returns the title group's ratings and the failures of the providers</summary>
    public Task<RefetchTitleGroupPublicRatings200Response> RefetchTitleGroupPublicRatingsAsync(RefetchTitleGroupPublicRatingsRequest refetchTitleGroupPublicRatingsRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<RefetchTitleGroupPublicRatings200Response>(new("POST", "/api/title-groups/public-ratings/refetch")
        {
            Body = refetchTitleGroupPublicRatingsRequest,
        }, cancellationToken);

    public Task UnlinkSimilarTitleGroupsAsync(SimilarTitleGroupsLink similarTitleGroupsLink, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/title-groups/similar")
        {
            Body = similarTitleGroupsLink,
        }, cancellationToken);
}
