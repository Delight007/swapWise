import type { ReactNode } from "react";
export function Button({
  children,
  href,
  className = "",
  variant = "primary",
  ...props
}: {
  children: ReactNode;
  href?: string;
  className?: string;
  variant?: "primary" | "outline" | "ghost";
  onClick?: () => void;
  type?: "button" | "submit";
}) {
  const cls = `btn ${variant === "primary" ? "btn-primary" : variant === "outline" ? "btn-outline" : "btn-ghost"} ${className}`;
  return href ? (
    <a href={href} className={cls}>
      {children}
    </a>
  ) : (
    <button className={cls} {...props}>
      {children}
    </button>
  );
}
export function Card({ children, className = "" }: { children: ReactNode; className?: string }) {
  return <div className={`panel ${className}`}>{children}</div>;
}
export function SectionTitle({
  eyebrow,
  title,
  description,
}: {
  eyebrow?: string;
  title: string;
  description?: string;
}) {
  return (
    <div className="mb-7">
      <div className="text-[11px] font-semibold uppercase tracking-[.16em] text-blue-600">
        {eyebrow}
      </div>
      <h1 className="mt-2 text-2xl font-bold tracking-tight md:text-3xl">{title}</h1>
      {description && <p className="mt-2 text-sm text-slate-500">{description}</p>}
    </div>
  );
}
