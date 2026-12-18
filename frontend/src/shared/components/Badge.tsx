interface BadgeProps {
  children: React.ReactNode;
  variant?: 'default' | 'ok' | 'warn' | 'info';
  className?: string;
}

export function Badge({ children, variant = 'default', className = '' }: BadgeProps) {
  return (
    <span className={`badge ${variant} ${className}`}>{children}</span>
  );
}