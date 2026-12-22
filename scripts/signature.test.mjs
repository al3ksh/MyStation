import { createHash, generateKeyPairSync, sign } from 'node:crypto'
import { describe, expect, test } from 'vitest'
import { signedBy } from './signature.mjs'

const encode = (comment, payload) =>
  Buffer.from(`untrusted comment: ${comment}\n${payload.toString('base64')}\n`).toString('base64')

/** A key pair and signatures in the format `tauri signer` writes. */
function signer(id = 'KEYID123') {
  const { publicKey, privateKey } = generateKeyPairSync('ed25519')
  const raw = publicKey.export({ format: 'der', type: 'spki' }).subarray(-32)
  return {
    pubkey: encode('minisign public key', Buffer.concat([Buffer.from('Ed' + id), raw])),
    sign: (data) =>
      encode(
        'signature from tauri secret key',
        Buffer.concat([Buffer.from('ED' + id), sign(null, createHash('blake2b512').update(data).digest(), privateKey)]),
      ),
  }
}

describe('signedBy', () => {
  const data = Buffer.from('the installer')
  const ours = signer()

  test('accepts a file signed with the key the app trusts', () => {
    expect(signedBy(ours.pubkey, ours.sign(data), data)).toBe(true)
  })

  test('refuses a signature made with another key', () => {
    expect(signedBy(ours.pubkey, signer('OTHERKEY').sign(data), data)).toBe(false)
    expect(signedBy(ours.pubkey, signer().sign(data), data)).toBe(false)
  })

  test('refuses a signature left over from an earlier build', () => {
    expect(signedBy(ours.pubkey, ours.sign(Buffer.from('an older installer')), data)).toBe(false)
  })
})
