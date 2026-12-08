import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

const NAV = [
    { href: '/', label: 'Studio' },
    { href: '/atlas', label: 'Atlas' },
    { href: '/api-docs', label: 'API' },
];

export default function Layout({ title, children }: { title: string; children: ReactNode }) {
    const { url } = usePage();
    const path = url.split('?')[0];
    return (
        <>
            <Head title={title}>
                <meta
                    name="description"
                    content="Grow pixel-art trees from a seed: nine species, eight palettes, PNG, SVG and JSON, made by a Rust server."
                />
            </Head>
            <header className="bar">
                <Link href="/" className="logo" aria-label="Tree Gen home">
                    <img
                        src="/api/tree.png?species=pine&size=16&scale=2&seed=4&shadow=0"
                        alt=""
                        width={32}
                        height={32}
                    />
                    <span>TREE·GEN</span>
                </Link>
                <nav aria-label="Main">
                    {NAV.map((n) => (
                        <Link key={n.href} href={n.href} aria-current={path === n.href ? 'page' : undefined}>
                            {n.label}
                        </Link>
                    ))}
                </nav>
            </header>
            {children}
            <footer className="foot">
                <p>
                    Part of the{' '}
                    <a href="https://github.com/SolutionsAsService/shadw-gaming-master">SHADW gaming stack</a>. Every
                    image is drawn on request by a Rust server on{' '}
                    <a href="https://github.com/SolutionsAsService/laravel-rust">Laravel for Rust</a>. Same URL, same
                    tree.
                </p>
            </footer>
        </>
    );
}
