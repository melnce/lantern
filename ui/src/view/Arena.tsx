/** The battlefield: an oval arena with a mat on it, lit on the side whose turn it is. Drawn on the table's own 160 × 90 grid. */
export function Arena({ turn }: { turn: "near" | "far" | null }) {
  return (
    <div class="arena" aria-hidden="true" data-turn={turn ?? undefined}>
      <svg viewBox="0 0 160 90" preserveAspectRatio="none">
        <defs>
          <radialGradient id="mat-fill" cx="0.5" cy="0.95" r="0.95">
            <stop offset="0" stop-color="#4bb2d6" /><stop offset="0.38" stop-color="#3a93ad" /><stop offset="0.75" stop-color="#2f7589" /><stop offset="1" stop-color="#275f72" />
          </radialGradient>
          <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#2b2f42" /><stop offset="0.5" stop-color="#5b6480" /><stop offset="0.86" stop-color="#8f9dbb" /><stop offset="1" stop-color="#434b63" />
          </linearGradient>
          <linearGradient id="beam" x1="0" y1="1" x2="0.3" y2="0"><stop offset="0" stop-color="#fff" stop-opacity="0.26" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></linearGradient>
          <clipPath id="on-mat"><ellipse cx="80" cy="42" rx="79" ry="48.500" /></clipPath>
          <clipPath id="far-half"><rect x="-20" y="-20" width="200" height="62" /></clipPath>
          <clipPath id="near-half"><rect x="-20" y="42" width="200" height="80" /></clipPath>
        </defs>
        <ellipse cx="80" cy="44.500" rx="87" ry="56" fill="#1b2036" opacity="0.45" />
        <ellipse cx="80" cy="42" rx="85" ry="53.500" fill="url(#rim)" />
        <ellipse cx="80" cy="42" rx="84.300" ry="52.800" fill="none" stroke="#c3cde4" stroke-opacity="0.55" stroke-width="0.35" />
        <ellipse class="lamps lamps--far" cx="80" cy="42" rx="82" ry="51" clip-path="url(#far-half)" pathLength="100" />
        <ellipse class="lamps lamps--near" cx="80" cy="42" rx="82" ry="51" clip-path="url(#near-half)" pathLength="100" />
        <ellipse cx="80" cy="42" rx="79.600" ry="49" fill="#16303f" />
        <ellipse cx="80" cy="42" rx="79" ry="48.500" fill="url(#mat-fill)" />
        <g clip-path="url(#on-mat)">
          <g fill="url(#beam)"><path d="M28 92 62-8h14L42 92Z" /><path d="M50 92 84-8h5L55 92Z" /><path d="m104 92 34-100h17l-34 100Z" /></g>
          <g class="ball-mark">
            <path fill-rule="evenodd" d="M80 4a38 38 0 1 0 0 76 38 38 0 0 0 0-76Zm0 5.500a32.500 32.500 0 0 1 32.200 28H93.800a14.300 14.300 0 0 0-27.600 0H47.800A32.500 32.500 0 0 1 80 9.500Zm-32.200 37h18.400a14.300 14.300 0 0 0 27.600 0h18.400a32.500 32.500 0 0 1-64.400 0ZM80 33.500a8.500 8.500 0 1 1 0 17 8.500 8.500 0 0 1 0-17Z" />
          </g>
          <g stroke="#fff" stroke-opacity="0.16" stroke-width="0.14" fill="none">
            <path d="m10 30 9 3 4 6 11 2M128 12l7 4 9 1 5 6M20 66l8-2 5 5 9 1M118 70l9 2 6-4 10 1M44 20l5 4 1 7M108 52l6 3 3 8" />
          </g>
        </g>
      </svg>
    </div>
  );
}
