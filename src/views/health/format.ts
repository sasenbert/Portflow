import { format, locale, t } from "../../locales"
import type { HealthCheck } from "../../stores/health.svelte"

export const number = new Intl.NumberFormat(locale)
export const date = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "medium" })
export const milliseconds = new Intl.NumberFormat(locale, {
  style: "unit",
  unit: "millisecond",
  unitDisplay: "short",
})
export const seconds = new Intl.NumberFormat(locale, {
  style: "unit",
  unit: "second",
  maximumFractionDigits: 1,
})

export function linkSpeed(bps: number | null) {
  if (bps === null) return t.common.unavailable
  return new Intl.NumberFormat(locale, {
    style: "unit",
    unit: bps >= 1e9 ? "gigabit-per-second" : "megabit-per-second",
    maximumFractionDigits: 2,
  }).format(bps / (bps >= 1e9 ? 1e9 : 1e6))
}

export function winError(code: number | null) {
  return code ? format(t.health.winError, { code: number.format(code) }) : t.common.unavailable
}

export function findings(check: HealthCheck) {
  const { findings: copy } = t.health
  const active = check.adapters?.filter((adapter) => adapter.up)
  const routed = check.defaultRoutes?.filter(
    (route) => !check.adapters || active?.some((adapter) => adapter.index === route.interfaceIndex),
  )
  const adapterErrors = (active ?? []).reduce(
    (total, { delta }) =>
      total +
      (delta
        ? delta.receiveErrors + delta.sendErrors + delta.receiveDiscards + delta.sendDiscards
        : 0),
    0,
  )
  const retransmits = check.tcp.reduce(
    (total, counters) => total + (counters?.retransmittedSegments ?? 0),
    0,
  )
  const tcpFailures = check.tcp.reduce(
    (total, counters) => total + (counters?.failedOpens ?? 0) + (counters?.resets ?? 0),
    0,
  )
  const measured = !!active?.some((adapter) => adapter.delta !== null) && check.tcp.some(Boolean)
  const counters = adapterErrors + retransmits + tcpFailures

  return [
    {
      label: copy.adapters,
      tone: active?.length ? "good" : active ? "attention" : "unknown",
      result: active
        ? format(copy.adapterCount, { count: number.format(active.length) })
        : winError(check.adapterError),
      detail: active?.length ? copy.adaptersUp : copy.adapterHelp,
    },
    {
      label: copy.routes,
      tone: routed?.length
        ? check.adapters
          ? "good"
          : "unknown"
        : routed
          ? "attention"
          : "unknown",
      result: routed
        ? routed.length
          ? format(copy.routeCount, {
              families: [...new Set(routed.map((route) => route.family))]
                .map((family) => `IPv${family}`)
                .join(" / "),
            })
          : copy.noRoute
        : winError(check.routeError),
      detail: routed?.length
        ? check.adapters
          ? copy.routeHelp
          : copy.routeUnverified
        : copy.routeMissing,
    },
    {
      label: copy.counters,
      tone: counters ? "attention" : measured ? "good" : "unknown",
      result: counters ? copy.signals : measured ? copy.noSignals : t.common.unavailable,
      detail: counters
        ? format(copy.signalDetail, {
            adapter: number.format(adapterErrors),
            tcp: number.format(retransmits),
            direct: number.format(tcpFailures),
          })
        : copy.counterHelp,
    },
  ] as const
}
