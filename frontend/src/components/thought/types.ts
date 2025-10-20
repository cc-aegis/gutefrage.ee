export type thoughtType = {
  id: number
  user: { id: number; name: string } | null
  content: string
  media_ids: string[]
  downvotes: number
  upvotes: number
  vote_state: 'upvote' | 'downvote' | null
  created_at: Date
  is_private: boolean
  owned: boolean
  title: string
}
