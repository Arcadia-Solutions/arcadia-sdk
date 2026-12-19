namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task CreateRelatedForumThreadAsync(CreateRelatedForumThread createRelatedForumThread, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/related-forum-threads")
        {
            Body = createRelatedForumThread,
        }, cancellationToken);

    public Task DeleteRelatedForumThreadAsync(SiteHighlightItemType itemType, long itemId, long forumThreadId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/related-forum-threads")
        {
            Query =
            [
                ("item_type", itemType),
                ("item_id", itemId),
                ("forum_thread_id", forumThreadId),
            ],
        }, cancellationToken);
}
