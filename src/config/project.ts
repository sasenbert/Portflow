import { name, productName, author, homepage, projectUrl, version } from "../../package.json"

export const project = {
  id: name,
  name: productName,
  author,
  homepage,
  url: projectUrl,
  releases: projectUrl + "/releases",
  executable: productName + ".exe",
  installer: productName + "-Setup.exe",
  version,
} as const

// Keep prereleases and older patch builds distinguishable in the UI.
export function displayVersion(value: string) {
  return value.replace(/^(\d+)\.0\.0$/, "$1")
}
