#![cfg_attr(not(feature = "full"), allow(dead_code))]

use std::fmt;

use configuration::Configuration;
use reqwest::{Method, RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;

#[derive(Debug)]
pub enum Error {
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
    /// The server answered with a client or server error status
    Response {
        status: StatusCode,
        content: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Reqwest(e) => write!(f, "request failed: {e}"),
            Error::Serde(e) => write!(f, "invalid response body: {e}"),
            Error::Response { status, content } => write!(f, "server answered {status}: {content}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Reqwest(e) => Some(e),
            Error::Serde(e) => Some(e),
            Error::Response { .. } => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e)
    }
}

/// Percent-encodes everything but the unreserved characters of RFC 3986, for path parameters
fn urlencode(s: &str) -> String {
    const PATH_ENCODING_SET: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');
    percent_encoding::utf8_percent_encode(s, PATH_ENCODING_SET).to_string()
}

fn request(configuration: &Configuration, method: Method, path: &str) -> RequestBuilder {
    let mut builder = configuration
        .client
        .request(method, format!("{}{path}", configuration.base_path));
    if let Some(user_agent) = &configuration.user_agent {
        builder = builder.header(reqwest::header::USER_AGENT, user_agent);
    }
    if let Some(token) = &configuration.bearer_access_token {
        builder = builder.bearer_auth(token);
    }
    builder
}

/// Sends the request, turning client and server error statuses into [`Error::Response`]
async fn send(builder: RequestBuilder) -> Result<Response, Error> {
    let response = builder.send().await?;
    let status = response.status();
    if status.is_client_error() || status.is_server_error() {
        return Err(Error::Response {
            status,
            content: response.text().await?,
        });
    }
    Ok(response)
}

async fn send_json<T: DeserializeOwned>(builder: RequestBuilder) -> Result<T, Error> {
    Ok(serde_json::from_slice(
        &send(builder).await?.bytes().await?,
    )?)
}

#[cfg(feature = "advent-calendars")]
pub mod advent_calendars_api;
#[cfg(feature = "affiliated-artist")]
pub mod affiliated_artist_api;
#[cfg(feature = "arcadia-settings")]
pub mod arcadia_settings_api;
#[cfg(feature = "artist")]
pub mod artist_api;
#[cfg(feature = "auth")]
pub mod auth_api;
#[cfg(feature = "bookmark")]
pub mod bookmark_api;
#[cfg(feature = "collage")]
pub mod collage_api;
#[cfg(feature = "conversation")]
pub mod conversation_api;
#[cfg(feature = "css-sheet")]
pub mod css_sheet_api;
#[cfg(feature = "donation")]
pub mod donation_api;
#[cfg(feature = "edition-group")]
pub mod edition_group_api;
#[cfg(feature = "emojis")]
pub mod emojis_api;
#[cfg(feature = "external-source")]
pub mod external_source_api;
#[cfg(feature = "forum")]
pub mod forum_api;
#[cfg(feature = "gift")]
pub mod gift_api;
#[cfg(feature = "home")]
pub mod home_api;
#[cfg(feature = "image-host")]
pub mod image_host_api;
#[cfg(feature = "invitation")]
pub mod invitation_api;
#[cfg(feature = "maintenance-tools")]
pub mod maintenance_tools_api;
#[cfg(feature = "master-group")]
pub mod master_group_api;
#[cfg(feature = "notification")]
pub mod notification_api;
#[cfg(feature = "o-auth")]
pub mod o_auth_api;
#[cfg(feature = "related-forum-threads")]
pub mod related_forum_threads_api;
#[cfg(feature = "search")]
pub mod search_api;
#[cfg(feature = "series")]
pub mod series_api;
#[cfg(feature = "shop")]
pub mod shop_api;
#[cfg(feature = "site-highlights")]
pub mod site_highlights_api;
#[cfg(feature = "staff-pm")]
pub mod staff_pm_api;
#[cfg(feature = "stats")]
pub mod stats_api;
#[cfg(feature = "subscription")]
pub mod subscription_api;
#[cfg(feature = "title-group")]
pub mod title_group_api;
#[cfg(feature = "title-group-tag")]
pub mod title_group_tag_api;
#[cfg(feature = "torrent")]
pub mod torrent_api;
#[cfg(feature = "torrent-request")]
pub mod torrent_request_api;
#[cfg(feature = "unauthorized-access")]
pub mod unauthorized_access_api;
#[cfg(feature = "user")]
pub mod user_api;
#[cfg(feature = "user-application")]
pub mod user_application_api;
#[cfg(feature = "user-badge")]
pub mod user_badge_api;
#[cfg(feature = "user-badge-category")]
pub mod user_badge_category_api;
#[cfg(feature = "user-class")]
pub mod user_class_api;
#[cfg(feature = "user-edit-change-logs")]
pub mod user_edit_change_logs_api;
#[cfg(feature = "wiki")]
pub mod wiki_api;

pub mod configuration;
