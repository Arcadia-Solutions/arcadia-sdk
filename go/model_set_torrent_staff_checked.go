package arcadia

type SetTorrentStaffChecked struct {
	StaffChecked bool  `json:"staff_checked"`
	TorrentId    int32 `json:"torrent_id"`
}
