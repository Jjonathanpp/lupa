import { ButtonHTMLAttributes, AnchorHTMLAttributes, forwardRef } from 'react';
import type { MouseEvent } from 'react';
import { isPlainLeftClick, navigate } from '@/app/router';

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary';
  isLoading?: boolean;
}

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(
  ({ variant = 'primary', isLoading, children, className = '', disabled, ...props }, ref) => {
    return (
      <button
        ref={ref}
        className={`btn ${variant === 'secondary' ? 'secondary' : ''} ${isLoading ? 'loading' : ''} ${className}`}
        disabled={disabled || isLoading}
        {...props}
      >
        {isLoading ? 'Procesando…' : children}
      </button>
    );
  }
);

Button.displayName = 'Button';

export interface LinkButtonProps extends AnchorHTMLAttributes<HTMLAnchorElement> {
  variant?: 'primary' | 'secondary';
}

export const LinkButton = forwardRef<HTMLAnchorElement, LinkButtonProps>(
  ({ variant = 'primary', children, className = '', href, onClick, ...props }, ref) => {
    const handleClick = (event: MouseEvent<HTMLAnchorElement>) => {
      onClick?.(event);
      if (event.defaultPrevented) return;
      if (href?.startsWith('/') && isPlainLeftClick(event)) {
        event.preventDefault();
        navigate(href);
      }
    };

    return (
      <a
        ref={ref}
        href={href}
        onClick={handleClick}
        className={`btn ${variant === 'secondary' ? 'secondary' : ''} ${className}`}
        {...props}
      >
        {children}
      </a>
    );
  }
);

LinkButton.displayName = 'LinkButton';
