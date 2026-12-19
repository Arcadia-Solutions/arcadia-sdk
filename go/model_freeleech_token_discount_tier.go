package arcadia

type FreeleechTokenDiscountTier struct {
	DiscountPercent int32 `json:"discount_percent"`
	Threshold       int32 `json:"threshold"`
}
