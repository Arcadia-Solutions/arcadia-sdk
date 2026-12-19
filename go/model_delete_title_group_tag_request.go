package arcadia

type DeleteTitleGroupTagRequest struct {
	DeletionReason string `json:"deletion_reason"`
	Id             int32  `json:"id"`
}
