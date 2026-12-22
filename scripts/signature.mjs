// Checks an installer's signature the way the in-app updater does, before it is published.
import { createHash, createPublicKey, verify } from 'node:crypto'

/** The bytes of a minisign key or signature: 2 for the algorithm, 8 for the key id, then the rest. */
const payload = (encoded) => Buffer.from(Buffer.from(encoded, 'base64').toString('utf8').split('\n')[1], 'base64')

/** What a DER public key starts with for Ed25519; the 32 raw bytes follow. */
const ED25519_SPKI = Buffer.from('302a300506032b6570032100', 'hex')

/** Whether `signature` is over `data` and made with the key pair of `pubkey` (both as Tauri writes them). */
export function signedBy(pubkey, signature, data) {
  const key = payload(pubkey)
  const sig = payload(signature)
  if (!key.subarray(2, 10).equals(sig.subarray(2, 10))) return false
  const publicKey = createPublicKey({ key: Buffer.concat([ED25519_SPKI, key.subarray(10)]), format: 'der', type: 'spki' })
  return verify(null, createHash('blake2b512').update(data).digest(), publicKey, sig.subarray(10, 74))
}
