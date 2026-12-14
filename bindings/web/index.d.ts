export type Status = 'draft' | 'published' | 'closed';
export type Policy = 'strict' | 'allow-late' | 'closed';
export type FieldKind =
  | { type: 'text' | 'textarea'; maxLength: number }
  | { type: 'number'; min?: number; max?: number }
  | { type: 'select' | 'checkbox'; options: string[] }
  | { type: 'date' }
  | { type: 'file'; maxFiles: number; maxFileBytes: number };
export interface Field { id: string; label: string; required: boolean; kind: FieldKind }
export interface Receipt { id: string; person: string; receivedAtMs: number; late: boolean }
export interface Counts { total: number | null; submitted: number; missing: number | null; late: number; records: number }
export function deadlineReached(deadlineMs: number | null, nowMs: number): boolean;
export function acceptsSubmissions(status: Status, policy: Policy, deadlineMs: number | null, nowMs: number): boolean;
export function participation(roster: readonly string[] | null, receipts: readonly Receipt[]): {counts: Counts; missing: number[]};
export function validAnswer(field: Field, value: unknown): boolean;
