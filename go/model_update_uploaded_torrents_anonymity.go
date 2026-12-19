package arcadia

type UpdateUploadedTorrentsAnonymity struct {
	// `true` marks every torrent uploaded by the user as anonymous, `false` marks them all as not anonymous.
	Anonymous bool `json:"anonymous"`
}
