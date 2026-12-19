package arcadia

type VideoResolution string

const (
	VideoResolutionNtsc  VideoResolution = "NTSC"
	VideoResolutionPal   VideoResolution = "PAL"
	VideoResolutionOther VideoResolution = "Other"
	VideoResolution360p  VideoResolution = "360p"
	VideoResolution480p  VideoResolution = "480p"
	VideoResolution480i  VideoResolution = "480i"
	VideoResolution576i  VideoResolution = "576i"
	VideoResolution576p  VideoResolution = "576p"
	VideoResolution720p  VideoResolution = "720p"
	VideoResolution1080p VideoResolution = "1080p"
	VideoResolution1080i VideoResolution = "1080i"
	VideoResolution1440p VideoResolution = "1440p"
	VideoResolution2160p VideoResolution = "2160p"
	VideoResolution4320p VideoResolution = "4320p"
)
