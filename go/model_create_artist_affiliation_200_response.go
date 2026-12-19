package arcadia

type CreateArtistAffiliation200Response struct {
	Data        []AffiliatedArtistHierarchy `json:"data"`
	SideEffects []SideEffect                `json:"side_effects"`
}
