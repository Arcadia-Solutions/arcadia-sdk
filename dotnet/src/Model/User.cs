namespace Arcadia.ApiClient;

public sealed record User
{
    [JsonPropertyName("artist_comments")]
    public required long ArtistComments { get; init; }

    [JsonPropertyName("average_seeding_time")]
    public required long AverageSeedingTime { get; init; }

    [JsonPropertyName("banned")]
    public required bool Banned { get; init; }

    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("class_locked")]
    public required bool ClassLocked { get; init; }

    [JsonPropertyName("class_name")]
    public required string ClassName { get; init; }

    [JsonPropertyName("collages_started")]
    public required long CollagesStarted { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("css_sheet_name")]
    public required string CssSheetName { get; init; }

    [JsonPropertyName("current_streak")]
    public required int CurrentStreak { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("downloaded")]
    public required long Downloaded { get; init; }

    [JsonPropertyName("edition_groups")]
    public required int EditionGroups { get; init; }

    [JsonPropertyName("email")]
    public required string Email { get; init; }

    [JsonPropertyName("email_confirmed")]
    public required bool EmailConfirmed { get; init; }

    [JsonPropertyName("forum_posts")]
    public required int ForumPosts { get; init; }

    [JsonPropertyName("forum_threads")]
    public required int ForumThreads { get; init; }

    [JsonPropertyName("freeleech_tokens")]
    public required int FreeleechTokens { get; init; }

    [JsonPropertyName("highest_streak")]
    public required int HighestStreak { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("invitations")]
    public required int Invitations { get; init; }

    [JsonPropertyName("invited")]
    public required long Invited { get; init; }

    [JsonPropertyName("irc_site_embed_enabled")]
    public required bool IrcSiteEmbedEnabled { get; init; }

    [JsonPropertyName("last_seen")]
    public required DateTimeOffset LastSeen { get; init; }

    [JsonPropertyName("leeching")]
    public required int Leeching { get; init; }

    [JsonPropertyName("passkey")]
    public required string Passkey { get; init; }

    [JsonPropertyName("permissions")]
    public required List<UserPermission> Permissions { get; init; }

    [JsonPropertyName("real_downloaded")]
    public required long RealDownloaded { get; init; }

    [JsonPropertyName("real_uploaded")]
    public required long RealUploaded { get; init; }

    [JsonPropertyName("registered_from_ip")]
    public required string RegisteredFromIp { get; init; }

    [JsonPropertyName("request_comments")]
    public required int RequestComments { get; init; }

    [JsonPropertyName("requests_filled")]
    public required long RequestsFilled { get; init; }

    [JsonPropertyName("requests_voted")]
    public required long RequestsVoted { get; init; }

    [JsonPropertyName("seeding")]
    public required int Seeding { get; init; }

    [JsonPropertyName("seeding_size")]
    public required long SeedingSize { get; init; }

    [JsonPropertyName("show_slug_icons")]
    public required bool ShowSlugIcons { get; init; }

    [JsonPropertyName("show_upload_method")]
    public required bool ShowUploadMethod { get; init; }

    [JsonPropertyName("snatched")]
    public required int Snatched { get; init; }

    [JsonPropertyName("title_group_comments")]
    public required int TitleGroupComments { get; init; }

    [JsonPropertyName("title_group_ratings")]
    public required int TitleGroupRatings { get; init; }

    [JsonPropertyName("title_groups")]
    public required int TitleGroups { get; init; }

    [JsonPropertyName("torrents")]
    public required int Torrents { get; init; }

    [JsonPropertyName("two_factor_authentication_enabled")]
    public required bool TwoFactorAuthenticationEnabled { get; init; }

    [JsonPropertyName("uploaded")]
    public required long Uploaded { get; init; }

    [JsonPropertyName("username")]
    public required string Username { get; init; }

    [JsonPropertyName("warned")]
    public required bool Warned { get; init; }

    [JsonPropertyName("avatar")]
    public string? Avatar { get; init; }

    [JsonPropertyName("custom_title")]
    public string? CustomTitle { get; init; }

    [JsonPropertyName("irc_password")]
    public string? IrcPassword { get; init; }

    [JsonPropertyName("max_snatches_per_day")]
    public int? MaxSnatchesPerDay { get; init; }
}
