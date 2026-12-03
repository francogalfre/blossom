export function SkipLink() {
  return (
    <a
      href="#content"
      className="sr-only focus:not-sr-only focus:absolute focus:top-3 focus:left-3 focus:z-10 focus:rounded-full focus:bg-surface-invert focus:px-5 focus:py-3 focus:text-button-small focus:text-surface"
    >
      Skip to content
    </a>
  );
}
