namespace Arcadia.ApiClient;

public sealed record HomePage
{
    [JsonPropertyName("latest_posts_in_threads")]
    public required List<ForumSearchResult> LatestPostsInThreads { get; init; }

    [JsonPropertyName("latest_title_group_comments")]
    public required List<TitleGroupCommentSearchResult> LatestTitleGroupComments { get; init; }

    [JsonPropertyName("latest_title_group_ratings")]
    public required List<TitleGroupRatingWithTitleGroup> LatestTitleGroupRatings { get; init; }

    [JsonPropertyName("latest_uploads")]
    public required List<TitleGroupHierarchyLite> LatestUploads { get; init; }

    [JsonPropertyName("recent_announcements")]
    public required List<ForumPostAndThreadName> RecentAnnouncements { get; init; }

    [JsonPropertyName("site_highlights")]
    public required List<SiteHighlightForHome> SiteHighlights { get; init; }

    [JsonPropertyName("stats")]
    public required HomeStats Stats { get; init; }
}
