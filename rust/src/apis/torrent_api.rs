use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_torrent(
    configuration: &Configuration,
    bonus_points_snatch_cost: i64,
    container: &str,
    edition_group_id: i32,
    extras: &str,
    features: &str,
    languages: &str,
    logs: Vec<String>,
    release_name: &str,
    subtitle_languages: &str,
    torrent_file: reqwest::multipart::Part,
    uploaded_as_anonymous: bool,
    audio_bitrate: Option<i32>,
    audio_bitrate_sampling: Option<models::AudioBitrateSampling>,
    audio_channels: Option<&str>,
    audio_codec: Option<models::AudioCodec>,
    description: Option<&str>,
    duration: Option<i32>,
    extra_text: Option<&str>,
    mediainfo: Option<&str>,
    release_group: Option<&str>,
    trumpable: Option<&str>,
    version: Option<&str>,
    video_codec: Option<models::VideoCodec>,
    video_resolution: Option<models::VideoResolution>,
    video_resolution_other_x: Option<i32>,
    video_resolution_other_y: Option<i32>,
) -> Result<models::EditTorrent200Response, Error> {
    let mut form = reqwest::multipart::Form::new();
    if let Some(value) = audio_bitrate {
        form = form.text("audio_bitrate", value.to_string());
    }
    if let Some(value) = audio_bitrate_sampling {
        form = form.text("audio_bitrate_sampling", value.to_string());
    }
    if let Some(value) = audio_channels {
        form = form.text("audio_channels", value.to_string());
    }
    if let Some(value) = audio_codec {
        form = form.text("audio_codec", value.to_string());
    }
    form = form.text(
        "bonus_points_snatch_cost",
        bonus_points_snatch_cost.to_string(),
    );
    form = form.text("container", container.to_string());
    if let Some(value) = description {
        form = form.text("description", value.to_string());
    }
    if let Some(value) = duration {
        form = form.text("duration", value.to_string());
    }
    form = form.text("edition_group_id", edition_group_id.to_string());
    if let Some(value) = extra_text {
        form = form.text("extra_text", value.to_string());
    }
    form = form.text("extras", extras.to_string());
    form = form.text("features", features.to_string());
    form = form.text("languages", languages.to_string());
    for value in logs {
        form = form.text("logs", value.to_string());
    }
    if let Some(value) = mediainfo {
        form = form.text("mediainfo", value.to_string());
    }
    if let Some(value) = release_group {
        form = form.text("release_group", value.to_string());
    }
    form = form.text("release_name", release_name.to_string());
    form = form.text("subtitle_languages", subtitle_languages.to_string());
    form = form.part("torrent_file", torrent_file);
    if let Some(value) = trumpable {
        form = form.text("trumpable", value.to_string());
    }
    form = form.text("uploaded_as_anonymous", uploaded_as_anonymous.to_string());
    if let Some(value) = version {
        form = form.text("version", value.to_string());
    }
    if let Some(value) = video_codec {
        form = form.text("video_codec", value.to_string());
    }
    if let Some(value) = video_resolution {
        form = form.text("video_resolution", value.to_string());
    }
    if let Some(value) = video_resolution_other_x {
        form = form.text("video_resolution_other_x", value.to_string());
    }
    if let Some(value) = video_resolution_other_y {
        form = form.text("video_resolution_other_y", value.to_string());
    }
    let builder = super::request(configuration, Method::POST, "/api/torrents").multipart(form);
    super::send_json(builder).await
}

pub async fn create_torrent_report(
    configuration: &Configuration,
    user_created_torrent_report: models::UserCreatedTorrentReport,
) -> Result<models::CreateTorrentReport200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/torrents/reports")
        .json(&user_created_torrent_report);
    super::send_json(builder).await
}

pub async fn delete_torrent(
    configuration: &Configuration,
    torrent_to_delete: models::TorrentToDelete,
) -> Result<(), Error> {
    let builder =
        super::request(configuration, Method::DELETE, "/api/torrents").json(&torrent_to_delete);
    super::send(builder).await.map(drop)
}

pub async fn delete_torrent_report(
    configuration: &Configuration,
    torrent_report_id: i64,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/torrents/reports")
        .query(&[("torrent_report_id", torrent_report_id)]);
    super::send(builder).await.map(drop)
}

pub async fn download_torrent_file(
    configuration: &Configuration,
    id: i32,
) -> Result<reqwest::Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/torrents").query(&[("id", id)]);
    super::send(builder).await
}

pub async fn edit_torrent(
    configuration: &Configuration,
    edited_torrent: models::EditedTorrent,
) -> Result<models::EditTorrent200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/torrents").json(&edited_torrent);
    super::send_json(builder).await
}

pub async fn edit_torrent_factors(
    configuration: &Configuration,
    edit_torrent_up_down_factors: models::EditTorrentUpDownFactors,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::PUT, "/api/torrents/up-down-factors")
        .json(&edit_torrent_up_down_factors);
    super::send(builder).await.map(drop)
}

/// The title groups whose torrents were snatched the most in the period, cached when they are not filtered by tags
pub async fn get_top_title_groups(
    configuration: &Configuration,
    period: models::TopPeriod,
    tag_match_mode: models::TagMatchMode,
    tags: Option<Vec<String>>,
) -> Result<models::GetTopTitleGroups200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/torrents/top")
        .query(&[("period", period)])
        .query(
            &tags
                .iter()
                .flatten()
                .map(|value| ("tags[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("tag_match_mode", tag_match_mode)]);
    super::send_json(builder).await
}

/// The title groups whose torrents were snatched the most between the two dates
pub async fn get_top_title_groups_of_custom_period(
    configuration: &Configuration,
    from: chrono::NaiveDate,
    to: chrono::NaiveDate,
    tag_match_mode: models::TagMatchMode,
    tags: Option<Vec<String>>,
) -> Result<models::GetTopTitleGroups200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/torrents/top/custom-period",
    )
    .query(&[("from", from)])
    .query(&[("to", to)])
    .query(
        &tags
            .iter()
            .flatten()
            .map(|value| ("tags[]", value))
            .collect::<Vec<_>>(),
    )
    .query(&[("tag_match_mode", tag_match_mode)]);
    super::send_json(builder).await
}

/// The activities of every user on the torrent
pub async fn get_torrent_activities(
    configuration: &Configuration,
    torrent_id: i32,
    page: i32,
    page_size: i32,
    order_by_column: models::TorrentActivityOfTorrentOrderByColumn,
    order_by_direction: models::OrderByDirection,
) -> Result<models::GetTorrentActivities200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/torrents/activities")
        .query(&[("torrent_id", torrent_id)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn get_torrent_peers(
    configuration: &Configuration,
    torrent_id: i32,
) -> Result<models::GetTorrentPeers200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/torrents/peers")
        .query(&[("torrent_id", torrent_id)]);
    super::send_json(builder).await
}

pub async fn get_torrent_title_group_id(
    configuration: &Configuration,
    torrent_id: i32,
) -> Result<models::GetTorrentTitleGroupId200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/torrents/title-group-id")
        .query(&[("torrent_id", torrent_id)]);
    super::send_json(builder).await
}

pub async fn get_upload_information(
    configuration: &Configuration,
) -> Result<models::GetUploadInformation200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/torrents/upload-info");
    super::send_json(builder).await
}

pub async fn move_torrent_to_edition_group(
    configuration: &Configuration,
    move_torrent_to_edition_group: models::MoveTorrentToEditionGroup,
) -> Result<models::EditTorrent200Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        "/api/torrents/move-to-edition-group",
    )
    .json(&move_torrent_to_edition_group);
    super::send_json(builder).await
}

pub async fn request_reseed(configuration: &Configuration, id: i32) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        &format!("/api/torrents/{id}/reseed-request", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn set_torrent_staff_checked(
    configuration: &Configuration,
    set_torrent_staff_checked: models::SetTorrentStaffChecked,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::PUT, "/api/torrents/staff-checked")
        .json(&set_torrent_staff_checked);
    super::send(builder).await.map(drop)
}
