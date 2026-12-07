import { forwardRef, type InputHTMLAttributes, type TextareaHTMLAttributes } from "react";

import { cn } from "@/lib/utils";

const base =
  "w-full rounded-sw-md border border-sw-border bg-sw-surface px-3 text-sm text-sw-ink " +
  "placeholder:text-sw-faint transition-colors " +
  "focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-sw-primary " +
  "disabled:cursor-not-allowed disabled:bg-sw-surface-soft disabled:text-sw-faint " +
  "aria-[invalid=true]:border-sw-danger";

export const Input = forwardRef<HTMLInputElement, InputHTMLAttributes<HTMLInputElement>>(
  ({ className, ...props }, ref) => (
    <input ref={ref} className={cn(base, "h-10", className)} {...props} />
  ),
);
Input.displayName = "Input";

export const Textarea = forwardRef<
  HTMLTextAreaElement,
  TextareaHTMLAttributes<HTMLTextAreaElement>
>(({ className, ...props }, ref) => (
  <textarea ref={ref} className={cn(base, "min-h-24 py-2", className)} {...props} />
));
Textarea.displayName = "Textarea";

export function Field({
  label,
  htmlFor,
  error,
  hint,
  children,
}: {
  label: string;
  htmlFor?: string | undefined;
  error?: string | undefined;
  hint?: string | undefined;
  children: React.ReactNode;
}) {
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={htmlFor} className="text-sm font-medium text-sw-ink">
        {label}
      </label>
      {children}
      {hint && !error && <p className="text-xs text-sw-muted">{hint}</p>}
      {error && (
        <p className="text-xs text-sw-danger" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
