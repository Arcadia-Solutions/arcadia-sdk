package arcadia

type SearchDonationsResponse struct {
	Page              int32                  `json:"page"`
	PageSize          int32                  `json:"page_size"`
	Results           []DonationSearchResult `json:"results"`
	TotalAmount       float64                `json:"total_amount"`
	TotalItems        int64                  `json:"total_items"`
	UniqueDonorsCount int64                  `json:"unique_donors_count"`
}
