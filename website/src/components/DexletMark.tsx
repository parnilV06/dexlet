export function DexletMark({ size = 20 }: { size?: number }) {
  const height = Math.round((size * 19) / 20);
  return (
    <svg
      width={size}
      height={height}
      viewBox="0 0 56 52"
      fill="none"
      aria-hidden="true"
    >
      <path d="M16 4h24l12 22-12 22H16L4 26 16 4Z" fill="#2AEAB9" />
      <path d="M19 13h18l8 13-8 13H19l-8-13 8-13Z" fill="#061826" />
      <rect x="20" y="21" width="4.5" height="9" rx="2.2" fill="#2AEAB9" />
      <rect x="31.5" y="21" width="4.5" height="9" rx="2.2" fill="#2AEAB9" />
    </svg>
  );
}
