namespace Arcadia.ApiClient;

/// <summary>The settings of a user, with the additional information that is only read, never written with the settings.</summary>
public sealed record UserSettingsResponse
{
    [JsonPropertyName("css_sheet_name")]
    public required string CssSheetName { get; init; }

    [JsonPropertyName("irc_site_embed_enabled")]
    public required bool IrcSiteEmbedEnabled { get; init; }

    [JsonPropertyName("paranoia_hidden_lists")]
    public required List<HideableUserList> ParanoiaHiddenLists { get; init; }

    [JsonPropertyName("paranoia_hidden_stats")]
    public required List<DisplayableUserStats> ParanoiaHiddenStats { get; init; }

    [JsonPropertyName("show_slug_icons")]
    public required bool ShowSlugIcons { get; init; }

    [JsonPropertyName("show_upload_method")]
    public required bool ShowUploadMethod { get; init; }

    /// <summary>Amount of torrents the user uploaded anonymously. The anonymity of the uploaded torrents is changed with the dedicated endpoint.</summary>
    [JsonPropertyName("anonymous_uploaded_torrents")]
    public required long AnonymousUploadedTorrents { get; init; }

    /// <summary>Amount of torrents the user uploaded without being anonymous.</summary>
    [JsonPropertyName("non_anonymous_uploaded_torrents")]
    public required long NonAnonymousUploadedTorrents { get; init; }
}
