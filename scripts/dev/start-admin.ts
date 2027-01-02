import { fileURLToPath } from "node:url"

if (process.platform !== "win32") throw new Error("start:admin requires Windows.")

// Start-Process takes a Windows command line, so preserve any forwarded argument boundaries.
const args = ["run", "start", ...process.argv.slice(2)]
  .map((arg) => '"' + arg.replace(/(\\*)"/g, '$1$1\\"').replace(/\\+$/, "$&$&") + '"')
  .join(" ")

const launch = String.raw`
$ErrorActionPreference = 'Stop'
$principal = [Security.Principal.WindowsPrincipal]::new(
    [Security.Principal.WindowsIdentity]::GetCurrent()
)
$options = @{
    FilePath = $env:PORTFLOW_DEV_BUN
    ArgumentList = $env:PORTFLOW_DEV_ARGS
    WorkingDirectory = $env:PORTFLOW_DEV_ROOT
    PassThru = $true
    Wait = $true
}
if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    $options.NoNewWindow = $true
} else {
    $options.Verb = 'RunAs'
    $options.WindowStyle = 'Normal'
}
$child = Start-Process @options
if ($null -eq $child.ExitCode) { throw 'Could not read the Portflow dev process exit code.' }
exit $child.ExitCode
`

const child = Bun.spawn(["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", launch], {
  stdin: "inherit",
  stdout: "inherit",
  stderr: "inherit",
  env: {
    ...process.env,
    PORTFLOW_DEV_BUN: process.execPath,
    PORTFLOW_DEV_ARGS: args,
    PORTFLOW_DEV_ROOT: fileURLToPath(new URL("../../", import.meta.url)),
  },
})
process.exitCode = await child.exited
