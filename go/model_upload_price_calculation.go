package arcadia

type UploadPriceCalculation struct {
	BasePrice       int64 `json:"base_price"`
	Bytes           int64 `json:"bytes"`
	DiscountPercent int32 `json:"discount_percent"`
	FinalPrice      int64 `json:"final_price"`
}
