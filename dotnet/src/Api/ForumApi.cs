namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task AddForumSubCategoryAllowedPosterAsync(ForumSubCategoryAllowedPoster forumSubCategoryAllowedPoster, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/forum/sub-category/allowed-poster")
        {
            Body = forumSubCategoryAllowedPoster,
        }, cancellationToken);

    public Task<EditForumCategory200Response> CreateForumCategoryAsync(UserCreatedForumCategory userCreatedForumCategory, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditForumCategory200Response>(new("POST", "/api/forum/category")
        {
            Body = userCreatedForumCategory,
        }, cancellationToken);

    public Task<CreateForumPoll201Response> CreateForumPollAsync(UserCreatedForumPoll userCreatedForumPoll, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateForumPoll201Response>(new("POST", "/api/forum/poll")
        {
            Body = userCreatedForumPoll,
        }, cancellationToken);

    public Task<CreateForumPollVote201Response> CreateForumPollVoteAsync(UserCreatedForumPollVote userCreatedForumPollVote, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateForumPollVote201Response>(new("POST", "/api/forum/poll/vote")
        {
            Body = userCreatedForumPollVote,
        }, cancellationToken);

    public Task<EditForumPost200Response> CreateForumPostAsync(UserCreatedForumPost userCreatedForumPost, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditForumPost200Response>(new("POST", "/api/forum/post")
        {
            Body = userCreatedForumPost,
        }, cancellationToken);

    public Task CreateForumPostReactionAsync(UserCreatedForumPostReaction userCreatedForumPostReaction, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/forum/post/reaction")
        {
            Body = userCreatedForumPostReaction,
        }, cancellationToken);

    public Task<EditForumSubCategory200Response> CreateForumSubCategoryAsync(UserCreatedForumSubCategory userCreatedForumSubCategory, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditForumSubCategory200Response>(new("POST", "/api/forum/sub-category")
        {
            Body = userCreatedForumSubCategory,
        }, cancellationToken);

    public Task<CreateForumThread200Response> CreateForumThreadAsync(UserCreatedForumThread userCreatedForumThread, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateForumThread200Response>(new("POST", "/api/forum/thread")
        {
            Body = userCreatedForumThread,
        }, cancellationToken);

    public Task DeleteForumCategoryAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/forum/category")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task DeleteForumPostAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/forum/post")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task DeleteForumPostReactionAsync(long forumPostId, int emojiId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/forum/post/reaction")
        {
            Query =
            [
                ("forum_post_id", forumPostId),
                ("emoji_id", emojiId),
            ],
        }, cancellationToken);

    public Task DeleteForumSubCategoryAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/forum/sub-category")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task DeleteForumThreadAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/forum/thread")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<EditForumCategory200Response> EditForumCategoryAsync(EditedForumCategory editedForumCategory, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditForumCategory200Response>(new("PUT", "/api/forum/category")
        {
            Body = editedForumCategory,
        }, cancellationToken);

    public Task<EditForumPost200Response> EditForumPostAsync(EditedForumPost editedForumPost, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditForumPost200Response>(new("PUT", "/api/forum/post")
        {
            Body = editedForumPost,
        }, cancellationToken);

    public Task<EditForumSubCategory200Response> EditForumSubCategoryAsync(EditedForumSubCategory editedForumSubCategory, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditForumSubCategory200Response>(new("PUT", "/api/forum/sub-category")
        {
            Body = editedForumSubCategory,
        }, cancellationToken);

    public Task<EditForumThread200Response> EditForumThreadAsync(EditedForumThread editedForumThread, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditForumThread200Response>(new("PUT", "/api/forum/thread")
        {
            Body = editedForumThread,
        }, cancellationToken);

    public Task<GetForum200Response> GetForumAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForum200Response>(new("GET", "/api/forum"), cancellationToken);

    public Task<GetForumCategory200Response> GetForumCategoryAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumCategory200Response>(new("GET", "/api/forum/category")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<GetForumPostReactionUsers200Response> GetForumPostReactionUsersAsync(long forumPostId, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumPostReactionUsers200Response>(new("GET", "/api/forum/post/reaction/users")
        {
            Query =
            [
                ("forum_post_id", forumPostId),
            ],
        }, cancellationToken);

    public Task<GetForumSubCategoryAllowedPosters200Response> GetForumSubCategoryAllowedPostersAsync(int forumSubCategoryId, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumSubCategoryAllowedPosters200Response>(new("GET", "/api/forum/sub-category/allowed-poster")
        {
            Query =
            [
                ("forum_sub_category_id", forumSubCategoryId),
            ],
        }, cancellationToken);

    public Task<GetForumSubCategoryThreads200Response> GetForumSubCategoryThreadsAsync(int id, int page, int pageSize, ForumSubCategoryThreadsOrderByColumn? orderByColumn = null, OrderByDirection? orderByDirection = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumSubCategoryThreads200Response>(new("GET", "/api/forum/sub-category")
        {
            Query =
            [
                ("id", id),
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<GetForumThread200Response> GetForumThreadAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumThread200Response>(new("GET", "/api/forum/thread")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<GetForumThreadPosts200Response> GetForumThreadPostsAsync(long threadId, int pageSize, int? page = null, long? postId = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumThreadPosts200Response>(new("GET", "/api/forum/thread/posts")
        {
            Query =
            [
                ("thread_id", threadId),
                ("page_size", pageSize),
                ("page", page),
                ("post_id", postId),
            ],
        }, cancellationToken);

    public Task PinForumThreadAsync(PinForumThread pinForumThread, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/forum/thread/pin")
        {
            Body = pinForumThread,
        }, cancellationToken);

    public Task RemoveForumSubCategoryAllowedPosterAsync(ForumSubCategoryAllowedPoster forumSubCategoryAllowedPoster, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/forum/sub-category/allowed-poster")
        {
            Body = forumSubCategoryAllowedPoster,
        }, cancellationToken);

    public Task ReorderForumCategoriesAsync(ReorderForumCategories reorderForumCategories, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/forum/category/reorder")
        {
            Body = reorderForumCategories,
        }, cancellationToken);

    public Task ReorderForumSubCategoriesAsync(ReorderForumSubCategories reorderForumSubCategories, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/forum/sub-category/reorder")
        {
            Body = reorderForumSubCategories,
        }, cancellationToken);
}
