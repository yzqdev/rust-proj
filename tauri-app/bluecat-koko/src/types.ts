export type Platform = "douyin" | "kuaiShou";

export interface VideoInfo {
  platform: Platform;
  videoId: string;
  authorName: string;
  uniqueId: string;
  authorAvatar: string;
  title: string;
  cover: string;
  collectCount: number;
  diggCount: number;
  shareCount: number;
  commentCount: number;
  viewCount: number;
  videoUrl: string;
  mp3Url: string;
  createdTime: string;
  desc: string;
  duration: string;
  shareId: string;
}

export interface AppConfig {
  name: string;
  trayTitle: string;
  version: string;
  description: string;
  downloadPath: string;
  repositoryUrl: string;
  cookies: string[];
  alwaysOnTop: boolean;
}

export interface DownloadProgress {
  downloaded: number;
  total: number;
  percent: number;
}
