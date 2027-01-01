import { spinner, log } from "@clack/prompts"
import { stripVTControlCharacters } from "node:util"

export async function stage<T>(
  title: string,
  work: (status: (line: string) => void) => Promise<T>,
) {
  const started = performance.now()
  if (!process.stdout.isTTY) {
    console.log(">> " + title)
    const result = await work(() => {})
    console.log("OK " + title + " · " + ((performance.now() - started) / 1000).toFixed(1) + "s")
    return result
  }
  const spin = spinner()
  spin.start(title)
  let last = 0
  try {
    const result = await work((line) => {
      const now = performance.now()
      if (now - last < 150) return
      last = now
      const width = Math.max(24, (process.stdout.columns ?? 100) - title.length - 12)
      spin.message(title + " · " + line.slice(0, width))
    })
    spin.stop(title + "  " + ((performance.now() - started) / 1000).toFixed(1) + "s")
    return result
  } catch (e) {
    spin.error(title)
    throw e
  }
}

export async function run(
  cmd: string[],
  status?: (s: string) => void,
  env: Record<string, string> = {},
) {
  const child = Bun.spawn(cmd, {
    stdout: "pipe",
    stderr: "pipe",
    stdin: "ignore",
    env: { ...process.env, ...env, GH_PROMPT_DISABLED: "1", GIT_TERMINAL_PROMPT: "0" },
  })
  async function read(stream: ReadableStream<Uint8Array>) {
    let output = ""
    const decoder = new TextDecoder()
    for await (const chunk of stream) {
      const text = stripVTControlCharacters(decoder.decode(chunk, { stream: true }))
      output += text
      const last = text
        .trim()
        .split(/[\r\n]+/)
        .at(-1)
        ?.trim()
      if (last) status?.(last)
    }
    return output.trim()
  }
  const [out, err, code] = await Promise.all([read(child.stdout), read(child.stderr), child.exited])
  if (code !== 0) {
    if (out) log.error(out.slice(-1400))
    throw new Error(err.slice(-1600) || cmd[0] + " exited with code " + code)
  }
  return out
}
