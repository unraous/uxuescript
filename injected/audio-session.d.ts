interface Navigator {
  readonly audioSession?: {
    type:
      | "auto"
      | "ambient"
      | "playback"
      | "transient"
      | "transient-solo"
      | "play-and-record";
  };
}
