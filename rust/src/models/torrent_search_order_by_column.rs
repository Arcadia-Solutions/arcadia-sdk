use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TorrentSearchOrderByColumn {
    #[default]
    #[serde(rename = "torrent_created_at")]
    TorrentCreatedAt,
    #[serde(rename = "torrent_size")]
    TorrentSize,
    #[serde(rename = "torrent_snatched_at")]
    TorrentSnatchedAt,
    #[serde(rename = "title_group_original_release_date")]
    TitleGroupOriginalReleaseDate,
    #[serde(rename = "torrent_seeders")]
    TorrentSeeders,
    #[serde(rename = "torrent_leechers")]
    TorrentLeechers,
    #[serde(rename = "torrent_snatched")]
    TorrentSnatched,
    #[serde(rename = "torrent_bonus_points_snatch_cost")]
    TorrentBonusPointsSnatchCost,
    #[serde(rename = "title_group_user_rating_average")]
    TitleGroupUserRatingAverage,
    #[serde(rename = "title_group_user_rating_count")]
    TitleGroupUserRatingCount,
    #[serde(rename = "title_group_public_rating")]
    TitleGroupPublicRating,
    #[serde(rename = "title_group_public_rating_votes")]
    TitleGroupPublicRatingVotes,
}

impl std::fmt::Display for TorrentSearchOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TorrentCreatedAt => "torrent_created_at",
            Self::TorrentSize => "torrent_size",
            Self::TorrentSnatchedAt => "torrent_snatched_at",
            Self::TitleGroupOriginalReleaseDate => "title_group_original_release_date",
            Self::TorrentSeeders => "torrent_seeders",
            Self::TorrentLeechers => "torrent_leechers",
            Self::TorrentSnatched => "torrent_snatched",
            Self::TorrentBonusPointsSnatchCost => "torrent_bonus_points_snatch_cost",
            Self::TitleGroupUserRatingAverage => "title_group_user_rating_average",
            Self::TitleGroupUserRatingCount => "title_group_user_rating_count",
            Self::TitleGroupPublicRating => "title_group_public_rating",
            Self::TitleGroupPublicRatingVotes => "title_group_public_rating_votes",
        })
    }
}
