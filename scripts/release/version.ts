import { gt, inc, prerelease, valid } from "semver"
import { readFileSync, writeFileSync } from "node:fs"
export const files = [
  "package.json",
  "src-tauri/tauri.conf.json",
  "src-tauri/Cargo.toml",
  "src-tauri/Cargo.lock",
]
const patterns = [
  /("version"\s*:\s*")([^"]+)"/,
  /("version"\s*:\s*")([^"]+)"/,
  /^((?:version)\s*=\s*")([^"]+)"/m,
  /(name = "portflow"\r?\nversion = ")([^"]+)"/,
]

export function nextVersion(pages: unknown): string {
  if (!Array.isArray(pages) || !pages.length || !pages.every(Array.isArray))
    throw new Error("Invalid GitHub release list.")
  let latest: string | undefined
  for (const release of pages.flat()) {
    if (typeof release?.draft !== "boolean" || typeof release.prerelease !== "boolean")
      throw new Error("Invalid GitHub release metadata.")
    if (release.draft || release.prerelease) continue
    const version = valid(release.tag_name)
    if (!version) throw new Error("Unexpected release tag: " + release.tag_name)
    if (!prerelease(version) && (!latest || gt(version, latest))) latest = version
  }
  return latest ? inc(latest, "major")! : "1.0.0"
}

export function plan(pages: unknown) {
  const originals = files.map((file) => readFileSync(file, "utf8"))
  const versions = originals.map((text, i) => text.match(patterns[i])?.[2])
  const current = versions[0]
  if (!current || !valid(current) || versions.some((v) => v !== current))
    throw new Error("Project versions do not match. Check " + files.join(", "))
  const next = nextVersion(pages)
  if (gt(current, next)) throw new Error("Local version is ahead of the planned release.")
  const changed = originals.map((text, i) =>
    text.replace(patterns[i], (_, prefix) => prefix + next + '"'),
  )
  return {
    current,
    next,
    apply() {
      if (current === next) return
      files.forEach((file, i) => writeFileSync(file, changed[i]))
    },
    restore() {
      files.forEach((file, i) => {
        const content = readFileSync(file, "utf8")
        if (content === originals[i]) return
        if (content === changed[i]) writeFileSync(file, originals[i])
        else if (content.match(patterns[i])?.[2] === next)
          writeFileSync(
            file,
            content.replace(patterns[i], (_, prefix) => prefix + current + '"'),
          )
      })
    },
  }
}
