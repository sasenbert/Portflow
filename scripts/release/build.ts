import { project } from "../../src/config/project"
import { homedir } from "node:os"
import { join } from "node:path"
import { copyFile, mkdir } from "node:fs/promises"
import { run } from "./terminal"

export async function signingEnv() {
  const path =
    process.env.TAURI_SIGNING_PRIVATE_KEY_PATH ??
    join(homedir(), ".tauri", project.id + "-updater.key")
  const key = process.env.TAURI_SIGNING_PRIVATE_KEY ?? path
  if (!process.env.TAURI_SIGNING_PRIVATE_KEY && !(await Bun.file(path).exists()))
    throw new Error(
      "Missing updater key at " + path + ". Use bun run build:setup for an unsigned build.",
    )
  return {
    TAURI_SIGNING_PRIVATE_KEY: key,
    TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? "",
  }
}

export async function build(
  version: string,
  env: Record<string, string>,
  status: (s: string) => void,
) {
  const config = JSON.stringify({ bundle: { createUpdaterArtifacts: true } })
  await run(
    ["bun", "x", "tauri", "build", "--ci", "--bundles", "nsis", "--config", config],
    status,
    env,
  )
  return collectAssets(version, "src-tauri/target/release", "release")
}

export async function collectAssets(version: string, source: string, output: string) {
  const setup = `${source}/bundle/nsis/${project.name}_${version}_x64-setup.exe`
  const app = `${source}/${project.id}.exe`
  const dir = `${output}/${version}`
  const installer = `${dir}/${project.installer}`
  const executable = `${dir}/${project.executable}`
  if (!Bun.file(setup).size || !Bun.file(app).size)
    throw new Error("Missing or empty setup or application executable.")
  if (!(await Bun.file(setup + ".sig").text()).trim())
    throw new Error("The installer signature is missing.")
  await mkdir(dir, { recursive: true })
  await copyFile(setup, installer)
  await copyFile(app, executable)
  await copyFile(setup + ".sig", installer + ".sig")
  return [installer, executable, installer + ".sig"]
}
