import { invoke, isTauri } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import { t } from "../locales"
import { updateSchedule } from "../utils/updateSchedule"

type Status = "idle" | "checking" | "current" | "available" | "progress" | "installing" | "error"
export const update = $state({ status: "idle" as Status, version: "", percent: 0, error: "" })

function fail(reason: unknown) {
  const messages = t.updates.errors
  update.error =
    typeof reason === "string" && Object.hasOwn(messages, reason)
      ? messages[reason as keyof typeof messages]
      : messages.offline
  update.status = "error"
}

const schedule = updateSchedule(() => void requestCheck(false))
let running = false

export function watchUpdates() {
  if (isTauri()) return schedule.start()
}

export function checkUpdate() {
  return requestCheck(true)
}

async function requestCheck(manual: boolean) {
  if (!isTauri() || ["available", "progress", "installing"].includes(update.status)) return
  // A manual check can join an existing background request.
  if (manual) update.status = "checking"
  if (running) return
  running = true
  try {
    update.version = (await invoke<string | null>("check_update")) ?? ""
    update.status = update.version ? "available" : "current"
    schedule.completed()
  } catch (error) {
    if (update.status === "checking") fail(error)
    else if (update.status === "current") update.status = "idle"
    schedule.completed(error)
  } finally {
    running = false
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
