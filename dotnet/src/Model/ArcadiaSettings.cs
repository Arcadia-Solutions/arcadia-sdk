namespace Arcadia.ApiClient;

public sealed record ArcadiaSettings
{
    [JsonPropertyName("allow_uploader_set_torrent_bonus_points_cost")]
    public required bool AllowUploaderSetTorrentBonusPointsCost { get; init; }

    [JsonPropertyName("approved_image_hosts")]
    public required List<string> ApprovedImageHosts { get; init; }

    [JsonPropertyName("available_shop_items")]
    public required List<AvailableShopItem> AvailableShopItems { get; init; }

    [JsonPropertyName("bonus_points_alias")]
    public required string BonusPointsAlias { get; init; }

    [JsonPropertyName("bonus_points_decimal_places")]
    public required int BonusPointsDecimalPlaces { get; init; }

    [JsonPropertyName("bonus_points_given_on_upload")]
    public required long BonusPointsGivenOnUpload { get; init; }

    [JsonPropertyName("bonus_points_per_endpoint")]
    public required List<BonusPointsEndpoint> BonusPointsPerEndpoint { get; init; }

    /// <summary>When disabled, a user who already has activity on a torrent is never charged its bonus points snatch cost again when snatching it anew.</summary>
    [JsonPropertyName("charge_bonus_points_on_resnatch")]
    public required bool ChargeBonusPointsOnResnatch { get; init; }

    [JsonPropertyName("default_css_sheet_name")]
    public required string DefaultCssSheetName { get; init; }

    [JsonPropertyName("default_torrent_bonus_points_cost")]
    public required long DefaultTorrentBonusPointsCost { get; init; }

    [JsonPropertyName("default_user_bonus_points_on_registration")]
    public required long DefaultUserBonusPointsOnRegistration { get; init; }

    [JsonPropertyName("default_user_downloaded_on_registration")]
    public required long DefaultUserDownloadedOnRegistration { get; init; }

    [JsonPropertyName("default_user_freeleech_tokens_on_registration")]
    public required int DefaultUserFreeleechTokensOnRegistration { get; init; }

    [JsonPropertyName("default_user_uploaded_on_registration")]
    public required long DefaultUserUploadedOnRegistration { get; init; }

    [JsonPropertyName("display_image_host_drag_and_drop")]
    public required bool DisplayImageHostDragAndDrop { get; init; }

    [JsonPropertyName("displayable_user_stats")]
    public required List<DisplayableUserStats> DisplayableUserStats { get; init; }

    [JsonPropertyName("displayed_top_bar_stats")]
    public required List<DisplayedTopBarStats> DisplayedTopBarStats { get; init; }

    [JsonPropertyName("global_download_factor")]
    public required int GlobalDownloadFactor { get; init; }

    /// <summary>Site-wide factor (percentage, 100 = unchanged) applied to the bonus points a snatcher is charged when snatching a torrent.</summary>
    [JsonPropertyName("global_snatch_bonus_points_cost_factor")]
    public required int GlobalSnatchBonusPointsCostFactor { get; init; }

    /// <summary>Site-wide factor (percentage, 100 = unchanged) applied to the bonus points the uploader or current seeders receive when a torrent is snatched.</summary>
    [JsonPropertyName("global_snatch_bonus_points_reward_factor")]
    public required int GlobalSnatchBonusPointsRewardFactor { get; init; }

    [JsonPropertyName("global_upload_factor")]
    public required int GlobalUploadFactor { get; init; }

    /// <summary>How long after the notification a pending hit and run is confirmed, unless the user seeds the torrent again.</summary>
    [JsonPropertyName("hit_and_run_confirmation_after_hours")]
    public required int HitAndRunConfirmationAfterHours { get; init; }

    /// <summary>How long a user can stop seeding a torrent before reaching the seed time requirement, until they are notified of a pending hit and run.</summary>
    [JsonPropertyName("hit_and_run_notification_after_hours")]
    public required int HitAndRunNotificationAfterHours { get; init; }

    [JsonPropertyName("hit_and_run_warning_duration_days")]
    public required int HitAndRunWarningDurationDays { get; init; }

    [JsonPropertyName("invitation_expiration_days")]
    public required int InvitationExpirationDays { get; init; }

    [JsonPropertyName("irc_webchat_default_channels")]
    public required List<string> IrcWebchatDefaultChannels { get; init; }

    [JsonPropertyName("irc_webchat_enabled")]
    public required bool IrcWebchatEnabled { get; init; }

    [JsonPropertyName("min_amount_tags_title_group")]
    public required int MinAmountTagsTitleGroup { get; init; }

    [JsonPropertyName("open_signups")]
    public required bool OpenSignups { get; init; }

    [JsonPropertyName("rating_icons")]
    public required List<RatingIcon> RatingIcons { get; init; }

    [JsonPropertyName("reseed_requestable_after_hours")]
    public required int ReseedRequestableAfterHours { get; init; }

    /// <summary>When enabled, a torrent seeded from several clients by the same user is rewarded once per client instead of once per torrent.</summary>
    [JsonPropertyName("reward_bonus_points_per_seeding_client")]
    public required bool RewardBonusPointsPerSeedingClient { get; init; }

    [JsonPropertyName("shop_freeleech_token_base_price")]
    public required long ShopFreeleechTokenBasePrice { get; init; }

    [JsonPropertyName("shop_freeleech_token_discount_tiers")]
    public required List<FreeleechTokenDiscountTier> ShopFreeleechTokenDiscountTiers { get; init; }

    [JsonPropertyName("shop_upload_base_price_per_gb")]
    public required long ShopUploadBasePricePerGb { get; init; }

    [JsonPropertyName("shop_upload_discount_tiers")]
    public required List<UploadDiscountTier> ShopUploadDiscountTiers { get; init; }

    /// <summary>When enabled, a user can only rate a title group after snatching or seeding one of its torrents.</summary>
    [JsonPropertyName("title_group_rating_requires_snatch_or_seeding")]
    public required bool TitleGroupRatingRequiresSnatchOrSeeding { get; init; }

    [JsonPropertyName("torrent_bonus_points_cost_max")]
    public required long TorrentBonusPointsCostMax { get; init; }

    [JsonPropertyName("torrent_bonus_points_cost_min")]
    public required long TorrentBonusPointsCostMin { get; init; }

    [JsonPropertyName("torrent_request_vote_currencies")]
    public required List<TorrentRequestVoteCurrency> TorrentRequestVoteCurrencies { get; init; }

    /// <summary>When enabled, users without two factor authentication are sent to its setup page until they enable it, and cannot disable it anymore.</summary>
    [JsonPropertyName("two_factor_authentication_required")]
    public required bool TwoFactorAuthenticationRequired { get; init; }

    /// <summary>When enabled, creating new title groups, edition groups and torrents is rejected.</summary>
    [JsonPropertyName("uploads_disabled")]
    public required bool UploadsDisabled { get; init; }

    [JsonPropertyName("user_class_name_on_signup")]
    public required string UserClassNameOnSignup { get; init; }

    /// <summary>Shown before the user rating of a title group in the torrent search, e.g. \"ACV: 47%\".</summary>
    [JsonPropertyName("user_rating_label")]
    public required string UserRatingLabel { get; init; }

    [JsonPropertyName("automated_message_on_signup")]
    public string? AutomatedMessageOnSignup { get; init; }

    [JsonPropertyName("automated_message_on_signup_conversation_name")]
    public string? AutomatedMessageOnSignupConversationName { get; init; }

    [JsonPropertyName("automated_message_on_signup_locked")]
    public bool? AutomatedMessageOnSignupLocked { get; init; }

    [JsonPropertyName("automated_message_on_signup_sender_id")]
    public int? AutomatedMessageOnSignupSenderId { get; init; }

    /// <summary>Appended to the message automatically sent to an uploader when their torrent is marked as trumpable after upload. Leave empty to send the notification without it.</summary>
    [JsonPropertyName("automated_message_on_torrent_marked_trumpable")]
    public string? AutomatedMessageOnTorrentMarkedTrumpable { get; init; }

    [JsonPropertyName("custom_footer")]
    public string? CustomFooter { get; init; }

    [JsonPropertyName("custom_js_code")]
    public string? CustomJsCode { get; init; }

    /// <summary>Sent to the users warned for their hit and runs, required when there is a threshold.</summary>
    [JsonPropertyName("hit_and_run_warning_message")]
    public string? HitAndRunWarningMessage { get; init; }

    /// <summary>Amount of confirmed hit and runs at which a user is warned, each one only counts towards a single warning. Leave empty to never warn.</summary>
    [JsonPropertyName("hit_and_run_warning_threshold")]
    public int? HitAndRunWarningThreshold { get; init; }

    [JsonPropertyName("inactive_user_ban_after_days")]
    public int? InactiveUserBanAfterDays { get; init; }

    [JsonPropertyName("logo_subtitle")]
    public string? LogoSubtitle { get; init; }

    /// <summary>How long a snatched torrent must be seeded. Leave empty to disable the hit and runs.</summary>
    [JsonPropertyName("seed_time_requirement_hours")]
    public int? SeedTimeRequirementHours { get; init; }

    [JsonPropertyName("snatched_torrent_bonus_points_transferred_to")]
    public SnatchedTorrentBonusPointsTransferredTo? SnatchedTorrentBonusPointsTransferredTo { get; init; }

    [JsonPropertyName("torrent_max_release_date_allowed")]
    public string? TorrentMaxReleaseDateAllowed { get; init; }

    [JsonPropertyName("upload_page_top_text")]
    public string? UploadPageTopText { get; init; }

    /// <summary>Shown on the upload page while uploads are disabled. Leave empty to show a generic notice.</summary>
    [JsonPropertyName("uploads_disabled_message")]
    public string? UploadsDisabledMessage { get; init; }
}
