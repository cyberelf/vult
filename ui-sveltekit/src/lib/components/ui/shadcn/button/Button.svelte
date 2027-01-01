<script lang="ts">
  import { cn } from '$lib/utils';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  const variants = {
    default: 'bg-secondary text-secondary-foreground hover:bg-accent',
    primary: 'bg-primary text-primary-foreground hover:bg-primary/90 shadow-sm',
    secondary: 'bg-card text-secondary-foreground hover:bg-muted border border-border shadow-xs',
    danger: 'bg-destructive text-destructive-foreground hover:bg-destructive/90 shadow-sm',
    outline: 'border border-input bg-card hover:bg-accent hover:text-accent-foreground',
    ghost: 'hover:bg-accent hover:text-accent-foreground',
  };
  const sizes = {
    sm: 'h-9 px-3',
    md: 'h-10 px-4',
    lg: 'h-12 px-6 text-base',
    icon: 'size-9',
  };

  type Props = HTMLButtonAttributes & { variant?: keyof typeof variants; size?: keyof typeof sizes };
  let { variant = 'default', size = 'md', class: className, children, ...rest }: Props = $props();
</script>

<button
  class={cn(
    'inline-flex shrink-0 items-center justify-center gap-2 rounded-md text-sm font-semibold transition-colors disabled:opacity-50 disabled:pointer-events-none',
    variants[variant], sizes[size], className
  )}
  {...rest}
>
  {@render children?.()}
</button>
