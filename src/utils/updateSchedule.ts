const minute = 60_000
const interval = 360 * minute
const retries = [1, 5, 15, 60]

export function updateSchedule(check: () => void) {
  let timer: number | undefined
  let active = false
  let failures = 0
  let due = 0

  function pause() {
    window.clearTimeout(timer)
  }

  function schedule() {
    pause()
    if (!active || !navigator.onLine) return
    timer = window.setTimeout(check, Math.max(0, due - Date.now()))
  }

  function reconnect() {
    if (failures || due <= Date.now()) due = Date.now() + 5000
    schedule()
  }

  function start() {
    active = true
    if (!due || due <= Date.now()) due = Date.now() + 10_000
    window.addEventListener("online", reconnect)
    window.addEventListener("offline", pause)
    schedule()
    return () => {
      active = false
      pause()
      window.removeEventListener("online", reconnect)
      window.removeEventListener("offline", pause)
    }
  }

  function completed(error?: unknown) {
    let delay = interval
    if (error === "offline" || error === "config") {
      delay = retries[Math.min(failures++, retries.length - 1)] * minute
    } else {
      failures = 0
      if (error === "limited") delay = 60 * minute
    }
    due = Date.now() + delay
    schedule()
  }

  return { start, completed }
}
