import { relaunch } from '@tauri-apps/plugin-process'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { errorText } from './toasts.svelte'

const CHECK_TIMEOUT_MS = 30_000
/** The whole download; the installer is a few MB. */
const INSTALL_TIMEOUT_MS = 10 * 60_000

export type UpdateStatus =
  | { kind: 'idle' }
  | { kind: 'checking' }
  | { kind: 'current' }
  | { kind: 'available'; update: Update }
  | { kind: 'installing' }
  | { kind: 'failed'; message: string }

/** Outlives the Settings page, so leaving it can't start a second install. */
class UpdateStore {
  status = $state.raw<UpdateStatus>({ kind: 'idle' })

  async check() {
    const found = await this.#find()
    if (found) this.status = { kind: 'available', update: found }
  }

  /** The background check only knows the version: fetch the update itself, then install. */
  async installFound() {
    const found = await this.#find()
    if (found) await this.install(found)
  }

  async install(found: Update) {
    this.status = { kind: 'installing' }
    try {
      await found.downloadAndInstall(undefined, { timeout: INSTALL_TIMEOUT_MS })
      await relaunch()
    } catch (e) {
      this.status = { kind: 'failed', message: `Couldn't install the update: ${errorText(e)}` }
    }
  }

  /** An old answer says nothing about now. */
  forgetAnswer() {
    if (this.status.kind === 'current' || this.status.kind === 'failed') this.status = { kind: 'idle' }
  }

  async #find(): Promise<Update | null> {
    this.status = { kind: 'checking' }
    try {
      const found = await check({ timeout: CHECK_TIMEOUT_MS })
      if (!found) this.status = { kind: 'current' }
      return found
    } catch (e) {
      this.status = { kind: 'failed', message: `Couldn't check for updates: ${errorText(e)}` }
      return null
    }
  }
}

export const updates = new UpdateStore()
