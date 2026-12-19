package arcadia

import "time"

type ForumPollHierarchy struct {
	BlankVotesAmount *int64                  `json:"blank_votes_amount,omitempty"`
	CreatedAt        time.Time               `json:"created_at"`
	CreatedById      int32                   `json:"created_by_id"`
	HasVoted         bool                    `json:"has_voted"`
	Id               int64                   `json:"id"`
	Options          []ForumPollOptionResult `json:"options"`
	Question         string                  `json:"question"`
}
