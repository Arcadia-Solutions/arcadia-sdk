namespace Arcadia.ApiClient;

public sealed record PublicArcadiaSettings
{
    [JsonPropertyName("available_shop_items")]
    public required List<AvailableShopItem> AvailableShopItems { get; init; }

    [JsonPropertyName("bonus_points_alias")]
    public required string BonusPointsAlias { get; init; }

    [JsonPropertyName("bonus_points_decimal_places")]
    public required int BonusPointsDecimalPlaces { get; init; }

    [JsonPropertyName("display_image_host_drag_and_drop")]
    public required bool DisplayImageHostDragAndDrop { get; init; }

    [JsonPropertyName("displayable_user_stats")]
    public required List<DisplayableUserStats> DisplayableUserStats { get; init; }

    [JsonPropertyName("displayed_top_bar_stats")]
    public required List<DisplayedTopBarStats> DisplayedTopBarStats { get; init; }

    [JsonPropertyName("emails_enabled")]
    public required bool EmailsEnabled { get; init; }

    [JsonPropertyName("global_download_factor")]
    public required int GlobalDownloadFactor { get; init; }

    [JsonPropertyName("global_upload_factor")]
    public required int GlobalUploadFactor { get; init; }

    [JsonPropertyName("irc_enabled")]
    public required bool IrcEnabled { get; init; }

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

    [JsonPropertyName("torrent_request_vote_currencies")]
    public required List<TorrentRequestVoteCurrency> TorrentRequestVoteCurrencies { get; init; }

    [JsonPropertyName("two_factor_authentication_required")]
    public required bool TwoFactorAuthenticationRequired { get; init; }

    [JsonPropertyName("uploads_disabled")]
    public required bool UploadsDisabled { get; init; }

    [JsonPropertyName("user_rating_label")]
    public required string UserRatingLabel { get; init; }

    [JsonPropertyName("custom_footer")]
    public string? CustomFooter { get; init; }

    [JsonPropertyName("custom_js_code")]
    public string? CustomJsCode { get; init; }

    [JsonPropertyName("logo_subtitle")]
    public string? LogoSubtitle { get; init; }

    /// <summary>set when an advent calendar is published and currently running</summary>
    [JsonPropertyName("running_advent_calendar_button_text")]
    public string? RunningAdventCalendarButtonText { get; init; }

    [JsonPropertyName("uploads_disabled_message")]
    public string? UploadsDisabledMessage { get; init; }
}
