import { invoke, isTauri } from "@tauri-apps/api/core"
import { t } from "../locales"

type Status = { elevated: boolean; always: boolean }
export const access = $state({
  status: null as Status | null,
  busy: false,
  error: "",
})
export async function readAccess() {
  if (!isTauri()) return
  try {
    access.status = await invoke<Status>("status")
  } catch {
    access.status = null
  }
}
export async function toggleAdmin() {
  if (access.busy || !access.status) return
  const enabled = !access.status.always
  access.busy = true
  access.error = ""
  try {
    await invoke("set_admin_start", { enabled })
    access.status.always = enabled
  } catch {
    access.error = t.access.saveError
  } finally {
    access.busy = false
  }
}
export async function restartAdmin() {
  if (access.busy || access.status?.elevated !== false) return
  access.busy = true
  access.error = ""
  try {
    await invoke("restart_admin")
  } catch {
    access.busy = false
    access.error = t.access.denied
  }
}
