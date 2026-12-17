use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_related_forum_thread(
    configuration: &Configuration,
    create_related_forum_thread: models::CreateRelatedForumThread,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/related-forum-threads")
        .json(&create_related_forum_thread);
    super::send(builder).await.map(drop)
}

pub async fn delete_related_forum_thread(
    configuration: &Configuration,
    item_type: models::SiteHighlightItemType,
    item_id: i64,
    forum_thread_id: i64,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/related-forum-threads")
        .query(&[("item_type", item_type)])
        .query(&[("item_id", item_id)])
        .query(&[("forum_thread_id", forum_thread_id)]);
    super::send(builder).await.map(drop)
}
