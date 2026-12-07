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

const schema = z
  .object({
    name: z.string().min(2, "Enter your name"),
    email: z.string().email("Enter a valid email address"),
    password: z.string().min(8, "Password must be at least 8 characters"),
    confirmPassword: z.string(),
  })
  .refine((v) => v.password === v.confirmPassword, {
    path: ["confirmPassword"],
    message: "Passwords do not match",
  });
type FormValues = z.infer<typeof schema>;

export default function SignupPage() {
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
  } = useForm<FormValues>({ resolver: zodResolver(schema) });

  const onSubmit = async () => {
    // Auth provider not yet implemented (open decision #1) — do not fake it.
    toast.info("Registration is not available yet. This is a UI foundation.");
  };

  return (
    <div className="grid min-h-screen lg:grid-cols-2">
      {/* Form side */}
      <div className="flex flex-col justify-center bg-sw-bg px-6 py-12 sm:px-12">
        <div className="mx-auto w-full max-w-sm">
          <Logo />
          <h1 className="mt-8 text-2xl font-bold tracking-tight text-sw-ink">
            Create your account
          </h1>
          <p className="mt-2 text-sm text-sw-muted">
            Save investigations and build your watchlist.
          </p>

          <form onSubmit={handleSubmit(onSubmit)} className="mt-8 space-y-4" noValidate>
            <Field label="Name" htmlFor="name" error={errors.name?.message}>
              <Input
                id="name"
                autoComplete="name"
                aria-invalid={!!errors.name}
                {...register("name")}
              />
            </Field>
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
                autoComplete="new-password"
                aria-invalid={!!errors.password}
                {...register("password")}
              />
            </Field>
            <Field
              label="Confirm password"
              htmlFor="confirmPassword"
              error={errors.confirmPassword?.message}
            >
              <Input
                id="confirmPassword"
                type="password"
                autoComplete="new-password"
                aria-invalid={!!errors.confirmPassword}
                {...register("confirmPassword")}
              />
            </Field>
            <Button type="submit" className="w-full" loading={isSubmitting}>
              Create account
            </Button>
          </form>

          <p className="mt-6 text-center text-sm text-sw-muted">
            Already have an account?{" "}
            <Link href="/login" className="font-medium text-sw-primary hover:underline">
              Sign in
            </Link>
          </p>
        </div>
      </div>

      {/* Branded visual side */}
      <div className="relative hidden bg-sw-primary lg:flex lg:items-center lg:justify-center">
        <div className="max-w-md px-12 text-center text-white">
          <Compass className="mx-auto h-12 w-12 opacity-90" aria-hidden />
          <h2 className="mt-6 text-3xl font-bold tracking-tight">Know what you&apos;re buying.</h2>
          <p className="mt-4 text-white/80">
            Join SwapWise to track tokens, revisit past research and catch up on your watchlist —
            all with transparent, sourced data.
          </p>
        </div>
      </div>
    </div>
  );
}
