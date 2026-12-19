namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TorrentSearchOrderByColumn>))]
public enum TorrentSearchOrderByColumn
{
    [JsonStringEnumMemberName("torrent_created_at")]
    TorrentCreatedAt,
    [JsonStringEnumMemberName("torrent_size")]
    TorrentSize,
    [JsonStringEnumMemberName("torrent_snatched_at")]
    TorrentSnatchedAt,
    [JsonStringEnumMemberName("title_group_original_release_date")]
    TitleGroupOriginalReleaseDate,
    [JsonStringEnumMemberName("torrent_seeders")]
    TorrentSeeders,
    [JsonStringEnumMemberName("torrent_leechers")]
    TorrentLeechers,
    [JsonStringEnumMemberName("torrent_snatched")]
    TorrentSnatched,
    [JsonStringEnumMemberName("torrent_bonus_points_snatch_cost")]
    TorrentBonusPointsSnatchCost,
    [JsonStringEnumMemberName("title_group_user_rating_average")]
    TitleGroupUserRatingAverage,
    [JsonStringEnumMemberName("title_group_user_rating_count")]
    TitleGroupUserRatingCount,
    [JsonStringEnumMemberName("title_group_public_rating")]
    TitleGroupPublicRating,
    [JsonStringEnumMemberName("title_group_public_rating_votes")]
    TitleGroupPublicRatingVotes,
}
