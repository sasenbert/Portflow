import { lstat, mkdir, mkdtemp, readdir, rename, rm } from "node:fs/promises"
import { join, resolve } from "node:path"

function vite(args: string[]) {
  return Bun.spawn(["bun", "x", "--no-install", "vite", "build", ...args], {
    stdin: "inherit",
    stdout: "inherit",
    stderr: "inherit",
  }).exited
}

async function sameContents(current: string, staged: string): Promise<boolean> {
  const [before, after] = await Promise.all(
    [current, staged].map((path) => readdir(path, { withFileTypes: true })),
  )
  if (before.length !== after.length) return false
  const byName = new Map(before.map((entry) => [entry.name, entry]))

  for (const entry of after) {
    const existing = byName.get(entry.name)
    if (!existing) return false
    const oldPath = join(current, entry.name)
    const newPath = join(staged, entry.name)
    if (existing.isDirectory() && entry.isDirectory()) {
      if (!(await sameContents(oldPath, newPath))) return false
    } else if (existing.isFile() && entry.isFile()) {
      const oldFile = Bun.file(oldPath)
      const newFile = Bun.file(newPath)
      if (oldFile.size !== newFile.size) return false
      const [oldBytes, newBytes] = await Promise.all([oldFile.arrayBuffer(), newFile.arrayBuffer()])
      if (!Buffer.from(oldBytes).equals(Buffer.from(newBytes))) return false
    } else {
      return false
    }
  }
  return true
}

async function buildFrontend() {
  const out = resolve("dist")
  const cache = resolve("src-tauri/target")
  await mkdir(cache, { recursive: true })
  const work = await mkdtemp(join(cache, "frontend-"))
  const staged = join(work, "dist")
  const backup = join(work, "previous")
  let recoverableBackup = false

  try {
    const code = await vite(["--outDir", staged])
    if (code !== 0) return code
    const previous = await lstat(out).catch((error: NodeJS.ErrnoException) => {
      if (error.code === "ENOENT") return undefined
      throw error
    })
    if (previous && !previous.isDirectory()) throw new Error(`Expected a directory at ${out}`)
    if (previous && (await sameContents(out, staged))) {
      console.log("Frontend output is unchanged. Reusing dist.")
      return 0
    }

    // Keep the old bundle recoverable until Vite's complete new output is in place.
    if (previous) {
      await rename(out, backup)
      recoverableBackup = true
    }
    try {
      await rename(staged, out)
    } catch (error) {
      if (recoverableBackup) {
        await rename(backup, out).catch((cause) => {
          throw new Error(`Could not restore the previous frontend bundle at ${backup}`, { cause })
        })
        recoverableBackup = false
      }
      throw error
    }
    recoverableBackup = false
    console.log("Frontend output is ready in dist.")
    return 0
  } finally {
    if (!recoverableBackup) await rm(work, { recursive: true, force: true })
  }
}

const args = process.argv.slice(2)
process.exitCode = await (args.length ? vite(args) : buildFrontend())
