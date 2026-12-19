package arcadia

type AudioBitrateSampling string

const (
	AudioBitrateSampling64            AudioBitrateSampling = "64"
	AudioBitrateSampling128           AudioBitrateSampling = "128"
	AudioBitrateSampling192           AudioBitrateSampling = "192"
	AudioBitrateSampling256           AudioBitrateSampling = "256"
	AudioBitrateSampling320           AudioBitrateSampling = "320"
	AudioBitrateSamplingApsVbr        AudioBitrateSampling = "APS (VBR)"
	AudioBitrateSamplingV2Vbr         AudioBitrateSampling = "V2 (VBR)"
	AudioBitrateSamplingV1Vbr         AudioBitrateSampling = "V1 (VBR)"
	AudioBitrateSamplingApxVbr        AudioBitrateSampling = "APX (VBR)"
	AudioBitrateSamplingV0Vbr         AudioBitrateSampling = "V0 (VBR)"
	AudioBitrateSamplingLossless      AudioBitrateSampling = "Lossless"
	AudioBitrateSampling24bitLossless AudioBitrateSampling = "24bit Lossless"
	AudioBitrateSamplingDsd64         AudioBitrateSampling = "DSD64"
	AudioBitrateSamplingDsd128        AudioBitrateSampling = "DSD128"
	AudioBitrateSamplingDsd256        AudioBitrateSampling = "DSD256"
	AudioBitrateSamplingDsd512        AudioBitrateSampling = "DSD512"
	AudioBitrateSamplingOther         AudioBitrateSampling = "Other"
)
