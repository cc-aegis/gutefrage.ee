export type thoughtType = {
  id: number
  user: { id: number; name: string } | null
  content: string
  media_ids: string[]
  downvotes: number
  upvotes: number
  created_at: Date
  title: string
}
