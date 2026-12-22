import { live } from './telemetry.svelte'
import { errorText, toasts } from './toasts.svelte'
import type { AppState, BatteryProfile, ThermalMode } from './types'

/**
 * The option being written, kept outside the controls so it survives switching pages: a cctk write
 * takes ~7 s, so the click is shown at once and the tile pulses until the BIOS answers.
 */
export const pending = $state<{ battery: BatteryProfile | null; thermal: ThermalMode | null }>({
  battery: null,
  thermal: null,
})

/** Writes `value`; a failure falls back to the BIOS value. */
export async function write<K extends 'battery' | 'thermal', V extends NonNullable<(typeof pending)[K]>>(
  kind: K,
  value: V,
  call: (v: V) => Promise<AppState>,
) {
  pending[kind] = value
  try {
    live.app = await call(value)
  } catch (e) {
    toasts.push(errorText(e))
  } finally {
    pending[kind] = null as (typeof pending)[K]
  }
}
