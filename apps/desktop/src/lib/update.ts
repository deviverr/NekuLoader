/** Release check against GitHub. It only reports; installing stays manual. */

export interface AppUpdate {
  version: string;
  url: string;
}

const RELEASES_API = "https://api.github.com/repos/deviverr/NekuLoader/releases?per_page=20";
const RELEASE_PAGE = "https://github.com/deviverr/NekuLoader/releases/tag/";

const VERSION = /^v?(\d{1,6})\.(\d{1,6})\.(\d{1,6})(?:-([0-9A-Za-z.-]+))?$/;

/** Semantic version order: negative when `left` is older. */
export function compareVersions(left: string, right: string): number {
  const a = VERSION.exec(left);
  const b = VERSION.exec(right);
  if (!a || !b) return 0;
  for (const index of [1, 2, 3]) {
    const difference = Number(a[index]) - Number(b[index]);
    if (difference) return difference;
  }
  // 3.2.0-beta.1 comes before 3.2.0.
  if (!a[4] || !b[4]) return Number(!a[4]) - Number(!b[4]);
  const before = a[4].split(".");
  const after = b[4].split(".");
  for (let index = 0; index < Math.max(before.length, after.length); index += 1) {
    const x = before[index];
    const y = after[index];
    if (x === undefined) return -1;
    if (y === undefined) return 1;
    if (x === y) continue;
    const numeric = [/^\d+$/.test(x), /^\d+$/.test(y)];
    if (numeric[0] && numeric[1]) return Number(x) - Number(y);
    if (numeric[0] !== numeric[1]) return numeric[0] ? -1 : 1;
    return x < y ? -1 : 1;
  }
  return 0;
}

/** Newest release above `current`. Pre-releases are only offered to people already on one. */
export async function findUpdate(current: string): Promise<AppUpdate | undefined> {
  const response = await fetch(RELEASES_API, {
    headers: { Accept: "application/vnd.github+json" },
    signal: AbortSignal.timeout(15_000),
  });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  const releases = (await response.json()) as Array<{ tag_name: string; draft: boolean; prerelease: boolean }>;
  const newest = releases
    .filter((release) => !release.draft && VERSION.test(release.tag_name))
    .filter((release) => !release.prerelease || current.includes("-"))
    .map((release) => release.tag_name)
    .sort(compareVersions)
    .pop();
  if (!newest || compareVersions(newest, current) <= 0) return undefined;
  return { version: newest.replace(/^v/, ""), url: RELEASE_PAGE + newest };
}
