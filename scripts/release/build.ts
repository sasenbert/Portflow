import { project } from "../../src/config/project"
import { homedir } from "node:os"
import { join } from "node:path"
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
  const source =
    "src-tauri/target/release/bundle/nsis/" + project.name + "_" + version + "_x64-setup.exe"
  const target = "release/v" + version + "/" + project.installer
  const signature = await Bun.file(source + ".sig").text()
  if (!signature.trim()) throw new Error("The installer signature is missing.")
  await Bun.write(target, Bun.file(source))
  await Bun.write(target + ".sig", signature)
  return [target, target + ".sig"]
}
