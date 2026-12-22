<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import Card from '../../components/Card.svelte'
  import LineChart from '../../components/LineChart.svelte'
  import ModeControls from '../../components/ModeControls.svelte'
  import { api } from '../../lib/api'
  import { num, pct, watts, wh } from '../../lib/format'
  import { HISTORY_MINUTES } from '../../lib/history.svelte'
  import { chargeTargetPct, duration, onBatterySince, timeLeftMin, timeToFullMin } from '../../lib/battery'
  import { live } from '../../lib/telemetry.svelte'
  import { errorText, toasts } from '../../lib/toasts.svelte'
  import type { HealthEntry, HistorySample } from '../../lib/types'

  let { samples }: { samples: HistorySample[] } = $props()

  let health = $state<HealthEntry[]>([])
  onMount(() => {
    api.getHealthLog().then(
      (h) => (health = h),
      (e) => toasts.push(errorText(e)),
    )
  })

  const app = $derived(live.app)
  const battery = $derived(live.telemetry?.battery ?? live.app?.battery ?? null)
  const pctPoints = $derived(samples.map((s) => ({ t: s.tsMs, v: s.batteryPct })))
  const wPoints = $derived(samples.map((s) => ({ t: s.tsMs, v: s.batteryW })))

  // The time since unplugging moves on between state changes.
  let now = $state(Date.now())
  const clock = setInterval(() => (now = Date.now()), 30_000)
  onDestroy(() => clearInterval(clock))
  const stint = $derived(app?.onBatterySince ?? null)

  const timeLeft = $derived(battery?.state === 'discharging' ? timeLeftMin(samples, battery.remainingMwh) : null)
  const targetPct = $derived(app?.charge ? chargeTargetPct(app.charge) : 100)
  const targetMwh = $derived(battery?.fullMwh != null ? (battery.fullMwh * targetPct) / 100 : null)
  const charging = $derived(battery?.state === 'charging' && targetMwh != null && battery.remainingMwh < targetMwh)
  const timeToFull = $derived(charging ? timeToFullMin(samples, battery!.remainingMwh, targetMwh!) : null)

  // Capacity moves by a percent or so a month: drawn on its own range, or the change can't be seen.
  const capacity = $derived(health.map((h) => ({ t: Date.parse(h.date), v: h.fullMwh / 1000 })))
  const capacityWh = $derived(capacity.map((c) => c.v))
</script>

<div class="stack">
  <Card>
    <ModeControls thermal={false} describe disabled={app ? !app.availability.cctk : false} />
  </Card>

  <Card title="Health">
    <dl>
      <div><dt>Factory capacity</dt><dd class="num">{wh(battery?.designMwh)}</dd></div>
      <div><dt>Current capacity</dt><dd class="num">{wh(battery?.fullMwh)}</dd></div>
      <div><dt>Wear</dt><dd class="num">{pct(battery?.wearPct, 1)}</dd></div>
      {#if battery?.cycles != null}
        <div><dt>Cycles</dt><dd class="num">{num(battery.cycles)}</dd></div>
      {/if}
      <div><dt>Voltage</dt><dd class="num">{num(battery?.voltageV, 2, ' V')}</dd></div>
      <div><dt>Power</dt><dd class="num">{watts(battery?.powerW)}</dd></div>
      {#if stint && battery?.percent != null}
        <div><dt>On battery for</dt><dd class="num">{onBatterySince(stint, now, battery.percent)}</dd></div>
      {/if}
      {#if battery?.state === 'discharging'}
        <div><dt>Time left</dt><dd class="num">{timeLeft == null ? 'Estimating…' : duration(timeLeft)}</dd></div>
      {:else if charging}
        <div>
          <dt>Time to {targetPct === 100 ? 'full' : `${targetPct}%`}</dt>
          <dd class="num">{timeToFull == null ? 'Estimating…' : duration(timeToFull)}</dd>
          <span class="vary secondary">may vary</span>
        </div>
      {/if}
    </dl>
  </Card>

  <Card title="Capacity history">
    {#if health.length > 1}
      <div class="history">
        <LineChart
          samples={capacity}
          from={capacity[0].t}
          to={capacity.at(-1)!.t}
          unit=" Wh"
          min={Math.floor(Math.min(...capacityWh)) - 1}
          max={Math.ceil(Math.max(...capacityWh)) + 1}
        />
        <div class="range secondary num">
          <span>{health[0].date}</span>
          <span>{health.at(-1)?.date}</span>
        </div>
      </div>
    {:else}
      <p class="secondary">Recorded once a day — check back tomorrow.</p>
    {/if}
  </Card>

  <Card title="Charge — last {HISTORY_MINUTES} minutes">
    <LineChart samples={pctPoints} minutes={HISTORY_MINUTES} unit="%" min={0} max={100} />
  </Card>

  <Card title="Power — last {HISTORY_MINUTES} minutes">
    <LineChart samples={wPoints} minutes={HISTORY_MINUTES} unit=" W" />
  </Card>
</div>

<style>
  .stack {
    display: grid;
    gap: 12px;
    max-width: 880px;
  }

  dl {
    margin: 0;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px 18px;
  }

  dt {
    font-size: 12px;
    color: var(--text-2);
  }

  .vary {
    font-size: 11px;
  }

  dd {
    margin: 2px 0 0;
    font-size: 18px;
    font-weight: 500;
  }

  .range {
    display: flex;
    justify-content: space-between;
    margin-top: 6px;
    font-size: 11px;
  }

  p {
    margin: 0;
  }
</style>
