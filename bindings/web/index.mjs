import { ready, cutoff, accepting, progress, valid } from './rules.js';

export function deadlineReached(deadlineMs, nowMs) {
  ready();
  return cutoff(deadlineMs, nowMs);
}

export function acceptsSubmissions(status, policy, deadlineMs, nowMs) {
  ready();
  return accepting(JSON.stringify([status, policy, deadlineMs, nowMs]));
}

export function participation(roster, receipts) {
  ready();
  return JSON.parse(progress(JSON.stringify([roster, receipts])));
}

export function validAnswer(field, value) {
  ready();
  return valid(JSON.stringify(field), JSON.stringify(value ?? null));
}
