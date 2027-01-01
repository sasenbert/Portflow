import { project, displayVersion } from "../../src/config/project"
import { files, plan } from "./version"
import { run } from "./terminal"
import { resolveRepo } from "./owner"
import config from "../../src-tauri/github.json"

export async function releasePlan() {
  const repo = await resolveRepo()
  const endpoint = "repos/" + repo + "/releases?per_page=100"
  const pages = await run(["gh", "api", "--paginate", "--slurp", endpoint])
  return { repo, version: plan(JSON.parse(pages)) }
}

export async function preflight(tag: string, repo: string) {
  if (await run(["git", "status", "--porcelain"]))
    throw new Error("Commit your changes first. For a local build use bun run release:local.")
  if ((await run(["git", "branch", "--show-current"])) !== "main")
    throw new Error("Publish from main.")
  const remote = await run(["git", "remote", "get-url", "--push", "origin"])
  if (
    !["https://github.com/" + repo, "git@github.com:" + repo].includes(remote.replace(/\.git$/, ""))
  )
    throw new Error("origin must point to " + repo)
  const access = JSON.parse(await run(["gh", "api", "repos/" + repo]))
  if (access.owner?.id !== config.userId) throw new Error("Unexpected repository owner.")
  if (access.private || !access.permissions?.push)
    throw new Error("A public GitHub repository with write access is required.")
  const head = await run(["git", "rev-parse", "HEAD"])
  const upstream = await run(["git", "ls-remote", "origin", "refs/heads/main"])
  if (!upstream.startsWith(head + "\t"))
    throw new Error("Push main and synchronize it with origin first.")
  if (
    (await run(["git", "tag", "--list", tag])) ||
    (await run(["git", "ls-remote", "origin", "refs/tags/" + tag]))
  )
    throw new Error(tag + " already exists.")
  return { head, repo }
}

export async function publish(
  tag: string,
  { head, repo }: { head: string; repo: string },
  assets: string[],
  committed: () => void,
  status: (s: string) => void,
) {
  if ((await run(["git", "rev-parse", "HEAD"])) !== head)
    throw new Error("HEAD changed while building.")
  if ((await resolveRepo()) !== repo)
    throw new Error("GitHub account changed during the build. Check the origin URL and retry.")
  if (tag !== project.version) {
    await run(["git", "commit", "-m", "Release " + tag, "--only", "--", ...files], status)
  } else if (await run(["git", "status", "--porcelain"])) {
    throw new Error("Working tree changed during the build.")
  }
  committed()
  const commit = await run(["git", "rev-parse", "HEAD"])
  await run(["git", "tag", tag, commit])
  await run(
    ["git", "push", "--atomic", "origin", commit + ":refs/heads/main", "refs/tags/" + tag],
    status,
  )
  await run(
    [
      "gh",
      "release",
      "create",
      tag,
      ...assets,
      "--repo",
      repo,
      "--verify-tag",
      "--title",
      project.name + " " + displayVersion(tag),
      "--generate-notes",
      "--latest",
    ],
    status,
  )
}
