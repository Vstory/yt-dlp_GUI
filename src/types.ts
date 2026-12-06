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
  note: string | null
}

export interface MediaInfo {
  title: string
  uploader: string | null
  duration: number | null
  thumbnail: string | null
  formats: FormatInfo[]
  /** Set when the backend had to retry with --ignore-config to get parseable JSON. */
  ignoredConfig: boolean
}

/** What `-f` gets later (P2); kept here so the picker owns the mapping. */
export interface FormatChoice {
  key: string
  formatArg: string
  audioOnly: boolean
}
