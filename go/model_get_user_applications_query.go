package arcadia

type GetUserApplicationsQuery struct {
	Page     *int64                 `json:"page,omitempty"`
	PageSize *int64                 `json:"page_size,omitempty"`
	Status   *UserApplicationStatus `json:"status,omitempty"`
}
