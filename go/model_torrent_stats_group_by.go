package arcadia

type TorrentStatsGroupBy string

const (
	TorrentStatsGroupByNone                 TorrentStatsGroupBy = "none"
	TorrentStatsGroupByVideoResolution      TorrentStatsGroupBy = "video_resolution"
	TorrentStatsGroupByVideoCodec           TorrentStatsGroupBy = "video_codec"
	TorrentStatsGroupByAudioCodec           TorrentStatsGroupBy = "audio_codec"
	TorrentStatsGroupByAudioChannels        TorrentStatsGroupBy = "audio_channels"
	TorrentStatsGroupByAudioBitrateSampling TorrentStatsGroupBy = "audio_bitrate_sampling"
	TorrentStatsGroupByContainer            TorrentStatsGroupBy = "container"
	TorrentStatsGroupBySource               TorrentStatsGroupBy = "source"
	TorrentStatsGroupByUploadMethod         TorrentStatsGroupBy = "upload_method"
	TorrentStatsGroupByContentType          TorrentStatsGroupBy = "content_type"
	TorrentStatsGroupByCategory             TorrentStatsGroupBy = "category"
	TorrentStatsGroupByPlatform             TorrentStatsGroupBy = "platform"
	TorrentStatsGroupByOriginalLanguage     TorrentStatsGroupBy = "original_language"
	TorrentStatsGroupByCountryFrom          TorrentStatsGroupBy = "country_from"
)
