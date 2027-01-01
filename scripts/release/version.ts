import { inc, valid } from "semver"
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

export function plan() {
  const originals = files.map((file) => readFileSync(file, "utf8"))
  const versions = originals.map((text, i) => text.match(patterns[i])?.[2])
  const current = versions[0]
  if (!current || !valid(current) || versions.some((v) => v !== current))
    throw new Error("Project versions do not match. Check " + files.join(", "))
  const next = inc(current, "major")!
  const changed = originals.map((text, i) =>
    text.replace(patterns[i], (_, prefix) => prefix + next + '"'),
  )
  return {
    current,
    next,
    apply() {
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
