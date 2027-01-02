import { storyArtUrl } from "./storyArt";

// One illustration from the scene or KeeperBeatPlayed stream. Unknown keys simply render nothing,
// so older worlds and saves without images remain unchanged.
export function StoryPicture({ image }: { image?: string }) {
  const src = storyArtUrl(image);
  if (!src) return null;
  return <figure className="novel-illustration">
    <img src={src} alt="" loading="lazy" decoding="async" draggable={false}/>
  </figure>;
}
