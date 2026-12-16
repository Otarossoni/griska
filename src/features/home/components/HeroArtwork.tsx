const HALFTONE = "url(#hero-halftone)";

const sparkles = [
  { d: "M272 40l3 9 9 3-9 3-3 9-3-9-9-3 9-3z", delay: "0s" },
  { d: "M452 140l2 6 6 2-6 2-2 6-2-6-6-2 6-2z", delay: "-1.2s" },
  { d: "M300 210l2 5 5 2-5 2-2 5-2-5-5-2 5-2z", delay: "-2s" },
  { d: "M546 128l2 5 5 2-5 2-2 5-2-5-5-2 5-2z", delay: "-0.6s" },
];

/** Decorative audio composition on the right side of the hero. */
export function HeroArtwork() {
  return (
    <svg
      viewBox="0 0 560 236"
      preserveAspectRatio="xMaxYMid meet"
      aria-hidden="true"
      className="absolute top-0 right-0 h-full w-[62%] stroke-primary"
    >
      <defs>
        <pattern id="hero-halftone" width="5" height="5" patternUnits="userSpaceOnUse">
          <circle cx="2.5" cy="2.5" r="1.1" stroke="none" className="fill-primary" />
        </pattern>
      </defs>

      {/* Central disc with waveform */}
      <circle cx="380" cy="122" r="112" fill={HALFTONE} stroke="none" opacity=".28" />
      <circle cx="380" cy="122" r="76" fill="#0c2a24" strokeOpacity=".5" strokeWidth="2" />
      <path
        d="M338 122v0M352 108v28M366 92v60M380 80v84M394 98v48M408 110v24M422 122v0"
        stroke="#7ff3c2"
        strokeWidth="5"
        strokeLinecap="round"
      />

      {/* Transcript card */}
      <g className="animate-float">
        <g transform="translate(470 18) rotate(10)" strokeWidth="2">
          <rect width="78" height="96" rx="12" fill="#0d2420" />
          <rect x="10" y="12" width="58" height="40" rx="5" fill={HALFTONE} stroke="none" opacity=".8" />
          <path d="M16 70h46M16 80h28" strokeWidth="3" strokeLinecap="round" />
        </g>
      </g>

      {/* Waveform card */}
      <g className="animate-float" style={{ animationDelay: "-3s" }}>
        <g transform="translate(222 140) rotate(-14)" strokeWidth="2">
          <rect width="96" height="62" rx="11" fill="#0d2420" />
          <path
            d="M18 44V30M30 44V20M42 44V26M54 44V16M66 44V34M78 44V24"
            strokeWidth="4"
            strokeLinecap="round"
          />
        </g>
      </g>

      {/* Record knob */}
      <g className="animate-float" style={{ animationDelay: "-5s" }}>
        <circle cx="500" cy="190" r="30" fill="#123d32" strokeWidth="2" />
        <circle cx="500" cy="190" r="19" fill="none" strokeOpacity=".5" strokeDasharray="3 4" />
        <circle cx="500" cy="190" r="8" stroke="none" className="fill-record" />
      </g>

      <g fill="#9ff5cf" stroke="none">
        {sparkles.map(({ d, delay }) => (
          <path key={d} d={d} className="animate-twinkle" style={{ animationDelay: delay }} />
        ))}
      </g>
      <g fill="none" strokeOpacity=".7">
        <rect x="250" y="96" width="7" height="7" />
        <rect x="448" y="58" width="6" height="6" />
        <rect x="330" y="20" width="8" height="8" />
      </g>
    </svg>
  );
}
