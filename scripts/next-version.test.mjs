import test from 'node:test'
import assert from 'node:assert/strict'
import { nextVersion } from './next-version.js'

test('the release ladder adds one to the last digit', () => {
  assert.equal(nextVersion('1.9.0'), '1.9.1')
  assert.equal(nextVersion('1.0.2'), '1.0.3')
  assert.equal(nextVersion('1.8.0'), '1.8.1')
})

test('the ladder carries at ten', () => {
  assert.equal(nextVersion('1.0.9'), '1.1.0')
  assert.equal(nextVersion('1.9.9'), '2.0.0')
  assert.equal(nextVersion('2.9.9'), '3.0.0')
})

test('the ladder refuses anything that is not three single digits', () => {
  assert.throws(() => nextVersion('1.9.10'))
  assert.throws(() => nextVersion('1.9'))
  assert.throws(() => nextVersion('v1.9.0'))
  assert.throws(() => nextVersion('9.9.9'))
})
