import { invoke, isTauri } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import { t } from "../locales"
import { readCooldown, saveCooldown } from "../utils/updateCooldown"
import { updateSchedule } from "../utils/updateSchedule"

const cached = readCooldown()
type Status =
  "cached" | "idle" | "checking" | "current" | "available" | "progress" | "installing" | "error"
export const update = $state({
  status: (cached.version ? "cached" : "idle") as Status,
  version: cached.version,
  until: cached.until,
  running: false,
  percent: 0,
  error: "",
})

function fail(reason: unknown) {
  const messages = t.updates.errors
  update.error =
    typeof reason === "string" && Object.hasOwn(messages, reason)
      ? messages[reason as keyof typeof messages]
      : messages.offline
  update.status = "error"
}

const schedule = updateSchedule(
  () => void requestCheck(false),
  () => update.until,
)

export function watchUpdates() {
  if (isTauri()) return schedule.start()
}

export function checkUpdate() {
  return requestCheck(true)
}

async function requestCheck(manual: boolean) {
  if (!isTauri() || ["available", "progress", "installing"].includes(update.status)) return
  if (update.running) return
  const start = Date.now()
  if (start < update.until) return
  if (manual) update.status = "checking"
  update.running = true
  update.until = saveCooldown(start)
  try {
    update.version = (await invoke<string | null>("check_update")) ?? ""
    update.until = saveCooldown(start, update.version)
    update.status = update.version ? "available" : "current"
    schedule.completed()
  } catch (error) {
    if (error === "limited") update.until = saveCooldown(Date.now(), "", true)
    if (update.status === "checking") fail(error)
    else if (update.status === "current" || update.status === "cached") update.status = "idle"
    schedule.completed(error)
  } finally {
    update.running = false
  }
}

export async function installUpdate() {
  if (update.status !== "available") return
  update.percent = 0
  update.status = "progress"
  const listeners: UnlistenFn[] = []
  try {
    listeners.push(await listen<number>("update-progress", (e) => (update.percent = e.payload)))
    listeners.push(await listen("update-installing", () => (update.status = "installing")))
    await invoke("install_update", { version: update.version })
  } catch (error) {
    fail(error)
  } finally {
    listeners.forEach((stop) => stop())
  }
}
