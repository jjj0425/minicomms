export interface Message {
  id: string;
  username: string;
  body: string;
  approved: boolean;
  reasons: string[];
}
