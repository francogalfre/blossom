type MarkProps = {
  className?: string;
};

export function Mark({ className }: MarkProps) {
  return (
    <svg viewBox="34 26 132 148" fill="currentColor" aria-hidden="true" className={className}>
      <path d="M100 106C83 94 69 66 78 42C82 31 93 36 100 36C107 36 118 31 122 42C131 66 117 94 100 106Z" />
      <path
        d="M100 106C83 94 69 66 78 42C82 31 93 36 100 36C107 36 118 31 122 42C131 66 117 94 100 106Z"
        transform="rotate(72 100 100)"
      />
      <path
        d="M100 106C83 94 69 66 78 42C82 31 93 36 100 36C107 36 118 31 122 42C131 66 117 94 100 106Z"
        transform="rotate(144 100 100)"
      />
      <path
        d="M100 106C83 94 69 66 78 42C82 31 93 36 100 36C107 36 118 31 122 42C131 66 117 94 100 106Z"
        transform="rotate(216 100 100)"
      />
      <path
        d="M100 106C83 94 69 66 78 42C82 31 93 36 100 36C107 36 118 31 122 42C131 66 117 94 100 106Z"
        transform="rotate(288 100 100)"
      />
    </svg>
  );
}
