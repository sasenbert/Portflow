import { project, displayVersion } from "../../src/config/project"
import { intro, outro, log, cancel } from "@clack/prompts"
import { plan } from "./version"
import { preflight, publish } from "./github"
import { run, stage } from "./terminal"
import { build, signingEnv } from "./build"

async function main() {
  const args = process.argv.slice(2)
  if (args.some((a) => a !== "--local"))
    throw new Error("Expected bun run release or bun run release:local")
  const local = args.includes("--local")
  const version = plan()
  const tag = "v" + version.next
  intro(
    project.name + "   " + displayVersion(version.current) + "  →  " + displayVersion(version.next),
  )
  if (local) log.info("Local build · No Git or GitHub changes")
  const env = await signingEnv()
  const target = local ? null : await stage("Check GitHub and main", () => preflight(tag))
  if (target) log.info("GitHub · " + target.repo)
  let committed = false
  const restore = () => {
    if (!committed) version.restore()
  }
  process.once("exit", restore)
  try {
    version.apply()
    await stage("Check types, Rust and tests", (status) => run(["bun", "run", "check"], status))
    const assets = await stage("Build and sign Windows x64", (status) =>
      build(version.next, env, status),
    )
    await stage("Verify installer signature and version", (status) =>
      run(
        [
          "cargo",
          "test",
          "--release",
          "--manifest-path",
          "src-tauri/Cargo.toml",
          "verify_release_asset",
          "--",
          "--ignored",
        ],
        status,
        { PORTFLOW_VERIFY_VERSION: version.next },
      ),
    )
    log.success(assets[0] + "  ·  " + (Bun.file(assets[0]).size / 1048576).toFixed(2) + " MiB")
    if (target)
      await stage("Publish " + tag, (status) =>
        publish(
          tag,
          target,
          assets,
          () => {
            committed = true
          },
          status,
        ),
      )
  } catch (e) {
    if (committed)
      log.warn("Version committed. Inspect the tag and any draft on GitHub before retrying.")
    throw e
  } finally {
    restore()
    process.off("exit", restore)
  }
  outro(
    local ? "Local build complete · Project version restored" : project.releases + "/tag/" + tag,
  )
}
main().catch((e) => {
  cancel(e.message)
  process.exitCode = 1
})
