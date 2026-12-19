package arcadia

type DonationOrderBy string

const (
	DonationOrderByDonatedAt DonationOrderBy = "donated_at"
	DonationOrderByCreatedAt DonationOrderBy = "created_at"
	DonationOrderByAmount    DonationOrderBy = "amount"
)
