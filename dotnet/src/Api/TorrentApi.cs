namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditTorrent200Response> CreateTorrentAsync(long bonusPointsSnatchCost, string container, int editionGroupId, string extras, string features, string languages, List<string> logs, string releaseName, string subtitleLanguages, FileUpload torrentFile, bool uploadedAsAnonymous, int? audioBitrate = null, AudioBitrateSampling? audioBitrateSampling = null, string? audioChannels = null, AudioCodec? audioCodec = null, string? description = null, int? duration = null, string? extraText = null, string? mediainfo = null, string? releaseGroup = null, string? trumpable = null, string? version = null, VideoCodec? videoCodec = null, VideoResolution? videoResolution = null, int? videoResolutionOtherX = null, int? videoResolutionOtherY = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTorrent200Response>(new("POST", "/api/torrents")
        {
            Form =
            [
                ("bonus_points_snatch_cost", bonusPointsSnatchCost),
                ("container", container),
                ("edition_group_id", editionGroupId),
                ("extras", extras),
                ("features", features),
                ("languages", languages),
                ("logs", logs),
                ("release_name", releaseName),
                ("subtitle_languages", subtitleLanguages),
                ("torrent_file", torrentFile),
                ("uploaded_as_anonymous", uploadedAsAnonymous),
                ("audio_bitrate", audioBitrate),
                ("audio_bitrate_sampling", audioBitrateSampling),
                ("audio_channels", audioChannels),
                ("audio_codec", audioCodec),
                ("description", description),
                ("duration", duration),
                ("extra_text", extraText),
                ("mediainfo", mediainfo),
                ("release_group", releaseGroup),
                ("trumpable", trumpable),
                ("version", version),
                ("video_codec", videoCodec),
                ("video_resolution", videoResolution),
                ("video_resolution_other_x", videoResolutionOtherX),
                ("video_resolution_other_y", videoResolutionOtherY),
            ],
        }, cancellationToken);

    public Task<CreateTorrentReport200Response> CreateTorrentReportAsync(UserCreatedTorrentReport userCreatedTorrentReport, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTorrentReport200Response>(new("POST", "/api/torrents/reports")
        {
            Body = userCreatedTorrentReport,
        }, cancellationToken);

    public Task DeleteTorrentAsync(TorrentToDelete torrentToDelete, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/torrents")
        {
            Body = torrentToDelete,
        }, cancellationToken);

    public Task DeleteTorrentReportAsync(long torrentReportId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/torrents/reports")
        {
            Query =
            [
                ("torrent_report_id", torrentReportId),
            ],
        }, cancellationToken);

    public Task<HttpResponseMessage> DownloadTorrentFileAsync(int id, CancellationToken cancellationToken = default) =>
        SendAsync(new("GET", "/api/torrents")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<EditTorrent200Response> EditTorrentAsync(EditedTorrent editedTorrent, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTorrent200Response>(new("PUT", "/api/torrents")
        {
            Body = editedTorrent,
        }, cancellationToken);

    public Task EditTorrentFactorsAsync(EditTorrentUpDownFactors editTorrentUpDownFactors, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/torrents/up-down-factors")
        {
            Body = editTorrentUpDownFactors,
        }, cancellationToken);

    /// <summary>The title groups whose torrents were snatched the most in the period, cached when they are not filtered by tags</summary>
    public Task<GetTopTitleGroups200Response> GetTopTitleGroupsAsync(TopPeriod period, TagMatchMode tagMatchMode, List<string>? tags = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTopTitleGroups200Response>(new("GET", "/api/torrents/top")
        {
            Query =
            [
                ("period", period),
                ("tag_match_mode", tagMatchMode),
                ("tags[]", tags),
            ],
        }, cancellationToken);

    /// <summary>The title groups whose torrents were snatched the most between the two dates</summary>
    public Task<GetTopTitleGroups200Response> GetTopTitleGroupsOfCustomPeriodAsync(DateOnly from, DateOnly to, TagMatchMode tagMatchMode, List<string>? tags = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTopTitleGroups200Response>(new("GET", "/api/torrents/top/custom-period")
        {
            Query =
            [
                ("from", from),
                ("to", to),
                ("tag_match_mode", tagMatchMode),
                ("tags[]", tags),
            ],
        }, cancellationToken);

    /// <summary>The activities of every user on the torrent</summary>
    public Task<GetTorrentActivities200Response> GetTorrentActivitiesAsync(int torrentId, int page, int pageSize, TorrentActivityOfTorrentOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTorrentActivities200Response>(new("GET", "/api/torrents/activities")
        {
            Query =
            [
                ("torrent_id", torrentId),
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<GetTorrentPeers200Response> GetTorrentPeersAsync(int torrentId, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTorrentPeers200Response>(new("GET", "/api/torrents/peers")
        {
            Query =
            [
                ("torrent_id", torrentId),
            ],
        }, cancellationToken);

    public Task<GetTorrentTitleGroupId200Response> GetTorrentTitleGroupIdAsync(int torrentId, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTorrentTitleGroupId200Response>(new("GET", "/api/torrents/title-group-id")
        {
            Query =
            [
                ("torrent_id", torrentId),
            ],
        }, cancellationToken);

    public Task<GetUploadInformation200Response> GetUploadInformationAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUploadInformation200Response>(new("GET", "/api/torrents/upload-info"), cancellationToken);

    public Task<EditTorrent200Response> MoveTorrentToEditionGroupAsync(MoveTorrentToEditionGroup moveTorrentToEditionGroup, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditTorrent200Response>(new("PUT", "/api/torrents/move-to-edition-group")
        {
            Body = moveTorrentToEditionGroup,
        }, cancellationToken);

    public Task RequestReseedAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/torrents/{id}/reseed-request")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task SetTorrentStaffCheckedAsync(SetTorrentStaffChecked setTorrentStaffChecked, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/torrents/staff-checked")
        {
            Body = setTorrentStaffChecked,
        }, cancellationToken);
}
