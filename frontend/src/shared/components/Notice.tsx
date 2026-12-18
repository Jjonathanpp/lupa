interface NoticeProps {
  children: React.ReactNode;
  variant?: 'danger' | 'warn' | 'success';
}

export function Notice({ children, variant = 'warn' }: NoticeProps) {
  return (
    <p className={`notice ${variant}`} role={variant === 'danger' ? 'alert' : undefined}>
      {children}
    </p>
  );
}