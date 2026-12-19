package arcadia

type ShopPricing struct {
	FreeleechTokenBasePrice     *int64                       `json:"freeleech_token_base_price,omitempty"`
	FreeleechTokenDiscountTiers []FreeleechTokenDiscountTier `json:"freeleech_token_discount_tiers,omitempty"`
	Promotion                   *PromotionPricing            `json:"promotion,omitempty"`
	UploadBasePricePerGb        *int64                       `json:"upload_base_price_per_gb,omitempty"`
	UploadDiscountTiers         []UploadDiscountTier         `json:"upload_discount_tiers,omitempty"`
}
