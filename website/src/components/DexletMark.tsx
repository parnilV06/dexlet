export function DexletMark({ size = 22 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 64 64"
      fill="none"
      aria-hidden="true"
    >
      {/* Connected tilted antennae stems */}
      <path d="M22.2 14.5 L20.2 9.4 L22.0 9.0 L24.2 14.5 Z" fill="#2AEAB9" />
      <path d="M41.8 14.5 L43.8 9.4 L42.0 9.0 L39.8 14.5 Z" fill="#2AEAB9" />
      {/* Left 4-point diamond star tip */}
      <path d="M20.2 2.2 Q21.5 6.8 25.0 7.6 Q21.5 8.6 20.6 12.2 Q19.2 8.7 15.6 8.2 Q19.2 7.0 20.2 2.2 Z" fill="#2AEAB9" />
      <path d="M20.3 4.8 Q21.0 7.2 22.9 7.7 Q21.0 8.3 20.5 10.2 Q19.8 8.3 17.8 8.0 Q19.7 7.3 20.3 4.8 Z" fill="#061826" />
      {/* Right 4-point diamond star tip */}
      <path d="M43.8 2.2 Q44.8 7.0 48.4 8.2 Q44.8 8.7 43.4 12.2 Q42.5 8.6 39.0 7.6 Q42.5 6.8 43.8 2.2 Z" fill="#2AEAB9" />
      <path d="M43.7 4.8 Q44.3 7.3 46.2 8.0 Q44.2 8.3 43.5 10.2 Q43.0 8.3 41.1 7.7 Q43.0 7.2 43.7 4.8 Z" fill="#061826" />
      {/* Outer flat-topped rounded hexagon body */}
      <path
        d="M20.5 13 H43.5 Q46.2 13 47.6 15.4 L59.4 35.6 Q60.8 38 59.4 40.4 L47.6 58.6 Q46.2 61 43.5 61 H20.5 Q17.8 61 16.4 58.6 L4.6 40.4 Q3.2 38 4.6 35.6 L16.4 15.4 Q17.8 13 20.5 13 Z"
        fill="#2AEAB9"
      />
      {/* Recessed chamfered visor */}
      <path
        d="M20.8 26 H43.2 Q45.2 26 46.2 27.7 L51.4 36.8 Q52.3 38.4 51.4 40.0 L46.2 47.3 Q45.2 49 43.2 49 H20.8 Q18.8 49 17.8 47.3 L12.6 40.0 Q11.7 38.4 12.6 36.8 L17.8 27.7 Q18.8 26 20.8 26 Z"
        fill="#061826"
      />
      {/* Pill eyes + dual square highlights */}
      <rect x="20.4" y="30.6" width="5.8" height="9.2" rx="2.9" fill="#2AEAB9" />
      <rect x="21.5" y="32.2" width="1.8" height="1.8" rx="0.4" fill="#F2EEEE" />
      <rect x="23.4" y="34.1" width="1.1" height="1.1" rx="0.2" fill="#CBEFEB" />
      <rect x="37.8" y="30.6" width="5.8" height="9.2" rx="2.9" fill="#2AEAB9" />
      <rect x="38.9" y="32.2" width="1.8" height="1.8" rx="0.4" fill="#F2EEEE" />
      <rect x="40.8" y="34.1" width="1.1" height="1.1" rx="0.2" fill="#CBEFEB" />
      {/* Warm smile curve */}
      <path d="M27.8 42.3 Q32 45.8 36.2 42.3" stroke="#2AEAB9" strokeWidth="2.1" strokeLinecap="round" fill="none" />
    </svg>
  );
}
