package arcadia

// APIKeyScope The groups of endpoints an API key can be allowed to reach.
type APIKeyScope string

const (
	APIKeyScopeUser     APIKeyScope = "user"
	APIKeyScopeTorrents APIKeyScope = "torrents"
	APIKeyScopeRequests APIKeyScope = "requests"
	APIKeyScopeForum    APIKeyScope = "forum"
	APIKeyScopeWiki     APIKeyScope = "wiki"
)
