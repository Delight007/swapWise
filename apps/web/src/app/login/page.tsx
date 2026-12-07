"use client";

import Link from "next/link";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { z } from "zod";
import { toast } from "sonner";
import { Compass } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Field, Input } from "@/components/ui/input";
import { Logo } from "@/components/layout/sidebar";

const schema = z.object({
  email: z.string().email("Enter a valid email address"),
  password: z.string().min(8, "Password must be at least 8 characters"),
  remember: z.boolean().optional(),
});
type FormValues = z.infer<typeof schema>;

export default function LoginPage() {
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
  } = useForm<FormValues>({ resolver: zodResolver(schema) });

  const onSubmit = async () => {
    // Auth provider not yet implemented (open decision #1) — do not fake it.
    toast.info("Authentication is not available yet. This is a UI foundation.");
  };

  return (
    <div className="grid min-h-screen lg:grid-cols-2">
      {/* Form side */}
      <div className="flex flex-col justify-center bg-sw-bg px-6 py-12 sm:px-12">
        <div className="mx-auto w-full max-w-sm">
          <Logo />
          <h1 className="mt-8 text-2xl font-bold tracking-tight text-sw-ink">Welcome back</h1>
          <p className="mt-2 text-sm text-sw-muted">
            Sign in to save reports and manage your watchlist.
          </p>

          <form onSubmit={handleSubmit(onSubmit)} className="mt-8 space-y-4" noValidate>
            <Field label="Email" htmlFor="email" error={errors.email?.message}>
              <Input
                id="email"
                type="email"
                autoComplete="email"
                aria-invalid={!!errors.email}
                {...register("email")}
              />
            </Field>
            <Field label="Password" htmlFor="password" error={errors.password?.message}>
              <Input
                id="password"
                type="password"
                autoComplete="current-password"
                aria-invalid={!!errors.password}
                {...register("password")}
              />
            </Field>
            <div className="flex items-center justify-between text-sm">
              <label className="flex items-center gap-2 text-sw-muted">
                <input
                  type="checkbox"
                  className="h-4 w-4 accent-sw-primary"
                  {...register("remember")}
                />
                Remember me
              </label>
              <Link href="/login" className="text-sw-primary hover:underline">
                Forgot password?
              </Link>
            </div>
            <Button type="submit" className="w-full" loading={isSubmitting}>
              Sign in
            </Button>
          </form>

          <p className="mt-6 text-center text-sm text-sw-muted">
            No account?{" "}
            <Link href="/signup" className="font-medium text-sw-primary hover:underline">
              Create one
            </Link>
          </p>
        </div>
      </div>

      {/* Branded visual side */}
      <div className="relative hidden bg-sw-primary lg:flex lg:items-center lg:justify-center">
        <div className="max-w-md px-12 text-center text-white">
          <Compass className="mx-auto h-12 w-12 opacity-90" aria-hidden />
          <h2 className="mt-6 text-3xl font-bold tracking-tight">Research before you trade.</h2>
          <p className="mt-4 text-white/80">
            Every report shows its sources, timestamps and data quality — so you always know what
            you&apos;re looking at.
          </p>
        </div>
      </div>
    </div>
  );
}
