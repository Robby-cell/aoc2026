import { readFile } from "node:fs/promises"

const result = await readFile("day01/input", "utf8")
const it = result.split("\n")

type Prop = {
    [key: string]: number;
}
const m = {} as Prop

for (const n of it) {
    m[n] ??= 0
    m[n]++;
}

const a = []
for (const [k, v] of Object.entries(m)) {
    a.push(k)
}

const part1 = (a: string, b: string): number => m[a] > m[b] ? -1 : 1
const part2 = (a: string, b: string): number => part1(b, a)
a.sort(part2)

console.log(a[0] * a[1] * a[2]);
