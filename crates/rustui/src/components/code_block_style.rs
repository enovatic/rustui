//! Classes du bloc de code : d'après `code-block.tsx` (MIT, Keenthemes Inc).

/// Bloc entier : arrondi de chaque style, puis réglages que le reste lit.
pub(super) const ROOT: &str = concat!(
    "group/code-block relative flex min-w-0 flex-col rounded-(--code-block-radius) text-left ",
    "style-vega:[--code-block-radius:var(--radius-lg)] style-nova:[--code-block-radius:var(--radius-lg)] ",
    "style-maia:[--code-block-radius:var(--radius-2xl)] style-lyra:[--code-block-radius:0px] ",
    "style-mira:[--code-block-radius:var(--radius-lg)] style-luma:[--code-block-radius:var(--radius-2xl)] ",
    "style-rhea:[--code-block-radius:var(--radius-xl)] style-sera:[--code-block-radius:0px] ",
    "[--code-block-padding:--spacing(3)] [--code-block-gutter-width:--spacing(9)] ",
    "[--code-block-gutter-gap:--spacing(2.5)] [--code-block-fold-width:--spacing(4.5)] ",
    "[--code-block-number-pad:var(--code-block-gutter-gap)] ",
    "data-[gutter-channel]:[--code-block-number-pad:calc(var(--code-block-gutter-gap)+var(--code-block-fold-width))] ",
    "data-[has-diff]:[--code-block-gutter-gap:--spacing(4)] [--code-block-line-height:1.5rem] ",
    "[--code-block-font-size:0.8125rem] [--code-block-copy-inset:--spacing(2)] ",
    "[--code-block-header-height:--spacing(9)] [--code-block-copy-top:var(--code-block-copy-inset)] ",
    "data-[has-header]:[--code-block-copy-top:calc(var(--code-block-header-height)+1px+var(--code-block-copy-inset))] ",
    "[--code-block-expand-clearance:--spacing(9)] [--code-block-bg:var(--card)] ",
    "[--code-block-highlight-bg:color-mix(in_oklch,var(--primary)_6%,transparent)] ",
    "dark:[--code-block-highlight-bg:color-mix(in_oklch,var(--primary)_12%,transparent)] ",
    "[--code-block-highlight-bar:color-mix(in_oklch,var(--primary)_60%,transparent)] ",
    "[--code-block-diff-add-bg:color-mix(in_oklch,var(--success)_8%,transparent)] ",
    "dark:[--code-block-diff-add-bg:color-mix(in_oklch,var(--success)_12%,transparent)] ",
    "[--code-block-diff-remove-bg:color-mix(in_oklch,var(--destructive)_8%,transparent)] ",
    "dark:[--code-block-diff-remove-bg:color-mix(in_oklch,var(--destructive)_12%,transparent)] ",
    "[--code-block-error-bg:color-mix(in_oklch,var(--destructive)_8%,transparent)] ",
    "dark:[--code-block-error-bg:color-mix(in_oklch,var(--destructive)_12%,transparent)] ",
    "[--code-block-warning-bg:color-mix(in_oklch,var(--warning)_10%,transparent)] ",
    "dark:[--code-block-warning-bg:color-mix(in_oklch,var(--warning)_14%,transparent)] ",
    "[--code-block-info-bg:color-mix(in_oklch,var(--info)_8%,transparent)] ",
    "dark:[--code-block-info-bg:color-mix(in_oklch,var(--info)_12%,transparent)] ",
    "[--code-block-caret-color:var(--primary)]",
);

/// Cadre de la variante par défaut.
pub(super) const ROOT_SURFACE: &str = "border border-border bg-card text-card-foreground bg-clip-padding";

/// Variante sans cadre : le fond vient de ce qui entoure le bloc.
pub(super) const ROOT_GHOST: &str = "[--code-block-bg:transparent]";

/// Zone du code. Les morceaux ne portent que `--cb-c` et `--cb-cd` ; ces deux règles choisissent selon le thème.
pub(super) const PRE: &str = concat!(
    "w-max min-w-full py-(--code-block-padding) font-mono text-(length:--code-block-font-size) ",
    "[&_[data-slot=code-block-token]]:text-[color:var(--cb-c,currentColor)] ",
    "dark:[&_[data-slot=code-block-token]]:text-[color:var(--cb-cd,currentColor)]",
);

/// Ligne. Son numéro et son signe + ou - sont des pseudo-éléments : ils ne se copient pas avec le code.
pub(super) const LINE: &str = concat!(
    "relative block min-h-(--code-block-line-height) w-full px-(--code-block-padding) ",
    "leading-(--code-block-line-height) [[data-code-line-numbers]_&]:pl-0 ",
    "[[data-code-line-numbers]_&]:before:pointer-events-none [[data-code-line-numbers]_&]:before:sticky ",
    "[[data-code-line-numbers]_&]:before:left-0 [[data-code-line-numbers]_&]:before:z-10 ",
    "[[data-code-line-numbers]_&]:before:-ml-(--code-block-gutter-width) ",
    "[[data-code-line-numbers]_&]:before:inline-block ",
    "[[data-code-line-numbers]_&]:before:w-(--code-block-gutter-width) ",
    "[[data-code-line-numbers]_&]:before:pl-(--code-block-padding) ",
    "[[data-code-line-numbers]_&]:before:pr-(--code-block-number-pad) ",
    "[[data-code-line-numbers]_&]:before:bg-(--code-block-bg) ",
    "[[data-code-line-numbers]_&]:before:text-right [[data-code-line-numbers]_&]:before:tabular-nums ",
    "[[data-code-line-numbers]_&]:before:text-muted-foreground/50 ",
    "[[data-code-line-numbers]_&]:before:select-none ",
    "[[data-code-line-numbers]_&]:before:[counter-increment:cb-line] ",
    "[[data-code-line-numbers]_&]:before:content-[counter(cb-line)] ",
    "[[data-code-line-numbers]_&[data-gutter]]:before:content-[attr(data-gutter)] ",
    "[[data-code-line-numbers]_&[data-gutter]]:before:whitespace-pre ",
    "data-[highlighted]:bg-(--code-block-highlight-bg) ",
    "data-[highlighted]:shadow-[inset_2px_0_0_0_var(--code-block-highlight-bar)] ",
    "data-[diff=add]:bg-(--code-block-diff-add-bg) data-[diff=remove]:bg-(--code-block-diff-remove-bg) ",
    "data-[level=error]:bg-(--code-block-error-bg) data-[level=warning]:bg-(--code-block-warning-bg) ",
    "data-[level=info]:bg-(--code-block-info-bg) data-[selected]:bg-accent ",
    "[[data-selectable]_&]:data-[active]:bg-muted/40 data-[diff]:after:absolute data-[diff]:after:z-20 ",
    "data-[diff]:after:left-0 data-[diff]:after:w-(--code-block-padding) data-[diff]:after:text-center ",
    "[[data-code-line-numbers]_&]:data-[diff]:after:-left-(--code-block-gutter-gap) ",
    "[[data-code-line-numbers]_&]:data-[diff]:after:w-(--code-block-gutter-gap) ",
    "data-[diff]:after:select-none data-[diff=add]:after:text-success ",
    "data-[diff=remove]:after:text-destructive data-[diff=add]:after:content-['+'] ",
    "data-[diff=remove]:after:content-['-'] data-[blurred]:opacity-40 data-[blurred]:blur-[1.5px] ",
    "data-[blurred]:transition-[opacity,filter] group-hover/code-block:data-[blurred]:opacity-100 ",
    "group-hover/code-block:data-[blurred]:blur-none [[data-streaming]_&]:animate-in ",
    "[[data-streaming]_&]:fade-in-0 [[data-streaming]_&]:slide-in-from-bottom-1 ",
    "[[data-streaming]_&]:duration-150 [[data-streaming]_&]:ease-out motion-reduce:animate-none",
);
