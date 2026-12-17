use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_artist_title_groups_subscription(
    configuration: &Configuration,
    artist_id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/subscriptions/artist-title-groups",
    )
    .query(&[("artist_id", artist_id)]);
    super::send(builder).await.map(drop)
}

pub async fn create_collage_subscription(
    configuration: &Configuration,
    collage_id: i64,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/subscriptions/collages")
        .query(&[("collage_id", collage_id)]);
    super::send(builder).await.map(drop)
}

pub async fn create_forum_sub_category_threads_subscription(
    configuration: &Configuration,
    forum_sub_category_id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/subscriptions/forum-sub-category-threads",
    )
    .query(&[("forum_sub_category_id", forum_sub_category_id)]);
    super::send(builder).await.map(drop)
}

pub async fn create_forum_thread_posts_subscription(
    configuration: &Configuration,
    thread_id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/subscriptions/forum-thread-posts",
    )
    .query(&[("thread_id", thread_id)]);
    super::send(builder).await.map(drop)
}

pub async fn create_title_group_comments_subscription(
    configuration: &Configuration,
    title_group_id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/subscriptions/title-group-comments",
    )
    .query(&[("title_group_id", title_group_id)]);
    super::send(builder).await.map(drop)
}

pub async fn create_title_group_torrents_subscription(
    configuration: &Configuration,
    title_group_id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/subscriptions/title-group-torrents",
    )
    .query(&[("title_group_id", title_group_id)]);
    super::send(builder).await.map(drop)
}

pub async fn create_torrent_request_comments_subscription(
    configuration: &Configuration,
    torrent_request_id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/subscriptions/torrent-request-comments",
    )
    .query(&[("torrent_request_id", torrent_request_id)]);
    super::send(builder).await.map(drop)
}

pub async fn get_artist_title_groups_subscriptions(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::SubscriptionOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::GetArtistTitleGroupsSubscriptions200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/subscriptions/artist-title-groups",
    )
    .query(&[("page", page)])
    .query(&[("page_size", page_size)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn get_collage_subscriptions(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::SubscriptionOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::GetCollageSubscriptions200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/subscriptions/collages")
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn get_forum_sub_category_threads_subscriptions(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::SubscriptionOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::GetForumSubCategoryThreadsSubscriptions200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/subscriptions/forum-sub-category-threads",
    )
    .query(&[("page", page)])
    .query(&[("page_size", page_size)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn get_forum_thread_posts_subscriptions(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::SubscriptionOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::GetForumThreadPostsSubscriptions200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/subscriptions/forum-thread-posts",
    )
    .query(&[("page", page)])
    .query(&[("page_size", page_size)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn get_title_group_comments_subscriptions(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::SubscriptionOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::GetTitleGroupCommentsSubscriptions200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/subscriptions/title-group-comments",
    )
    .query(&[("page", page)])
    .query(&[("page_size", page_size)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn get_title_group_torrents_subscriptions(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::SubscriptionOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::GetTitleGroupCommentsSubscriptions200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/subscriptions/title-group-torrents",
    )
    .query(&[("page", page)])
    .query(&[("page_size", page_size)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn get_torrent_request_comments_subscriptions(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::SubscriptionOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::SearchTorrentRequests200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/subscriptions/torrent-request-comments",
    )
    .query(&[("page", page)])
    .query(&[("page_size", page_size)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn remove_artist_title_groups_subscription(
    configuration: &Configuration,
    artist_id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/subscriptions/artist-title-groups",
    )
    .query(&[("artist_id", artist_id)]);
    super::send(builder).await.map(drop)
}

pub async fn remove_collage_subscription(
    configuration: &Configuration,
    collage_id: i64,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/subscriptions/collages")
        .query(&[("collage_id", collage_id)]);
    super::send(builder).await.map(drop)
}

pub async fn remove_forum_sub_category_threads_subscription(
    configuration: &Configuration,
    forum_sub_category_id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/subscriptions/forum-sub-category-threads",
    )
    .query(&[("forum_sub_category_id", forum_sub_category_id)]);
    super::send(builder).await.map(drop)
}

pub async fn remove_forum_thread_posts_subscription(
    configuration: &Configuration,
    thread_id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/subscriptions/forum-thread-posts",
    )
    .query(&[("thread_id", thread_id)]);
    super::send(builder).await.map(drop)
}

pub async fn remove_title_group_comments_subscription(
    configuration: &Configuration,
    title_group_id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/subscriptions/title-group-comments",
    )
    .query(&[("title_group_id", title_group_id)]);
    super::send(builder).await.map(drop)
}

pub async fn remove_title_group_torrents_subscription(
    configuration: &Configuration,
    title_group_id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/subscriptions/title-group-torrents",
    )
    .query(&[("title_group_id", title_group_id)]);
    super::send(builder).await.map(drop)
}

pub async fn remove_torrent_request_comments_subscription(
    configuration: &Configuration,
    torrent_request_id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/subscriptions/torrent-request-comments",
    )
    .query(&[("torrent_request_id", torrent_request_id)]);
    super::send(builder).await.map(drop)
}
