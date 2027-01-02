package arcadia

import (
	"context"
	"net/http"
)

// CreateTorrentParams holds the form fields of CreateTorrent
type CreateTorrentParams struct {
	AudioBitrate          *int32
	AudioBitrateSampling  *AudioBitrateSampling
	AudioChannels         *string
	AudioCodec            *AudioCodec
	BonusPointsSnatchCost int64
	Container             string
	Description           *string
	Duration              *int32
	EditionGroupId        int32
	ExtraText             *string
	Extras                string
	Features              string
	Languages             string
	Logs                  []string // one rip log per disc
	Mediainfo             *string
	ReleaseGroup          *string
	ReleaseName           string
	SubtitleLanguages     string
	TorrentFile           File
	Trumpable             *string
	UploadedAsAnonymous   bool
	Version               *string
	VideoCodec            *VideoCodec
	VideoResolution       *VideoResolution
	VideoResolutionOtherX *int32
	VideoResolutionOtherY *int32
}

// CreateTorrent sends POST /api/torrents
func (c *Client) CreateTorrent(ctx context.Context, params CreateTorrentParams) (*EditTorrent200Response, error) {
	return sendJSON[*EditTorrent200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/torrents",
		form: []param{
			{"audio_bitrate", params.AudioBitrate},
			{"audio_bitrate_sampling", params.AudioBitrateSampling},
			{"audio_channels", params.AudioChannels},
			{"audio_codec", params.AudioCodec},
			{"bonus_points_snatch_cost", params.BonusPointsSnatchCost},
			{"container", params.Container},
			{"description", params.Description},
			{"duration", params.Duration},
			{"edition_group_id", params.EditionGroupId},
			{"extra_text", params.ExtraText},
			{"extras", params.Extras},
			{"features", params.Features},
			{"languages", params.Languages},
			{"logs", params.Logs},
			{"mediainfo", params.Mediainfo},
			{"release_group", params.ReleaseGroup},
			{"release_name", params.ReleaseName},
			{"subtitle_languages", params.SubtitleLanguages},
			{"torrent_file", params.TorrentFile},
			{"trumpable", params.Trumpable},
			{"uploaded_as_anonymous", params.UploadedAsAnonymous},
			{"version", params.Version},
			{"video_codec", params.VideoCodec},
			{"video_resolution", params.VideoResolution},
			{"video_resolution_other_x", params.VideoResolutionOtherX},
			{"video_resolution_other_y", params.VideoResolutionOtherY},
		},
	})
}

// CreateTorrentReport sends POST /api/torrents/reports
func (c *Client) CreateTorrentReport(ctx context.Context, userCreatedTorrentReport UserCreatedTorrentReport) (*CreateTorrentReport200Response, error) {
	return sendJSON[*CreateTorrentReport200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/torrents/reports",
		body:   userCreatedTorrentReport,
	})
}

// DeleteTorrent sends DELETE /api/torrents
func (c *Client) DeleteTorrent(ctx context.Context, torrentToDelete TorrentToDelete) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/torrents",
		body:   torrentToDelete,
	})
}

// DeleteTorrentReportParams holds the query parameters of DeleteTorrentReport
type DeleteTorrentReportParams struct {
	TorrentReportId int64
}

// DeleteTorrentReport sends DELETE /api/torrents/reports
func (c *Client) DeleteTorrentReport(ctx context.Context, params DeleteTorrentReportParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/torrents/reports",
		query: []param{
			{"torrent_report_id", params.TorrentReportId},
		},
	})
}

// DownloadTorrentFileParams holds the query parameters of DownloadTorrentFile
type DownloadTorrentFileParams struct {
	Id int32
}

// DownloadTorrentFile sends GET /api/torrents
func (c *Client) DownloadTorrentFile(ctx context.Context, params DownloadTorrentFileParams) (*http.Response, error) {
	return c.send(ctx, request{
		method: http.MethodGet,
		path:   "/api/torrents",
		query: []param{
			{"id", params.Id},
		},
	})
}

// EditTorrent sends PUT /api/torrents
func (c *Client) EditTorrent(ctx context.Context, editedTorrent EditedTorrent) (*EditTorrent200Response, error) {
	return sendJSON[*EditTorrent200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/torrents",
		body:   editedTorrent,
	})
}

// EditTorrentFactors sends PUT /api/torrents/up-down-factors
func (c *Client) EditTorrentFactors(ctx context.Context, editTorrentUpDownFactors EditTorrentUpDownFactors) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/torrents/up-down-factors",
		body:   editTorrentUpDownFactors,
	})
}

// GetTopTitleGroupsParams holds the query parameters of GetTopTitleGroups
type GetTopTitleGroupsParams struct {
	Period       TopPeriod
	Tags         []string // the tags of the title groups whose snatches are counted. Absent when they are not filtered by tags, as an empty list can't be written in a url
	TagMatchMode TagMatchMode
}

// GetTopTitleGroups The title groups whose torrents were snatched the most in the period, cached when they are not filtered by tags
func (c *Client) GetTopTitleGroups(ctx context.Context, params GetTopTitleGroupsParams) (*GetTopTitleGroups200Response, error) {
	return sendJSON[*GetTopTitleGroups200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/torrents/top",
		query: []param{
			{"period", params.Period},
			{"tags[]", params.Tags},
			{"tag_match_mode", params.TagMatchMode},
		},
	})
}

// GetTopTitleGroupsOfCustomPeriodParams holds the query parameters of GetTopTitleGroupsOfCustomPeriod
type GetTopTitleGroupsOfCustomPeriodParams struct {
	From         string   // in UTC
	To           string   // in UTC, this day is part of the period
	Tags         []string // the tags of the title groups whose snatches are counted. Absent when they are not filtered by tags, as an empty list can't be written in a url
	TagMatchMode TagMatchMode
}

// GetTopTitleGroupsOfCustomPeriod The title groups whose torrents were snatched the most between the two dates
func (c *Client) GetTopTitleGroupsOfCustomPeriod(ctx context.Context, params GetTopTitleGroupsOfCustomPeriodParams) (*GetTopTitleGroups200Response, error) {
	return sendJSON[*GetTopTitleGroups200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/torrents/top/custom-period",
		query: []param{
			{"from", params.From},
			{"to", params.To},
			{"tags[]", params.Tags},
			{"tag_match_mode", params.TagMatchMode},
		},
	})
}

// GetTorrentActivitiesParams holds the query parameters of GetTorrentActivities
type GetTorrentActivitiesParams struct {
	TorrentId        int32
	Page             int32
	PageSize         int32
	OrderByColumn    TorrentActivityOfTorrentOrderByColumn
	OrderByDirection OrderByDirection
}

// GetTorrentActivities The activities of every user on the torrent
func (c *Client) GetTorrentActivities(ctx context.Context, params GetTorrentActivitiesParams) (*GetTorrentActivities200Response, error) {
	return sendJSON[*GetTorrentActivities200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/torrents/activities",
		query: []param{
			{"torrent_id", params.TorrentId},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// GetTorrentPeersParams holds the query parameters of GetTorrentPeers
type GetTorrentPeersParams struct {
	TorrentId int32
}

// GetTorrentPeers sends GET /api/torrents/peers
func (c *Client) GetTorrentPeers(ctx context.Context, params GetTorrentPeersParams) (*GetTorrentPeers200Response, error) {
	return sendJSON[*GetTorrentPeers200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/torrents/peers",
		query: []param{
			{"torrent_id", params.TorrentId},
		},
	})
}

// GetTorrentTitleGroupIdParams holds the query parameters of GetTorrentTitleGroupId
type GetTorrentTitleGroupIdParams struct {
	TorrentId int32
}

// GetTorrentTitleGroupId sends GET /api/torrents/title-group-id
func (c *Client) GetTorrentTitleGroupId(ctx context.Context, params GetTorrentTitleGroupIdParams) (*GetTorrentTitleGroupId200Response, error) {
	return sendJSON[*GetTorrentTitleGroupId200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/torrents/title-group-id",
		query: []param{
			{"torrent_id", params.TorrentId},
		},
	})
}

// GetUploadInformation sends GET /api/torrents/upload-info
func (c *Client) GetUploadInformation(ctx context.Context) (*GetUploadInformation200Response, error) {
	return sendJSON[*GetUploadInformation200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/torrents/upload-info",
	})
}

// MoveTorrentToEditionGroup sends PUT /api/torrents/move-to-edition-group
func (c *Client) MoveTorrentToEditionGroup(ctx context.Context, moveTorrentToEditionGroup MoveTorrentToEditionGroup) (*EditTorrent200Response, error) {
	return sendJSON[*EditTorrent200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/torrents/move-to-edition-group",
		body:   moveTorrentToEditionGroup,
	})
}

// RequestReseed sends POST /api/torrents/{id}/reseed-request
func (c *Client) RequestReseed(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPost,
		path:       "/api/torrents/{id}/reseed-request",
		pathParams: []param{{"id", id}},
	})
}

// SetTorrentStaffChecked sends PUT /api/torrents/staff-checked
func (c *Client) SetTorrentStaffChecked(ctx context.Context, setTorrentStaffChecked SetTorrentStaffChecked) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/torrents/staff-checked",
		body:   setTorrentStaffChecked,
	})
}
