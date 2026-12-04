import { readFile } from "node:fs/promises"
import { argv } from "node:process"

const path = argv.length >= 3 ? argv[2] : null

const content = await readFile(path ?? "day02/input", "utf8")

type Command = "r" | "o" | "y" | "g" | "b" | "v"

const m = (() => {
    let cmds: Array<Command> = ["r", "o", "y", "g", "b", "v"]
    const distance = [6, 1, 2, 3, 4, 5]

    const out: Record<Command, Record<Command, number>> = {}
    for (let i = 0; i < 6; ++i) {
        const m = {}
        let j = 0
        for (const k in cmds) {
            m[cmds[k]] = distance[j++]
        }
        out[cmds[0]] = m

        const [first, ...rem] = cmds
        cmds = [...rem, first]
    }
    return out
})()

let dist = 0
let current: Command = "r"

// for part 2.
const counts: Record<Command, number> = {
    r: 0, o: 0, y: 0, g: 0, b: 0, v: 0
}

for (const c of content) {
    if (!m[current][c]) break

    counts[c]++
    dist += m[current][c as Command]
    current = c as Command
}

console.log(`part 1: ${dist}`)

dist = 0
dist += (counts.r * 6)
// we will have at least one of everything, so we dont have to do any logic to account for this
dist += (counts.v * 6) - 1
dist += (counts.b * 6) - 1
dist += (counts.g * 6) - 1
dist += (counts.y * 6) - 1
dist += (counts.o * 6) - 1

console.log(`part 2: ${dist}`)
