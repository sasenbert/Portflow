import { project } from "../config/project"
import { access, updates, common, dashboard, details, health } from "./en.json"

export const locale = "en"
function withProduct<T extends object>(section: T): T {
  return Object.fromEntries(
    Object.entries(section).map(([key, value]) => [
      key,
      typeof value === "string" ? value.replaceAll("{app}", project.name) : value,
    ]),
  ) as T
}
export const t = {
  common,
  health,
  access,
  dashboard: withProduct(dashboard),
  details: withProduct(details),
  updates: withProduct(updates),
}
const rules = new Intl.PluralRules(locale)
export function format(pattern: string, values: Record<string, string | number>) {
  return pattern.replace(/\{(\w+)\}/g, (original, key) => String(values[key] ?? original))
}
export function count(forms: { one: string; other: string }, value: number) {
  return format(rules.select(value) === "one" ? forms.one : forms.other, { count: value })
}
