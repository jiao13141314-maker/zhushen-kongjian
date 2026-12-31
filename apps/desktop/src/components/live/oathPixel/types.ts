/** Hand drawn sprites, at 480 × 270. Coordinates indicate the ground contact point. */
export type PixelActor = {
  name: string
  kind: "role" | "npc" | "enemy"
  index: number
  x: number
  y: number
  facing: 1 | -1
  pose: string
  phase: number
  tick: number
  talk: boolean
}
