type GriskaMarkProps = {
  size?: number;
  /** Color of the dot. */
  dotClassName?: string;
};

/** Compact version of the brand mark, meant for sizes up to 24px. */
export function GriskaMark({ size = 18, dotClassName = "fill-record" }: GriskaMarkProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 120 120"
      role="img"
      aria-label="Griska"
      className="pointer-events-none shrink-0 text-foreground"
    >
      <path
        fill="none"
        stroke="currentColor"
        strokeWidth="24"
        d="M86.87 33.13A38 38 0 1 0 98 60"
      />
      <path fill="currentColor" d="M80 48H108.54A50 50 0 0 1 108.54 72H80Z" />
      <circle cx="60" cy="60" r="13" className={dotClassName} />
    </svg>
  );
}
