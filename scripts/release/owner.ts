import config from "../../src-tauri/github.json"

export function parseOwner(account: unknown): string {
  const user = account as { id?: unknown; login?: unknown } | null
  if (user?.id !== config.userId) throw new Error("Unexpected GitHub account ID.")
  const { login } = user
  if (typeof login !== "string" || login.length > 39 || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/i.test(login))
    throw new Error("Invalid username returned by GitHub.")
  return login
}

export async function resolveRepo() {
  const { userId, repository } = config
  if (
    !Number.isSafeInteger(userId) ||
    userId <= 0 ||
    !/^[-\w.]+$/.test(repository) ||
    [".", ".."].includes(repository)
  )
    throw new Error("Check src-tauri/github.json.")
  const response = await fetch(`https://api.github.com/user/${userId}`, {
    redirect: "error",
    signal: AbortSignal.timeout(10000),
    headers: { Accept: "application/vnd.github+json", "Cache-Control": "no-cache" },
  })
  if (!response.ok)
    throw new Error(`Could not resolve GitHub user ${userId} (HTTP ${response.status}).`)
  return parseOwner(await response.json()) + "/" + repository
}
