/** One of the artist's albums, from MusicBrainz. */
export interface Album {
  title: string;
  cover: string;
}

/** What goes behind and around the current song: videos and the artist's albums. */
export interface Scene {
  artist: string;
  videos: string[];
  youtube: string;
  albums: Album[];
}

export const EMPTY_SCENE: Scene = { artist: '', videos: [], youtube: '', albums: [] };
