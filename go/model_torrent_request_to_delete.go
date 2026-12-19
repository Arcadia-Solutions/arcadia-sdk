package arcadia

type TorrentRequestToDelete struct {
	Id int64 `json:"id"`
	// Optional message sent to the voters, only taken into account when the deletion is done with the delete_torrent_request permission
	Message *string `json:"message,omitempty"`
	// Only taken into account when the deletion is done with the delete_torrent_request permission
	RefundBounty bool `json:"refund_bounty"`
}
