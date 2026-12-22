use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn search_artists(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::ArtistSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
    name: Option<&str>,
) -> Result<models::SearchArtists200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/artists")
        .query(&[("name", name)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn search_artists_lite(
    configuration: &Configuration,
    name: &str,
) -> Result<models::SearchArtistsLite200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/artists/lite")
        .query(&[("name", name)]);
    super::send_json(builder).await
}

pub async fn search_collages(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::CollageSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
    name: Option<&str>,
    tags: Option<Vec<String>>,
) -> Result<models::SearchCollages200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/collages")
        .query(&[("name", name)])
        .query(
            &tags
                .iter()
                .flatten()
                .map(|value| ("tags[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn search_collages_lite(
    configuration: &Configuration,
    name: &str,
    results_amount: i32,
) -> Result<models::SearchCollagesLite200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/collages/lite")
        .query(&[("name", name)])
        .query(&[("results_amount", results_amount)]);
    super::send_json(builder).await
}

pub async fn search_conversations(
    configuration: &Configuration,
    search_titles_only: bool,
    page: i32,
    page_size: i32,
    order_by_column: models::ConversationSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
    all_conversations: bool,
    search_term: Option<&str>,
    user_id: Option<i32>,
) -> Result<models::SearchConversations200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/conversations")
        .query(&[("search_term", search_term)])
        .query(&[("search_titles_only", search_titles_only)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("user_id", user_id)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)])
        .query(&[("all_conversations", all_conversations)]);
    super::send_json(builder).await
}

pub async fn search_forum(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    thread_name: Option<&str>,
) -> Result<models::SearchForum200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/forum")
        .query(&[("thread_name", thread_name)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_forum_posts(
    configuration: &Configuration,
    created_by_id: i32,
    page: i32,
    page_size: i32,
) -> Result<models::SearchForumPosts200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/forum/posts")
        .query(&[("created_by_id", created_by_id)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_series(
    configuration: &Configuration,
    order_by_column: models::SeriesSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
    page: i32,
    page_size: i32,
    name: Option<&str>,
    tags: Option<Vec<String>>,
) -> Result<models::SearchSeries200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/series")
        .query(&[("name", name)])
        .query(
            &tags
                .iter()
                .flatten()
                .map(|value| ("tags[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_series_lite(
    configuration: &Configuration,
    name: &str,
) -> Result<models::SearchSeriesLite200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/series/lite")
        .query(&[("name", name)]);
    super::send_json(builder).await
}

pub async fn search_title_group_comments(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    content: Option<&str>,
) -> Result<models::SearchTitleGroupComments200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/search/title-group-comments",
    )
    .query(&[("content", content)])
    .query(&[("page", page)])
    .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_title_group_info(
    configuration: &Configuration,
    name: &str,
    content_type: Option<&str>,
) -> Result<models::SearchTitleGroupInfo200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/title-groups/lite")
        .query(&[("name", name)])
        .query(&[("content_type", content_type)]);
    super::send_json(builder).await
}

pub async fn search_title_group_ratings(
    configuration: &Configuration,
    title_group_id: i32,
    minimum_rating: i32,
    maximum_rating: i32,
    content: &str,
    order_by_column: models::TitleGroupRatingSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
    page: i32,
    page_size: i32,
) -> Result<models::SearchTitleGroupRatings200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/search/title-group-ratings/title-group",
    )
    .query(&[("title_group_id", title_group_id)])
    .query(&[("minimum_rating", minimum_rating)])
    .query(&[("maximum_rating", maximum_rating)])
    .query(&[("content", content)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)])
    .query(&[("page", page)])
    .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_title_group_ratings_site_wide(
    configuration: &Configuration,
    minimum_rating: i32,
    maximum_rating: i32,
    order_by_column: models::TitleGroupRatingSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
    page: i32,
    page_size: i32,
    user_id: Option<i32>,
    content: Option<&str>,
) -> Result<models::SearchTitleGroupRatingsSiteWide200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/search/title-group-ratings",
    )
    .query(&[("user_id", user_id)])
    .query(&[("minimum_rating", minimum_rating)])
    .query(&[("maximum_rating", maximum_rating)])
    .query(&[("content", content)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)])
    .query(&[("page", page)])
    .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_title_group_tags(
    configuration: &Configuration,
    name: &str,
    show_deleted: bool,
    page: i32,
    page_size: i32,
    order_by_column: models::TitleGroupTagSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::SearchTitleGroupTags200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/title-group-tags")
        .query(&[("name", name)])
        .query(&[("show_deleted", show_deleted)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn search_title_group_tags_lite(
    configuration: &Configuration,
    name: &str,
    page: i32,
    page_size: i32,
) -> Result<models::SearchTitleGroupTagsLite200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/search/title-group-tags/lite",
    )
    .query(&[("name", name)])
    .query(&[("page", page)])
    .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_torrent_requests(
    configuration: &Configuration,
    order_by: models::TorrentRequestSearchOrderBy,
    order_by_direction: models::OrderByDirection,
    include_filled: bool,
    title_group_name: Option<&str>,
    tags: Option<Vec<String>>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> Result<models::SearchTorrentRequests200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/torrent-requests")
        .query(&[("title_group_name", title_group_name)])
        .query(
            &tags
                .iter()
                .flatten()
                .map(|value| ("tags[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("order_by", order_by)])
        .query(&[("order_by_direction", order_by_direction)])
        .query(&[("include_filled", include_filled)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_torrents(
    configuration: &Configuration,
    title_group_include_empty_groups: bool,
    page: i64,
    page_size: i64,
    order_by_column: models::TorrentSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
    title_group_name: Option<&str>,
    title_group_content_type: Option<Vec<models::ContentType>>,
    title_group_category: Option<Vec<models::TitleGroupCategory>>,
    title_group_tags: Option<&str>,
    edition_group_name: Option<&str>,
    edition_group_source: Option<Vec<models::Source>>,
    edition_group_book_format: Option<Vec<models::BookFormat>>,
    edition_group_isbn_13: Option<&str>,
    torrent_video_resolution: Option<Vec<models::VideoResolution>>,
    torrent_language: Option<Vec<models::Language>>,
    torrent_reported: Option<bool>,
    torrent_staff_checked: Option<bool>,
    torrent_trumpable: Option<bool>,
    torrent_created_by_id: Option<i32>,
    torrent_snatched_by_id: Option<i32>,
    torrent_created_by_username: Option<&str>,
    torrent_snatched_by_username: Option<&str>,
    torrent_hit_and_run_by_id: Option<i32>,
    artist_id: Option<i64>,
    collage_id: Option<i32>,
    series_id: Option<i64>,
    user_id_bookmarks: Option<i64>,
    order_by_public_rating_domain: Option<&str>,
) -> Result<models::SearchTorrents200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/torrents/lite")
        .query(&[("title_group_name", title_group_name)])
        .query(
            &title_group_content_type
                .iter()
                .flatten()
                .map(|value| ("title_group_content_type[]", value))
                .collect::<Vec<_>>(),
        )
        .query(
            &title_group_category
                .iter()
                .flatten()
                .map(|value| ("title_group_category[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("title_group_tags", title_group_tags)])
        .query(&[(
            "title_group_include_empty_groups",
            title_group_include_empty_groups,
        )])
        .query(&[("edition_group_name", edition_group_name)])
        .query(
            &edition_group_source
                .iter()
                .flatten()
                .map(|value| ("edition_group_source[]", value))
                .collect::<Vec<_>>(),
        )
        .query(
            &edition_group_book_format
                .iter()
                .flatten()
                .map(|value| ("edition_group_book_format[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("edition_group_isbn_13", edition_group_isbn_13)])
        .query(
            &torrent_video_resolution
                .iter()
                .flatten()
                .map(|value| ("torrent_video_resolution[]", value))
                .collect::<Vec<_>>(),
        )
        .query(
            &torrent_language
                .iter()
                .flatten()
                .map(|value| ("torrent_language[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("torrent_reported", torrent_reported)])
        .query(&[("torrent_staff_checked", torrent_staff_checked)])
        .query(&[("torrent_trumpable", torrent_trumpable)])
        .query(&[("torrent_created_by_id", torrent_created_by_id)])
        .query(&[("torrent_snatched_by_id", torrent_snatched_by_id)])
        .query(&[("torrent_created_by_username", torrent_created_by_username)])
        .query(&[("torrent_snatched_by_username", torrent_snatched_by_username)])
        .query(&[("torrent_hit_and_run_by_id", torrent_hit_and_run_by_id)])
        .query(&[("artist_id", artist_id)])
        .query(&[("collage_id", collage_id)])
        .query(&[("series_id", series_id)])
        .query(&[("user_id_bookmarks", user_id_bookmarks)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)])
        .query(&[(
            "order_by_public_rating_domain",
            order_by_public_rating_domain,
        )]);
    super::send_json(builder).await
}

pub async fn search_user_title_group_comments(
    configuration: &Configuration,
    created_by_id: i32,
    page: i32,
    page_size: i32,
) -> Result<models::SearchUserTitleGroupComments200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/search/title-group-comments/user",
    )
    .query(&[("created_by_id", created_by_id)])
    .query(&[("page", page)])
    .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_user_torrent_request_comments(
    configuration: &Configuration,
    created_by_id: i32,
    page: i32,
    page_size: i32,
) -> Result<models::SearchUserTorrentRequestComments200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/search/torrent-request-comments/user",
    )
    .query(&[("created_by_id", created_by_id)])
    .query(&[("page", page)])
    .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn search_users(
    configuration: &Configuration,
    search_users_query: models::SearchUsersQuery,
) -> Result<models::SearchUsers200Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/search/users").json(&search_users_query);
    super::send_json(builder).await
}

pub async fn search_users_lite(
    configuration: &Configuration,
    username: &str,
) -> Result<models::SearchUsersLite200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/users/lite")
        .query(&[("username", username)]);
    super::send_json(builder).await
}

pub async fn search_wiki_articles(
    configuration: &Configuration,
    search_string: &str,
    title_only: bool,
    page: i32,
    page_size: i32,
    order_by_column: models::WikiSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::SearchWikiArticles200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/search/wiki")
        .query(&[("search_string", search_string)])
        .query(&[("title_only", title_only)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}
