use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn get_forum_stats(
    configuration: &Configuration,
    from: chrono::NaiveDate,
    to: chrono::NaiveDate,
    interval: models::StatsInterval,
    group_by: models::ForumStatsGroupBy,
    metric: models::ForumStatsMetric,
) -> Result<models::GetForumStats200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/stats/forum")
        .query(&[("from", from)])
        .query(&[("to", to)])
        .query(&[("interval", interval)])
        .query(&[("group_by", group_by)])
        .query(&[("metric", metric)]);
    super::send_json(builder).await
}

/// Only returns the deleted torrents and the title groups per release year when no grouping is selected
pub async fn get_torrent_stats(
    configuration: &Configuration,
    from: chrono::NaiveDate,
    to: chrono::NaiveDate,
    interval: models::StatsInterval,
    group_by: models::TorrentStatsGroupBy,
) -> Result<models::GetTorrentStats200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/stats/torrents")
        .query(&[("from", from)])
        .query(&[("to", to)])
        .query(&[("interval", interval)])
        .query(&[("group_by", group_by)]);
    super::send_json(builder).await
}

pub async fn get_user_stats(
    configuration: &Configuration,
    from: chrono::NaiveDate,
    to: chrono::NaiveDate,
    interval: models::StatsInterval,
) -> Result<models::GetUserStats200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/stats/users")
        .query(&[("from", from)])
        .query(&[("to", to)])
        .query(&[("interval", interval)]);
    super::send_json(builder).await
}
