package arcadia

type PeerStatus string

const (
	PeerStatusSeeding  PeerStatus = "seeding"
	PeerStatusLeeching PeerStatus = "leeching"
	PeerStatusSnatched PeerStatus = "snatched"
	PeerStatusGrabbed  PeerStatus = "grabbed"
)
