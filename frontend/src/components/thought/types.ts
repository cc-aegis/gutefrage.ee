export type thoughtType = {
  id: number,
  nickname: null | string,
  content: string,
  media_ids: string[];
  downvotes: number,
  upvotes: number,
  created_at: Date,
  title: string,
}