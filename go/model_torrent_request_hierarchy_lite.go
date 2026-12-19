package arcadia

type TorrentRequestHierarchyLite struct {
	Bounty          TorrentRequestBounty `json:"bounty"`
	CreatedBy       UserLite             `json:"created_by"`
	FilledBy        *UserLite            `json:"filled_by,omitempty"`
	TorrentRequest  TorrentRequest       `json:"torrent_request"`
	UserVotesAmount int32                `json:"user_votes_amount"`
}
