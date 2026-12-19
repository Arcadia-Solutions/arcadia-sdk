package arcadia

type PromotionPricing struct {
	Cost            int64  `json:"cost"`
	NextClassName   string `json:"next_class_name"`
	RequirementsMet bool   `json:"requirements_met"`
}
