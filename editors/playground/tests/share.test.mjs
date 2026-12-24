import test from 'node:test';
import assert from 'node:assert/strict';
import { encodeShare, decodeShare } from '../web/share.js';

test('a circuit survives the trip through a link', () => {
  const c = { code: '# كيوبت ⟩ + / ?\nH [0]\nX [0] [1]\n', seed: 7, shots: 500 };
  const h = encodeShare(c);
  assert.match(h, /^code=[\w-]+$/);
  assert.deepEqual(decodeShare(`#${h}`), c);
});

test('anything else is refused, not thrown', () => {
  for (const h of ['', '#', '#02-bell', '#code=', '#code=%%%', '#code=bm90anNvbg', '#code=bnVsbA']) assert.equal(decodeShare(h), null, h);
  const odd = encodeShare({ code: 'H [0]', seed: 'x', shots: -5 });
  assert.deepEqual(decodeShare(odd), { code: 'H [0]', seed: 1, shots: 1000 });
});
