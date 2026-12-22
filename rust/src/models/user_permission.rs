use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum UserPermission {
    #[default]
    #[serde(rename = "upload_torrent")]
    UploadTorrent,
    #[serde(rename = "download_torrent")]
    DownloadTorrent,
    #[serde(rename = "create_torrent_request")]
    CreateTorrentRequest,
    #[serde(rename = "immune_activity_pruning")]
    ImmuneActivityPruning,
    #[serde(rename = "edit_title_group")]
    EditTitleGroup,
    #[serde(rename = "edit_title_group_comment")]
    EditTitleGroupComment,
    #[serde(rename = "edit_edition_group")]
    EditEditionGroup,
    #[serde(rename = "edit_torrent")]
    EditTorrent,
    #[serde(rename = "edit_artist")]
    EditArtist,
    #[serde(rename = "delete_artist")]
    DeleteArtist,
    #[serde(rename = "delete_title_group")]
    DeleteTitleGroup,
    #[serde(rename = "edit_collage")]
    EditCollage,
    #[serde(rename = "delete_collage")]
    DeleteCollage,
    #[serde(rename = "edit_series")]
    EditSeries,
    #[serde(rename = "delete_series")]
    DeleteSeries,
    #[serde(rename = "remove_title_group_from_series")]
    RemoveTitleGroupFromSeries,
    #[serde(rename = "edit_torrent_request")]
    EditTorrentRequest,
    #[serde(rename = "edit_forum_post")]
    EditForumPost,
    #[serde(rename = "edit_forum_thread")]
    EditForumThread,
    #[serde(rename = "pin_forum_thread")]
    PinForumThread,
    #[serde(rename = "lock_forum_thread")]
    LockForumThread,
    #[serde(rename = "edit_forum_sub_category")]
    EditForumSubCategory,
    #[serde(rename = "edit_forum_category")]
    EditForumCategory,
    #[serde(rename = "create_forum_category")]
    CreateForumCategory,
    #[serde(rename = "create_forum_sub_category")]
    CreateForumSubCategory,
    #[serde(rename = "create_forum_thread")]
    CreateForumThread,
    #[serde(rename = "create_forum_post")]
    CreateForumPost,
    #[serde(rename = "delete_forum_category")]
    DeleteForumCategory,
    #[serde(rename = "delete_forum_sub_category")]
    DeleteForumSubCategory,
    #[serde(rename = "delete_forum_thread")]
    DeleteForumThread,
    #[serde(rename = "delete_forum_post")]
    DeleteForumPost,
    #[serde(rename = "delete_title_group_comment")]
    DeleteTitleGroupComment,
    #[serde(rename = "delete_torrent_request_comment")]
    DeleteTorrentRequestComment,
    #[serde(rename = "delete_torrent_request")]
    DeleteTorrentRequest,
    #[serde(rename = "send_pm")]
    SendPm,
    #[serde(rename = "create_css_sheet")]
    CreateCssSheet,
    #[serde(rename = "edit_css_sheet")]
    EditCssSheet,
    #[serde(rename = "read_staff_pm")]
    ReadStaffPm,
    #[serde(rename = "reply_staff_pm")]
    ReplyStaffPm,
    #[serde(rename = "resolve_staff_pm")]
    ResolveStaffPm,
    #[serde(rename = "unresolve_staff_pm")]
    UnresolveStaffPm,
    #[serde(rename = "manage_title_group_tags")]
    ManageTitleGroupTags,
    #[serde(rename = "edit_title_group_tag")]
    EditTitleGroupTag,
    #[serde(rename = "delete_torrent")]
    DeleteTorrent,
    #[serde(rename = "request_reseed")]
    RequestReseed,
    #[serde(rename = "set_torrent_staff_checked")]
    SetTorrentStaffChecked,
    #[serde(rename = "get_user_application")]
    GetUserApplication,
    #[serde(rename = "update_user_application")]
    UpdateUserApplication,
    #[serde(rename = "warn_user")]
    WarnUser,
    #[serde(rename = "ban_user")]
    BanUser,
    #[serde(rename = "remove_user_warning")]
    RemoveUserWarning,
    #[serde(rename = "edit_user")]
    EditUser,
    #[serde(rename = "generate_reset_password_token")]
    GenerateResetPasswordToken,
    #[serde(rename = "disable_user_two_factor_authentication")]
    DisableUserTwoFactorAuthentication,
    #[serde(rename = "create_wiki_article")]
    CreateWikiArticle,
    #[serde(rename = "edit_wiki_article")]
    EditWikiArticle,
    #[serde(rename = "link_similar_wiki_articles")]
    LinkSimilarWikiArticles,
    #[serde(rename = "create_user_class")]
    CreateUserClass,
    #[serde(rename = "edit_user_class")]
    EditUserClass,
    #[serde(rename = "delete_user_class")]
    DeleteUserClass,
    #[serde(rename = "set_and_view_user_permissions")]
    SetAndViewUserPermissions,
    #[serde(rename = "lock_user_class")]
    LockUserClass,
    #[serde(rename = "change_user_class")]
    ChangeUserClass,
    #[serde(rename = "edit_arcadia_settings")]
    EditArcadiaSettings,
    #[serde(rename = "create_donation")]
    CreateDonation,
    #[serde(rename = "edit_donation")]
    EditDonation,
    #[serde(rename = "delete_donation")]
    DeleteDonation,
    #[serde(rename = "search_donation")]
    SearchDonation,
    #[serde(rename = "search_users")]
    SearchUsers,
    #[serde(rename = "search_unauthorized_access")]
    SearchUnauthorizedAccess,
    #[serde(rename = "search_user_edit_change_logs")]
    SearchUserEditChangeLogs,
    #[serde(rename = "delete_user_edit_change_log")]
    DeleteUserEditChangeLog,
    #[serde(rename = "view_torrent_peers_and_activities")]
    ViewTorrentPeersAndActivities,
    #[serde(rename = "edit_torrent_up_down_factors")]
    EditTorrentUpDownFactors,
    #[serde(rename = "delete_collage_entry")]
    DeleteCollageEntry,
    #[serde(rename = "delete_torrent_report")]
    DeleteTorrentReport,
    #[serde(rename = "see_foreign_torrent_clients")]
    SeeForeignTorrentClients,
    #[serde(rename = "set_user_custom_title")]
    SetUserCustomTitle,
    #[serde(rename = "merge_title_group")]
    MergeTitleGroup,
    #[serde(rename = "delete_edition_group")]
    DeleteEditionGroup,
    #[serde(rename = "move_torrent_to_other_edition_group")]
    MoveTorrentToOtherEditionGroup,
    #[serde(rename = "view_stats_details")]
    ViewStatsDetails,
    #[serde(rename = "read_all_conversations")]
    ReadAllConversations,
    #[serde(rename = "create_user_badge")]
    CreateUserBadge,
    #[serde(rename = "edit_user_badge")]
    EditUserBadge,
    #[serde(rename = "delete_user_badge")]
    DeleteUserBadge,
    #[serde(rename = "view_invisible_user_badges")]
    ViewInvisibleUserBadges,
    #[serde(rename = "create_user_badge_category")]
    CreateUserBadgeCategory,
    #[serde(rename = "edit_user_badge_category")]
    EditUserBadgeCategory,
    #[serde(rename = "delete_user_badge_category")]
    DeleteUserBadgeCategory,
    #[serde(rename = "award_user_badge")]
    AwardUserBadge,
    #[serde(rename = "revoke_user_badge")]
    RevokeUserBadge,
    #[serde(rename = "manage_site_highlights")]
    ManageSiteHighlights,
    #[serde(rename = "manage_related_forum_thread")]
    ManageRelatedForumThread,
    #[serde(rename = "create_forum_poll_vote")]
    CreateForumPollVote,
    #[serde(rename = "use_maintenance_tools")]
    UseMaintenanceTools,
    #[serde(rename = "edit_torrent_trumpable")]
    EditTorrentTrumpable,
    #[serde(rename = "link_similar_title_group")]
    LinkSimilarTitleGroup,
    #[serde(rename = "unlink_similar_title_group")]
    UnlinkSimilarTitleGroup,
    #[serde(rename = "send_mass_pm")]
    SendMassPm,
    #[serde(rename = "see_paranoia_hidden_user_info")]
    SeeParanoiaHiddenUserInfo,
    #[serde(rename = "see_foreign_bonus_points_logs")]
    SeeForeignBonusPointsLogs,
    #[serde(rename = "react_to_content")]
    ReactToContent,
    #[serde(rename = "view_foreign_invitations")]
    ViewForeignInvitations,
    #[serde(rename = "view_foreign_hit_and_runs")]
    ViewForeignHitAndRuns,
    #[serde(rename = "write_user_staff_note")]
    WriteUserStaffNote,
    #[serde(rename = "edit_user_staff_notes")]
    EditUserStaffNotes,
    #[serde(rename = "view_foreign_user_staff_notes")]
    ViewForeignUserStaffNotes,
    #[serde(rename = "view_registration_ips")]
    ViewRegistrationIps,
    #[serde(rename = "manage_advent_calendars")]
    ManageAdventCalendars,
    #[serde(rename = "manage_unfilled_requests")]
    ManageUnfilledRequests,
    #[serde(rename = "rate_title_groups")]
    RateTitleGroups,
    #[serde(rename = "delete_title_group_rating")]
    DeleteTitleGroupRating,
}

impl std::fmt::Display for UserPermission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::UploadTorrent => "upload_torrent",
            Self::DownloadTorrent => "download_torrent",
            Self::CreateTorrentRequest => "create_torrent_request",
            Self::ImmuneActivityPruning => "immune_activity_pruning",
            Self::EditTitleGroup => "edit_title_group",
            Self::EditTitleGroupComment => "edit_title_group_comment",
            Self::EditEditionGroup => "edit_edition_group",
            Self::EditTorrent => "edit_torrent",
            Self::EditArtist => "edit_artist",
            Self::DeleteArtist => "delete_artist",
            Self::DeleteTitleGroup => "delete_title_group",
            Self::EditCollage => "edit_collage",
            Self::DeleteCollage => "delete_collage",
            Self::EditSeries => "edit_series",
            Self::DeleteSeries => "delete_series",
            Self::RemoveTitleGroupFromSeries => "remove_title_group_from_series",
            Self::EditTorrentRequest => "edit_torrent_request",
            Self::EditForumPost => "edit_forum_post",
            Self::EditForumThread => "edit_forum_thread",
            Self::PinForumThread => "pin_forum_thread",
            Self::LockForumThread => "lock_forum_thread",
            Self::EditForumSubCategory => "edit_forum_sub_category",
            Self::EditForumCategory => "edit_forum_category",
            Self::CreateForumCategory => "create_forum_category",
            Self::CreateForumSubCategory => "create_forum_sub_category",
            Self::CreateForumThread => "create_forum_thread",
            Self::CreateForumPost => "create_forum_post",
            Self::DeleteForumCategory => "delete_forum_category",
            Self::DeleteForumSubCategory => "delete_forum_sub_category",
            Self::DeleteForumThread => "delete_forum_thread",
            Self::DeleteForumPost => "delete_forum_post",
            Self::DeleteTitleGroupComment => "delete_title_group_comment",
            Self::DeleteTorrentRequestComment => "delete_torrent_request_comment",
            Self::DeleteTorrentRequest => "delete_torrent_request",
            Self::SendPm => "send_pm",
            Self::CreateCssSheet => "create_css_sheet",
            Self::EditCssSheet => "edit_css_sheet",
            Self::ReadStaffPm => "read_staff_pm",
            Self::ReplyStaffPm => "reply_staff_pm",
            Self::ResolveStaffPm => "resolve_staff_pm",
            Self::UnresolveStaffPm => "unresolve_staff_pm",
            Self::ManageTitleGroupTags => "manage_title_group_tags",
            Self::EditTitleGroupTag => "edit_title_group_tag",
            Self::DeleteTorrent => "delete_torrent",
            Self::RequestReseed => "request_reseed",
            Self::SetTorrentStaffChecked => "set_torrent_staff_checked",
            Self::GetUserApplication => "get_user_application",
            Self::UpdateUserApplication => "update_user_application",
            Self::WarnUser => "warn_user",
            Self::BanUser => "ban_user",
            Self::RemoveUserWarning => "remove_user_warning",
            Self::EditUser => "edit_user",
            Self::GenerateResetPasswordToken => "generate_reset_password_token",
            Self::DisableUserTwoFactorAuthentication => "disable_user_two_factor_authentication",
            Self::CreateWikiArticle => "create_wiki_article",
            Self::EditWikiArticle => "edit_wiki_article",
            Self::LinkSimilarWikiArticles => "link_similar_wiki_articles",
            Self::CreateUserClass => "create_user_class",
            Self::EditUserClass => "edit_user_class",
            Self::DeleteUserClass => "delete_user_class",
            Self::SetAndViewUserPermissions => "set_and_view_user_permissions",
            Self::LockUserClass => "lock_user_class",
            Self::ChangeUserClass => "change_user_class",
            Self::EditArcadiaSettings => "edit_arcadia_settings",
            Self::CreateDonation => "create_donation",
            Self::EditDonation => "edit_donation",
            Self::DeleteDonation => "delete_donation",
            Self::SearchDonation => "search_donation",
            Self::SearchUsers => "search_users",
            Self::SearchUnauthorizedAccess => "search_unauthorized_access",
            Self::SearchUserEditChangeLogs => "search_user_edit_change_logs",
            Self::DeleteUserEditChangeLog => "delete_user_edit_change_log",
            Self::ViewTorrentPeersAndActivities => "view_torrent_peers_and_activities",
            Self::EditTorrentUpDownFactors => "edit_torrent_up_down_factors",
            Self::DeleteCollageEntry => "delete_collage_entry",
            Self::DeleteTorrentReport => "delete_torrent_report",
            Self::SeeForeignTorrentClients => "see_foreign_torrent_clients",
            Self::SetUserCustomTitle => "set_user_custom_title",
            Self::MergeTitleGroup => "merge_title_group",
            Self::DeleteEditionGroup => "delete_edition_group",
            Self::MoveTorrentToOtherEditionGroup => "move_torrent_to_other_edition_group",
            Self::ViewStatsDetails => "view_stats_details",
            Self::ReadAllConversations => "read_all_conversations",
            Self::CreateUserBadge => "create_user_badge",
            Self::EditUserBadge => "edit_user_badge",
            Self::DeleteUserBadge => "delete_user_badge",
            Self::ViewInvisibleUserBadges => "view_invisible_user_badges",
            Self::CreateUserBadgeCategory => "create_user_badge_category",
            Self::EditUserBadgeCategory => "edit_user_badge_category",
            Self::DeleteUserBadgeCategory => "delete_user_badge_category",
            Self::AwardUserBadge => "award_user_badge",
            Self::RevokeUserBadge => "revoke_user_badge",
            Self::ManageSiteHighlights => "manage_site_highlights",
            Self::ManageRelatedForumThread => "manage_related_forum_thread",
            Self::CreateForumPollVote => "create_forum_poll_vote",
            Self::UseMaintenanceTools => "use_maintenance_tools",
            Self::EditTorrentTrumpable => "edit_torrent_trumpable",
            Self::LinkSimilarTitleGroup => "link_similar_title_group",
            Self::UnlinkSimilarTitleGroup => "unlink_similar_title_group",
            Self::SendMassPm => "send_mass_pm",
            Self::SeeParanoiaHiddenUserInfo => "see_paranoia_hidden_user_info",
            Self::SeeForeignBonusPointsLogs => "see_foreign_bonus_points_logs",
            Self::ReactToContent => "react_to_content",
            Self::ViewForeignInvitations => "view_foreign_invitations",
            Self::ViewForeignHitAndRuns => "view_foreign_hit_and_runs",
            Self::WriteUserStaffNote => "write_user_staff_note",
            Self::EditUserStaffNotes => "edit_user_staff_notes",
            Self::ViewForeignUserStaffNotes => "view_foreign_user_staff_notes",
            Self::ViewRegistrationIps => "view_registration_ips",
            Self::ManageAdventCalendars => "manage_advent_calendars",
            Self::ManageUnfilledRequests => "manage_unfilled_requests",
            Self::RateTitleGroups => "rate_title_groups",
            Self::DeleteTitleGroupRating => "delete_title_group_rating",
        })
    }
}
