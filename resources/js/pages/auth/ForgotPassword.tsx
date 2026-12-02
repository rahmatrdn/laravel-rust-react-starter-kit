import { Form, Link } from '@inertiajs/react';
import { ArrowLeft, KeyRound } from 'lucide-react';

import { Button, buttonVariants } from '../../components/ui/button';
import AppLayout from '../../layouts/AppLayout';

export default function ForgotPassword() {
    return (
        <AppLayout title="Forgot Password">
            <div className="mx-auto max-w-2xl">
                <div className="mb-6">
                    <Link
                        href="/"
                        className="inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground"
                    >
                        <ArrowLeft className="size-4" />
                        Back to Dashboard
                    </Link>
                </div>

                <div className="rounded-xl border border-border bg-card p-6 shadow-xs">
                    <div className="flex items-start gap-3">
                        <span className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary ring-1 ring-primary/20">
                            <KeyRound className="size-5" />
                        </span>
                        <div>
                            <h2 className="text-lg font-semibold tracking-tight">Change Password</h2>
                            <p className="mt-1 text-sm text-muted-foreground">
                                Enter your current password and choose a new password for your account.
                            </p>
                        </div>
                    </div>

                    <Form action="/forgot-password" method="put" resetOnSuccess className="mt-6 flex flex-col gap-5">
                        {({ errors, processing }) => (
                            <>
                                <div className="flex flex-col gap-1.5">
                                    <label htmlFor="current_password" className="text-sm font-medium">
                                        Old Password
                                    </label>
                                    <input
                                        id="current_password"
                                        name="current_password"
                                        type="password"
                                        required
                                        autoFocus
                                        autoComplete="current-password"
                                        placeholder="Enter your current password"
                                        aria-invalid={Boolean(errors.current_password)}
                                        className="h-9 w-full rounded-lg border border-input bg-background px-3 text-sm outline-none focus:border-ring focus:ring-3 focus:ring-ring/30 aria-invalid:border-destructive aria-invalid:ring-destructive/20"
                                    />
                                    {errors.current_password && (
                                        <p className="text-xs text-destructive">{errors.current_password}</p>
                                    )}
                                </div>

                                <div className="flex flex-col gap-1.5">
                                    <label htmlFor="password" className="text-sm font-medium">
                                        New Password
                                    </label>
                                    <input
                                        id="password"
                                        name="password"
                                        type="password"
                                        required
                                        minLength={8}
                                        autoComplete="new-password"
                                        placeholder="Minimum 8 characters"
                                        aria-invalid={Boolean(errors.password)}
                                        className="h-9 w-full rounded-lg border border-input bg-background px-3 text-sm outline-none focus:border-ring focus:ring-3 focus:ring-ring/30 aria-invalid:border-destructive aria-invalid:ring-destructive/20"
                                    />
                                    {errors.password && <p className="text-xs text-destructive">{errors.password}</p>}
                                </div>

                                <div className="flex flex-col gap-1.5">
                                    <label htmlFor="password_confirmation" className="text-sm font-medium">
                                        Confirm New Password
                                    </label>
                                    <input
                                        id="password_confirmation"
                                        name="password_confirmation"
                                        type="password"
                                        required
                                        minLength={8}
                                        autoComplete="new-password"
                                        placeholder="Re-enter your new password"
                                        aria-invalid={Boolean(errors.password_confirmation)}
                                        className="h-9 w-full rounded-lg border border-input bg-background px-3 text-sm outline-none focus:border-ring focus:ring-3 focus:ring-ring/30 aria-invalid:border-destructive aria-invalid:ring-destructive/20"
                                    />
                                    {errors.password_confirmation && (
                                        <p className="text-xs text-destructive">{errors.password_confirmation}</p>
                                    )}
                                </div>

                                <div className="flex items-center justify-end gap-2.5 border-t border-border pt-5">
                                    <Link href="/" className={buttonVariants({ variant: 'outline' })}>
                                        Cancel
                                    </Link>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Updating...' : 'Update Password'}
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </div>
            </div>
        </AppLayout>
    );
}
