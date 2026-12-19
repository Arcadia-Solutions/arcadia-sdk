namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task ApplyTagToTitleGroupAsync(AppliedTitleGroupTag appliedTitleGroupTag, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/title-group-tags/apply")
        {
            Body = appliedTitleGroupTag,
        }, cancellationToken);

    public Task<EditTitleGroupTag200Response> CreateTitleGroupTagAsync(UserCreatedTitleGroupTag userCreatedTitleGroupTag, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTitleGroupTag200Response>(new("POST", "/api/title-group-tags")
        {
            Body = userCreatedTitleGroupTag,
        }, cancellationToken);

    public Task DeleteTitleGroupTagAsync(DeleteTitleGroupTagRequest deleteTitleGroupTagRequest, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/title-group-tags")
        {
            Body = deleteTitleGroupTagRequest,
        }, cancellationToken);

    public Task<EditTitleGroupTag200Response> EditTitleGroupTagAsync(EditedTitleGroupTag editedTitleGroupTag, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTitleGroupTag200Response>(new("PUT", "/api/title-group-tags")
        {
            Body = editedTitleGroupTag,
        }, cancellationToken);

    public Task<EditTitleGroupTag200Response> MergeTitleGroupTagsAsync(MergeTitleGroupTagsRequest mergeTitleGroupTagsRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTitleGroupTag200Response>(new("POST", "/api/title-group-tags/merge")
        {
            Body = mergeTitleGroupTagsRequest,
        }, cancellationToken);

    public Task RemoveTagFromTitleGroupAsync(RemovedTitleGroupTag removedTitleGroupTag, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/title-group-tags/remove")
        {
            Body = removedTitleGroupTag,
        }, cancellationToken);

    public Task<EditTitleGroupTag200Response> RestoreTitleGroupTagAsync(RestoreTitleGroupTagRequest restoreTitleGroupTagRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTitleGroupTag200Response>(new("PUT", "/api/title-group-tags/restore")
        {
            Body = restoreTitleGroupTagRequest,
        }, cancellationToken);

    public Task<SearchTitleGroupAppliedTags200Response> SearchTitleGroupAppliedTagsAsync(bool excludeTitleGroupCreator, int page, int pageSize, TitleGroupAppliedTagOrderByColumn orderByColumn, OrderByDirection orderByDirection, string? tagName = null, string? username = null, string? titleGroupName = null, ContentType? contentType = null, DateTimeOffset? userAppliedTagsAfter = null, DateTimeOffset? userAppliedTagsBefore = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTitleGroupAppliedTags200Response>(new("GET", "/api/title-group-tags/applied")
        {
            Query =
            [
                ("exclude_title_group_creator", excludeTitleGroupCreator),
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("tag_name", tagName),
                ("username", username),
                ("title_group_name", titleGroupName),
                ("content_type", contentType),
                ("user_applied_tags_after", userAppliedTagsAfter),
                ("user_applied_tags_before", userAppliedTagsBefore),
            ],
        }, cancellationToken);
}
