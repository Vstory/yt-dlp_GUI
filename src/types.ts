export interface ToolInfo {
  found: boolean
  /** `deno` / `node` for the JS runtime slot, otherwise the tool's own name. */
  name: string | null
  version: string | null
  path: string | null
}

export interface ToolsStatus {
  ytdlp: ToolInfo
  ffmpeg: ToolInfo
  jsRuntime: ToolInfo
}

export interface FormatInfo {
  formatId: string
  ext: string
  resolution: string | null
  height: number | null
  filesize: number | null
  vcodec: string | null
  acodec: string | null
  tbr: number | null
  /** Frames per second; null for audio-only formats and for sites that do not report it. */
  fps: number | null
  note: string | null
}

export interface MediaInfo {
  title: string
  uploader: string | null
  duration: number | null
  thumbnail: string | null
  formats: FormatInfo[]
}

/** What `-f` gets later (P2); kept here so the picker owns the mapping. */
export interface FormatChoice {
  key: string
  formatArg: string
  audioOnly: boolean
}

/** One track of the pick yt-dlp reported: `248` for a merged video stream, `251` for its audio. */
export interface PlanStream {
  formatId: string
  resolution: string | null
  vcodec: string | null
  acodec: string | null
}

/**
 * What the config (plus this page's switches) turns this video into. Every field can be null: an
 * empty plan is the honest answer when `-f` matched nothing.
 */
export interface Plan {
  video: PlanStream | null
  audio: PlanStream | null
  /** Final container after `--merge-output-format` / `--remux-video`. */
  ext: string | null
  /** Absolute path from `%(filename)s` — what the file will be called. */
  path: string | null
  /** Subtitle languages this config would write, present in this video. */
  subs: string[]
  /** The subset of `subs` that only exists as auto-generated captions. */
  autoSubs: string[]
  /** The `-f` that was asked for when yt-dlp refused it. */
  rejectedFormat: string | null
}

export interface ProbeResult {
  media: MediaInfo
  plan: Plan
  /** `WARNING:` / `ERROR:` lines from a run that still succeeded. */
  warnings: string[]
}
