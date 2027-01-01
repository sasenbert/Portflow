import config from "../../src-tauri/github.json"

export function parseOwner(gist: unknown): string {
  const file = (gist as { files?: Record<string, { truncated: boolean; content: string }> })
    ?.files?.["github.json"]
  if (
    !file ||
    file.truncated !== false ||
    typeof file.content !== "string" ||
    file.content.length > 4096
  )
    throw new Error("Missing or incomplete github.json in the public Gist.")
  const login = JSON.parse(file.content)?.username
  if (typeof login !== "string" || login.length > 39 || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/i.test(login))
    throw new Error("Invalid GitHub username in github.json.")
  return login
}

export async function resolveRepo() {
  const { configUrl, repository } = config
  if (
    !/^https:\/\/api\.github\.com\/gists\/[a-f0-9]+$/i.test(configUrl) ||
    !/^[-\w.]+$/.test(repository) ||
    [".", ".."].includes(repository)
  )
    throw new Error("Check src-tauri/github.json.")
  const response = await fetch(configUrl, {
    redirect: "error",
    signal: AbortSignal.timeout(10000),
    headers: { Accept: "application/vnd.github+json", "Cache-Control": "no-cache" },
  })
  if (!response.ok)
    throw new Error("Could not read the public GitHub Gist (HTTP " + response.status + ").")
  return parseOwner(await response.json()) + "/" + repository
}
