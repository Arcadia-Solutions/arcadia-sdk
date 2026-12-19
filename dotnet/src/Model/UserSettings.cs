namespace Arcadia.ApiClient;

public sealed record UserSettings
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
}
