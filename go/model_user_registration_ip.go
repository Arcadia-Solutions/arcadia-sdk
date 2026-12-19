package arcadia

// UserRegistrationIp The registration ip of a user and its stored check, every check field is `None` when it was not checked.
type UserRegistrationIp struct {
	Asn              *string  `json:"asn,omitempty"`
	City             *string  `json:"city,omitempty"`
	Country          *string  `json:"country,omitempty"`
	CountryCode      *string  `json:"country_code,omitempty"`
	IsHosting        *bool    `json:"is_hosting,omitempty"`
	IsProxy          *bool    `json:"is_proxy,omitempty"`
	IsTor            *bool    `json:"is_tor,omitempty"`
	IsVpn            *bool    `json:"is_vpn,omitempty"`
	Latitude         *float64 `json:"latitude,omitempty"`
	Longitude        *float64 `json:"longitude,omitempty"`
	Organization     *string  `json:"organization,omitempty"`
	Provider         *string  `json:"provider,omitempty"`
	Region           *string  `json:"region,omitempty"`
	RegisteredFromIp string   `json:"registered_from_ip"`
}
