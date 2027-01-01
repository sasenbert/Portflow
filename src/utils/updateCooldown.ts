import gt from "semver/functions/gt"
import valid from "semver/functions/valid"
import { project } from "../config/project"

const key = "portflow.updateCheck"
const minute = 60_000
const limited = 60 * minute

// Only cache a display hint. The native updater must resolve the release before installation.
export function readCooldown(now = Date.now()) {
  try {
    const value = JSON.parse(localStorage.getItem(key) ?? "null")
    const remaining = value?.until - now
    if (
      value?.build === project.version &&
      Number.isSafeInteger(value.until) &&
      remaining > 0 &&
      remaining <= (value.limited === true ? limited : minute)
    ) {
      const version =
        typeof value.version === "string" &&
        valid(value.version) &&
        gt(value.version, project.version)
          ? value.version
          : ""
      return { until: value.until as number, version }
    }
  } catch {
    // A corrupt or inaccessible WebView store must not prevent startup.
  }
  return { until: 0, version: "" }
}

export function saveCooldown(start: number, version = "", rateLimited = false) {
  const until = start + (rateLimited ? limited : minute)
  try {
    localStorage.setItem(
      key,
      JSON.stringify({ build: project.version, until, version, limited: rateLimited }),
    )
  } catch {
    // The in-memory deadline still protects this session.
  }
  return until
}
