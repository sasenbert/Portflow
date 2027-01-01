import "@fontsource-variable/geist"
import "./app.css"
import { mount } from "svelte"
import { locale } from "./locales"
import App from "./App.svelte"
import { project } from "./config/project"
document.documentElement.lang = locale
document.title = project.name
document.querySelector('meta[name="author"]')?.setAttribute("content", project.author)
mount(App, { target: document.getElementById("app")! })
