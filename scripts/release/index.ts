import { project, displayVersion } from "../../src/config/project"
import { intro, outro, log, cancel } from "@clack/prompts"
import { preflight, publish, releasePlan } from "./github"
import { run, stage } from "./terminal"
import { build, signingEnv } from "./build"

async function main() {
  const args = process.argv.slice(2)
  if (args.some((a) => a !== "--local"))
    throw new Error("Expected bun run release or bun run release:local")
  const local = args.includes("--local")
  intro(project.name)
  const { repo, version } = await stage("Read GitHub releases", releasePlan)
  const tag = version.next
  log.info(repo + " · " + displayVersion(version.next) + " (" + tag + ")")
  if (local) log.info("Local build · No Git or GitHub changes")
  const env = await signingEnv()
  const target = local ? null : await stage("Check GitHub and main", () => preflight(tag, repo))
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
    for (const asset of assets) {
      const bytes = Bun.file(asset).size
      const size = bytes < 1024 ? bytes + " B" : (bytes / 1048576).toFixed(2) + " MiB"
      log.success(asset + "  ·  " + size)
    }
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
    if (committed) log.warn("Inspect the tag and any draft on GitHub before retrying.")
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
