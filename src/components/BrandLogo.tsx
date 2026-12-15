/**
 * The Configy mark (same as logos/export/configy-logo.svg): rose tile, white
 * folded stem and two tinted blades forming a C. Shares its construction with
 * the Kairo, Vaulty, Nexo and Sendme marks.
 */
export function BrandLogo({ size = 32 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 128 128" fill="none" className="shrink-0" aria-hidden="true">
      <defs>
        <linearGradient id="configy-tile" x1="20" y1="4" x2="108" y2="124" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#BE123C" />
          <stop offset="100%" stopColor="#6B0A24" />
        </linearGradient>
      </defs>
      <rect x="4" y="4" width="120" height="120" rx="28" fill="url(#configy-tile)" />
      <g transform="translate(12.8 12.8) scale(0.8)">
        <polygon points="46,20 72,20 46,64 72,108 46,108 16,64" fill="#FFFFFF" />
        <polygon points="72,20 112,20 98,46 56.64,46" fill="#FECDD3" />
        <polygon points="56.64,82 98,82 112,108 72,108" fill="#FDA4AF" />
      </g>
    </svg>
  );
}
