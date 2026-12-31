# 《偷天换日》像素直播

## 画面来源

保安岗、中庭、监控室和员工通道取自同目录的 `s07-mall.webp`，分别使用第 4、1、2、3 行。卸货口取自 `s07-annex.webp` 第 4 行。两张背景图均使用内置 ImageGen 生成。Canvas 另绘现场人物、工牌、盒饭、手机、监控回放、童装广告牌与灯光。

## 公开场记

直播只读当前字幕之前及当前这条已经公开的事件。场记使用 `KeeperBeatPlayed` 的 `scene_id` 和 `beat_id`。在场名单按场景计算，每次回看会从这一局的开头重建。

| 可选字段 | 约定 |
| --- | --- |
| `stage_present` | 当前场景的 NPC 姓名数组，完整替换原名单，空数组表示无人 |
| `stage_exit` | 当前场景离开的 NPC 姓名数组 |
| `stage_voice` | 当前发言来源，可用 `local`、`phone`、`radio`、`recording` |

缺省时由 `mallCast.ts` 根据公开场记和说话人分配声源与位置。已播出的现场变化在回退到前一幕时一并回退。问答使用 `parent_event_id` 与 `npc_to`。只有旁白和公开线索调用配音。

在 `apps/desktop` 运行 `node --test tests/mall-live.test.mjs` 能独立检查场记、动作和字幕时钟。

## 内置 ImageGen 的原始提示词

### s07-mall.webp

```text
Create one original, finished pixel art GAME BACKGROUND ATLAS. Tall vertical canvas 1024 x 1536, exact aspect 2:3. Exactly FOUR separate extra-wide landscape panoramas stacked vertically in one column. Each strip fills the canvas width, has aspect 8:3, and is EXACTLY a quarter of the full height. The three seamless hard cuts are precisely at 25%, 50%, 75%. No gaps, no borders, no frames, no gradient between strips. NO TEXT, no writing, no signs, numbers, no lettering, no logos, no UI, no thumbnails. Absolutely empty rooms. NO humans, mannequins, human pictures, figures, silhouettes or creatures. These are BACKDROPS ONLY. 
Each strip depicts a different playable location in one building in modern China. Professional immersive 2D side-scrolling mystery/adventure game, detailed hand-placed visible chunky pixel clusters, atmospheric luminous lighting, strong architectural shapes, subtle reflected light, deep shadow, coherent limited palette, beautiful lived-in environmental details, no blur, no photographic textures. Straight-on eye-level side elevation like a flat theatre stage, horizontal level floor, no aerial view, no isometric. For each strip reserve the entire bottom 24 percent as an uninterrupted level walkway visible edge to edge for animated characters, clear central region, keep objects behind the floor line and near the sides. No interior dividers between left and right. 
A vast, ordinary Chinese shopping mall after closing at midnight. Deep marine blue and eerie turquoise in the atrium, muted lilac shadows and pools of tungsten light. Very beautiful abandoned modern commercial interior, unsettling but realistic, not cyberpunk. Hard-edged pixel clusters.
Strip 1: View across the large central atrium with three floors of closed stores, sweeping curved railings above and two diagonal escalators crossing the background. Glass skylight reveals dark night. Glints on the unoccupied polished deep blue tiled floor.
Strip 2: The modest mall CCTV control room, large wall of blue-green surveillance monitors showing empty escalators and white noise, long console and a desk with coffee mug, scattered papers, a little warm orange task lamp on one side and steel door. No human shapes.
Strip 3: A mall maintenance staff passage, side-on view of a glazed off-white tiled wall with exposed red plumbing at top and round vents, dull green service lift doors on left and one closed metal fire door on right, emergency light, cleaning trolley near wall, empty scuffed speckled floor.
Strip 4: Ground floor night security post near the mall's glass exit, compact guard desk with a walkie talkie to the left, low turnstile and a time clock at the side, revolving glass door, large dark glass windows showing a deserted city street at night. Pool of amber light above the post.
```

### s07-annex.webp

```text
Create one original, finished pixel art GAME BACKGROUND ATLAS. Tall vertical canvas 1024 x 1536, exact aspect 2:3. Exactly FOUR separate extra-wide landscape panoramas stacked vertically in one column. Each strip fills the canvas width, has aspect 8:3, and is EXACTLY a quarter of the full height. The three seamless hard cuts are precisely at 25%, 50%, 75%. No gaps, no borders, no frames, no gradient between strips. NO TEXT, no writing, no signs, numbers, no lettering, no logos, no UI, no thumbnails. Absolutely empty rooms. NO humans, mannequins, human pictures, figures, silhouettes or creatures. These are BACKDROPS ONLY. 
Each strip depicts a different playable location  in modern China. Professional immersive 2D side-scrolling mystery/adventure game, detailed hand-placed visible chunky pixel clusters, atmospheric luminous lighting, strong architectural shapes, subtle reflected light, deep shadow, coherent limited palette, beautiful lived-in environmental details, no blur, no photographic textures. Straight-on eye-level side elevation like a flat theatre stage, horizontal level floor, no aerial view, no isometric. For each strip reserve the entire bottom 24 percent as an uninterrupted level walkway visible edge to edge for animated characters, clear central region, keep objects behind the floor line and near the sides. No interior dividers between left and right. 
Four different locations. Straight-on game stage, drawn with crisp, BIG visible pixel art clusters.
TOP STRIP: Inside the nap room of an empty neighborhood kindergarten, evening. Small preschool beds in a neat row against the back wall, miniature yellow blankets with stars, folded quilts, long sky-blue curtains with moons, peach sunset from window on left. Honey-toned wood floor clear across foreground. No people.
SECOND STRIP: At sunset the shaded back yard of the same small kindergarten, mature tree, one low yellow children's slide on the left, one little red plastic tricycle, rear brick boundary wall with an ordinary shut green metal back door to the right, twilight apartment towers behind the wall. Soft violet shade, golden edges on autumn leaves. Ground uninterrupted across front.
THIRD STRIP: During the day, a jeweler's repair workshop in the back of a store. Subtle green-gold decor. Tiny jeweler's brass tools, bench vise on low bench to right under adjustable task lamp with circular magnifying lens, old green steel drawers, tray of rings, dull jade green cabinet on far left, daylight through frosted glass above tools. Stone floor clear across bottom.
BOTTOM STRIP: Predawn at a deserted Chinese shopping center delivery loading dock. Grey industrial wall, crates and yellow pallet jack to one side, broad open metal roller door in center revealing pale pink and cool blue sky, faraway dawn city and an empty quiet road. Concrete walkway. Yellow-black edge paint, muted industrial blue.
Do not mix the locations. No printed symbols. No people. Four equal-height panels, cuts at exactly 25%, 50%, 75% of height. Rich, painterly pixel detail.
```
