package arcadia

type Features string

const (
	FeaturesHdr        Features = "HDR"
	FeaturesHdr10      Features = "HDR 10"
	FeaturesHdr102     Features = "HDR 10+"
	FeaturesDv         Features = "DV"
	FeaturesCommentary Features = "Commentary"
	FeaturesRemux      Features = "Remux"
	Features3D         Features = "3D"
	FeaturesOcr        Features = "OCR"
	FeaturesCue        Features = "Cue"
)
