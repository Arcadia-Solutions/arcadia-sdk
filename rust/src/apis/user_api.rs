use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn change_user_class(
    configuration: &Configuration,
    id: i32,
    user_class_change: models::UserClassChange,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/users/{id}/class", id = id),
    )
    .json(&user_class_change);
    super::send(builder).await.map(drop)
}

pub async fn change_user_password(
    configuration: &Configuration,
    user_changed_password: models::UserChangedPassword,
) -> Result<models::Login200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/users/password")
        .json(&user_changed_password);
    super::send_json(builder).await
}

/// The result of the check is not stored
pub async fn check_user_registration_ip(
    configuration: &Configuration,
    id: i32,
) -> Result<models::CheckUserRegistrationIp200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/users/{id}/registration-ip/check", id = id),
    );
    super::send_json(builder).await
}

pub async fn create_api_key(
    configuration: &Configuration,
    user_created_api_key: models::UserCreatedApiKey,
) -> Result<models::CreateApiKey201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/users/api-keys")
        .json(&user_created_api_key);
    super::send_json(builder).await
}

pub async fn create_irc_account(
    configuration: &Configuration,
) -> Result<models::ResetIrcPassword200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/users/irc");
    super::send_json(builder).await
}

pub async fn create_password_reset_token(
    configuration: &Configuration,
    id: i32,
) -> Result<models::CreatePasswordResetToken201Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        &format!("/api/users/{id}/password-reset-token", id = id),
    );
    super::send_json(builder).await
}

/// Returns a new secret, only saved once confirmed with a code of the TOTP app
pub async fn create_two_factor_authentication_secret(
    configuration: &Configuration,
) -> Result<models::CreateTwoFactorAuthenticationSecret200Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/users/two-factor-authentication",
    );
    super::send_json(builder).await
}

pub async fn create_user_staff_note(
    configuration: &Configuration,
    id: i32,
    user_created_staff_note: models::UserCreatedStaffNote,
) -> Result<models::CreateUserStaffNote201Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        &format!("/api/users/{id}/staff-notes", id = id),
    )
    .json(&user_created_staff_note);
    super::send_json(builder).await
}

pub async fn delete_api_key(configuration: &Configuration, id: i64) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/users/api-keys/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn delete_user_staff_note(
    configuration: &Configuration,
    id: i32,
    staff_note_id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!(
            "/api/users/{id}/staff-notes/{staff_note_id}",
            id = id,
            staff_note_id = staff_note_id
        ),
    );
    super::send(builder).await.map(drop)
}

pub async fn disable_two_factor_authentication(
    configuration: &Configuration,
    disable_two_factor_authentication: models::DisableTwoFactorAuthentication,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/users/two-factor-authentication",
    )
    .json(&disable_two_factor_authentication);
    super::send(builder).await.map(drop)
}

pub async fn disable_user_two_factor_authentication(
    configuration: &Configuration,
    id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/users/{id}/two-factor-authentication", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn download_user_torrents(
    configuration: &Configuration,
    r#type: models::UserTorrentsArchiveKind,
) -> Result<reqwest::Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/users/me/torrents-archive")
        .query(&[("type", r#type)]);
    super::send(builder).await
}

pub async fn edit_user(
    configuration: &Configuration,
    edited_user: models::EditedUser,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::PUT, "/api/users").json(&edited_user);
    super::send(builder).await.map(drop)
}

pub async fn edit_user_permissions(
    configuration: &Configuration,
    id: i32,
    updated_user_permissions: models::UpdatedUserPermissions,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/users/{id}/permissions", id = id),
    )
    .json(&updated_user_permissions);
    super::send(builder).await.map(drop)
}

pub async fn edit_user_staff_note(
    configuration: &Configuration,
    id: i32,
    staff_note_id: i64,
    edited_user_staff_note: models::EditedUserStaffNote,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!(
            "/api/users/{id}/staff-notes/{staff_note_id}",
            id = id,
            staff_note_id = staff_note_id
        ),
    )
    .json(&edited_user_staff_note);
    super::send(builder).await.map(drop)
}

pub async fn enable_two_factor_authentication(
    configuration: &Configuration,
    enable_two_factor_authentication: models::EnableTwoFactorAuthentication,
) -> Result<models::EnableTwoFactorAuthentication200Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        "/api/users/two-factor-authentication",
    )
    .json(&enable_two_factor_authentication);
    super::send_json(builder).await
}

/// The API keys of the current user
pub async fn get_api_keys(
    configuration: &Configuration,
) -> Result<models::GetApiKeys200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/users/api-keys");
    super::send_json(builder).await
}

pub async fn get_me(configuration: &Configuration) -> Result<models::GetMe200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/users/me");
    super::send_json(builder).await
}

pub async fn get_torrent_activities_overview(
    configuration: &Configuration,
    hours_seeding_per_day: i32,
    seeders_per_torrent: models::SeedersPerTorrent,
) -> Result<models::GetTorrentActivitiesOverview200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/users/torrent-activities/overview",
    )
    .query(&[("hours_seeding_per_day", hours_seeding_per_day)])
    .query(&[("seeders_per_torrent", seeders_per_torrent)]);
    super::send_json(builder).await
}

pub async fn get_user(
    configuration: &Configuration,
    id: i32,
) -> Result<models::GetUser200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/users").query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn get_user_permissions(
    configuration: &Configuration,
    id: i32,
) -> Result<models::GetUserPermissions200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/users/{id}/permissions", id = id),
    );
    super::send_json(builder).await
}

/// The registration ip of the user and its stored check
pub async fn get_user_registration_ip(
    configuration: &Configuration,
    id: i32,
) -> Result<models::GetUserRegistrationIp200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/users/{id}/registration-ip", id = id),
    );
    super::send_json(builder).await
}

pub async fn get_user_settings(
    configuration: &Configuration,
) -> Result<models::GetUserSettings200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/users/settings");
    super::send_json(builder).await
}

pub async fn get_user_staff_notes(
    configuration: &Configuration,
    id: i32,
) -> Result<models::GetUserStaffNotes200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/users/{id}/staff-notes", id = id),
    );
    super::send_json(builder).await
}

pub async fn get_user_torrent_activities(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    include_unseeded_torrents: bool,
    order_by_column: models::TorrentActivityOrderByColumn,
    order_by_direction: models::OrderByDirection,
    hours_seeding_per_day: i32,
    seeders_per_torrent: models::SeedersPerTorrent,
) -> Result<models::GetUserTorrentActivities200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/users/torrent-activities")
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("include_unseeded_torrents", include_unseeded_torrents)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)])
        .query(&[("hours_seeding_per_day", hours_seeding_per_day)])
        .query(&[("seeders_per_torrent", seeders_per_torrent)]);
    super::send_json(builder).await
}

pub async fn lock_user_class(
    configuration: &Configuration,
    id: i32,
    user_class_lock_status: models::UserClassLockStatus,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/users/{id}/lock-class", id = id),
    )
    .json(&user_class_lock_status);
    super::send(builder).await.map(drop)
}

pub async fn remove_user_warnings(configuration: &Configuration, id: i32) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/users/{id}/warnings", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn reset_irc_password(
    configuration: &Configuration,
) -> Result<models::ResetIrcPassword200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/users/irc");
    super::send_json(builder).await
}

pub async fn reset_passkey(
    configuration: &Configuration,
) -> Result<models::ResetPasskey200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/users/passkey");
    super::send_json(builder).await
}

pub async fn search_bonus_points_logs(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    order_by_column: models::BonusPointsLogOrderByColumn,
    order_by_direction: models::OrderByDirection,
    from_date: &str,
    to_date: &str,
    actions: &str,
    user_id: i32,
) -> Result<models::SearchBonusPointsLogs200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/users/bonus-points-logs")
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)])
        .query(&[("from_date", from_date)])
        .query(&[("to_date", to_date)])
        .query(&[("actions", actions)])
        .query(&[("user_id", user_id)]);
    super::send_json(builder).await
}

pub async fn send_email_confirmation_link(configuration: &Configuration) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/users/email-confirmation");
    super::send(builder).await.map(drop)
}

pub async fn set_user_custom_title(
    configuration: &Configuration,
    id: i32,
    update_user_custom_title: models::UpdateUserCustomTitle,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/users/{id}/custom-title", id = id),
    )
    .json(&update_user_custom_title);
    super::send(builder).await.map(drop)
}

pub async fn set_user_registration_ip_check(
    configuration: &Configuration,
    id: i32,
    ip_check: models::IpCheck,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/users/{id}/registration-ip", id = id),
    )
    .json(&ip_check);
    super::send(builder).await.map(drop)
}

pub async fn staff_edit_user(
    configuration: &Configuration,
    id: i32,
    edited_user: models::EditedUser,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/users/{id}/profile", id = id),
    )
    .json(&edited_user);
    super::send(builder).await.map(drop)
}

pub async fn update_uploaded_torrents_anonymity(
    configuration: &Configuration,
    update_uploaded_torrents_anonymity: models::UpdateUploadedTorrentsAnonymity,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        "/api/users/uploaded-torrents-anonymity",
    )
    .json(&update_uploaded_torrents_anonymity);
    super::send(builder).await.map(drop)
}

pub async fn update_user_settings(
    configuration: &Configuration,
    user_settings: models::UserSettings,
) -> Result<(), Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/users/settings").json(&user_settings);
    super::send(builder).await.map(drop)
}

pub async fn warn_user(
    configuration: &Configuration,
    user_created_user_warning: models::UserCreatedUserWarning,
) -> Result<models::WarnUser201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/users/warn")
        .json(&user_created_user_warning);
    super::send_json(builder).await
}
