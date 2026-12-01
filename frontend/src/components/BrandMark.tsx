import { useBranding } from '../hooks/useBranding';

interface BrandMarkProps {
  size?: 'small' | 'normal' | 'large';
  logoUrl?: string | null;
  alt?: string;
}

export function BrandMark({ size = 'normal', logoUrl, alt }: BrandMarkProps) {
  const { branding } = useBranding();
  const resolvedUrl = logoUrl !== undefined ? logoUrl : branding.has_logo ? branding.logo_url : null;
  const label = alt ?? branding.hotel_name;
  const sizeClass =
    size === 'large' ? 'brand-mark-large' : size === 'small' ? 'brand-mark-small' : '';

  if (resolvedUrl) {
    return (
      <div className={`brand-mark brand-mark-image ${sizeClass}`}>
        <img src={resolvedUrl} alt={label} className="brand-logo-img" />
      </div>
    );
  }

  const initials = branding.hotel_name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0])
    .join('')
    .toUpperCase() || 'JL';

  return (
    <div className={`brand-mark ${sizeClass}`} aria-hidden="true">
      {initials}
    </div>
  );
}
