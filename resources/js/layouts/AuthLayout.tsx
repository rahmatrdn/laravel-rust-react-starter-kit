import { Head, Link, usePage } from '@inertiajs/react';
import { ShieldCheck } from 'lucide-react';
import type { ReactNode } from 'react';

import { Toaster, useFlashToast } from '../components/ui/toast';

interface AuthLayoutProps {
    title: string;
    subtitle: string;
    children: ReactNode;
}

interface SharedPageProps {
    name?: string;
    [key: string]: unknown;
}

export default function AuthLayout({ title, subtitle, children }: AuthLayoutProps) {
    const page = usePage<SharedPageProps>();
    const appName = typeof page.props.name === 'string' && page.props.name ? page.props.name : 'Admin Panel';

    useFlashToast();

    return (
        <>
            <Head title={title} />

            <div className="flex min-h-screen flex-col items-center justify-center bg-muted/30 px-4 py-12 text-foreground">
                <div className="w-full max-w-md">
                    <div className="mb-8 flex flex-col items-center text-center">
                        <Link href="/login" className="flex items-center gap-2.5 font-semibold">
                            <span className="flex size-10 items-center justify-center rounded-xl bg-primary text-primary-foreground shadow-xs">
                                <ShieldCheck className="size-5" />
                            </span>
                            <span className="text-xl tracking-tight">{appName}</span>
                        </Link>
                        <h1 className="mt-5 text-2xl font-semibold tracking-tight">{title}</h1>
                        <p className="mt-1 text-sm text-muted-foreground">{subtitle}</p>
                    </div>

                    <div className="rounded-xl border border-border bg-card p-6 shadow-xs sm:p-8">{children}</div>
                </div>
            </div>

            <Toaster />
        </>
    );
}
