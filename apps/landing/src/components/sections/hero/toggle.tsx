type PlaybackToggleProps = {
  isPlaying: boolean;
  onToggle: () => void;
};

export function PlaybackToggle({ isPlaying, onToggle }: PlaybackToggleProps) {
  return (
    <button
      type="button"
      aria-label={isPlaying ? "Pause the demo" : "Play the demo"}
      onClick={onToggle}
      className="absolute right-3 bottom-3 grid size-8 place-items-center rounded-full bg-surface/90 text-ink opacity-70 transition-opacity after:absolute after:-inset-1.5 hover:opacity-100 focus-visible:opacity-100 sm:right-5 sm:bottom-5"
    >
      <span
        aria-hidden="true"
        className={
          isPlaying
            ? "h-3 w-3 border-x-4 border-current"
            : "size-0 border-y-[0.4rem] border-l-[0.7rem] border-y-transparent border-l-current"
        }
      />
    </button>
  );
}
