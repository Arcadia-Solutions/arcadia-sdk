package arcadia

// IpCheckResult What a provider tells about an ip address. Each field is `None` when the provider does not report it.
type IpCheckResult struct {
	// e.g. `AS15169`
	Asn     *string `json:"asn,omitempty"`
	City    *string `json:"city,omitempty"`
	Country *string `json:"country,omitempty"`
	// ISO 3166-1 alpha-2
	CountryCode *string `json:"country_code,omitempty"`
	// The address belongs to a datacenter or a hosting company.
	IsHosting    *bool    `json:"is_hosting,omitempty"`
	IsProxy      *bool    `json:"is_proxy,omitempty"`
	IsTor        *bool    `json:"is_tor,omitempty"`
	IsVpn        *bool    `json:"is_vpn,omitempty"`
	Latitude     *float64 `json:"latitude,omitempty"`
	Longitude    *float64 `json:"longitude,omitempty"`
	Organization *string  `json:"organization,omitempty"`
	Region       *string  `json:"region,omitempty"`
}
