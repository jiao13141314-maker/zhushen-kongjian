// Vite fingerprints and serves every story illustration; worlds reference them by image_key.
const files = import.meta.glob<string>("../../art/story/*.webp", {eager:true,query:"?url",import:"default"});
const byKey = new Map<string, string>();
for (const [path,url] of Object.entries(files)) {
  const key = path.split("/").pop()?.replace(/\.webp$/i,"");
  if (key) byKey.set(key,url);
}
export function storyArtUrl(key?: string): string | undefined {
  return key ? byKey.get(key) : undefined;
}
