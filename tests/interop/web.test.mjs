import { test } from 'node:test';
import assert from 'node:assert/strict';
import { dispatch, commands } from '../../target/package/commands.mjs';
import { participation, deadlineReached, acceptsSubmissions, validAnswer } from '../../target/package/index.mjs';
import scenarios from './lifecycle.json' with { type: 'json' };
import table from '../../contracts/v1/commands.json' with { type: 'json' };

test('ES module exposes the same command descriptions as native hosts', () => {
  assert.deepEqual(commands(), table);
});

for (const { title, request, effects, expect } of scenarios) {
  test(title, async () => {
    let index = 0;
    const calls = [];
    const ports = Object.fromEntries(['identity', 'records', 'objects', 'clock', 'mail'].map(port =>
      [port, async (method, args) => {
        const step = effects[index++];
        calls.push({ port, method, args });
        if (step.error) throw Object.assign(new Error(), { code: step.error });
        return step.value;
      }]));
    const response = await dispatch(request, ports);
    assert.equal(index, effects.length);
    for (const [i, { port, method, check }] of effects.entries()) {
      assert.partialDeepStrictEqual(calls[i], { port, method, args: check ?? {} });
    }
    assert.partialDeepStrictEqual(response, expect);
  });
}

test('only the most recent complete receipt counts for each person', () => {
  const a = { id: 'a', person: 'one', receivedAtMs: 50, late: false };
  const b = { ...a, id: 'b', late: true };
  const outside = { ...a, id: 'c', person: 'past' };
  for (const rows of [[a, b, b, outside], [outside, b, a]]) {
    assert.deepEqual(participation(['two', 'one', 'three'], rows), {
      counts: { total: 3, submitted: 1, missing: 2, late: 1, records: 3 }, missing: [0, 2],
    });
    assert.deepEqual(participation(null, rows), {
      counts: { total: null, submitted: 2, missing: null, late: 1, records: 3 }, missing: [],
    });
  }
  const quoted = 'speaker"one';
  assert.equal(participation([quoted], [{...a, person: quoted}]).counts.submitted, 1);
  assert.throws(() => participation([], [a, { ...a, late: true }]), /ConflictingRecord/);
  assert.throws(() => participation(['one', 'one'], []), /InvalidRoster/);
});

test('a strict deadline is exclusive and late entry is explicit', () => {
  assert.equal(deadlineReached(null, 100), false);
  for (const at of [99, 100, 101]) {
    assert.equal(deadlineReached(100, at), at >= 100);
    assert.equal(acceptsSubmissions('published', 'strict', 100, at), at < 100);
    assert.equal(acceptsSubmissions('published', 'allow-late', 100, at), true);
    assert.equal(acceptsSubmissions('closed', 'allow-late', 100, at), false);
  }
  const date = { id: 'date', label: 'Date', required: true, kind: { type: 'date' } };
  assert.equal(validAnswer(date, '2028-02-29'), true);
  assert.equal(validAnswer(date, '2026-02-29'), false);
});
