import { useCallback, useEffect, useMemo, useState } from 'react';
import Layout from '../components/Layout';
import { BACKGROUNDS, SPECIES_HUE, api, fitScale, query, type Catalog, type Settings } from '../lib/trees';

interface Props {
    catalog: Catalog;
    initial: Settings;
}

/** Whole-number zoom so the hero image fills the width with crisp pixels. */
function heroGeometry() {
    const vw = typeof window === 'undefined' ? 1280 : document.documentElement.clientWidth;
    const scale = Math.min(10, Math.max(3, Math.round(vw / 160)));
    const w = Math.min(400, Math.floor(vw / scale));
    const h = vw < 600 ? 84 : Math.round(w * 0.42);
    return { scale, w, h, css: w * scale };
}

export default function Studio({ catalog, initial }: Props) {
    const [s, setS] = useState<Settings>(initial);
    const [hero, setHero] = useState(heroGeometry);
    const [box, setBox] = useState(() => (typeof window !== 'undefined' && window.innerWidth < 700 ? 300 : 448));
    const set = useCallback((patch: Partial<Settings>) => setS((prev) => ({ ...prev, ...patch })), []);

    useEffect(() => {
        const onResize = () => {
            setHero(heroGeometry());
            setBox(window.innerWidth < 700 ? Math.min(340, window.innerWidth - 48) : 448);
        };
        window.addEventListener('resize', onResize);
        return () => window.removeEventListener('resize', onResize);
    }, []);

    useEffect(() => {
        window.history.replaceState(null, '', `/?${query(s)}`);
    }, [s]);

    const roll = useCallback(() => set({ seed: Math.floor(Math.random() * 1_000_000) }), [set]);

    useEffect(() => {
        const onKey = (e: KeyboardEvent) => {
            const tag = (e.target as HTMLElement).tagName;
            if (tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA') return;
            if (e.key === ' ') {
                e.preventDefault();
                roll();
            }
            if (e.key === 'ArrowRight') setS((p) => ({ ...p, seed: p.seed + 1 }));
            if (e.key === 'ArrowLeft') setS((p) => ({ ...p, seed: Math.max(0, p.seed - 1) }));
        };
        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    }, [roll]);

    const zoom = fitScale(s.size, box);
    const px = s.size * zoom;
    const [copied, setCopied] = useState(false);
    const pal = useMemo(
        () => catalog.palettes.find((p) => p.id === s.palette) ?? catalog.palettes[0],
        [catalog, s.palette],
    );
    const heroUrl = `/api/forest.png?species=all&seed=${s.seed}&palette=${s.palette}&w=${hero.w}&h=${hero.h}&scale=${hero.scale}&bloom=${s.bloom}&dither=${Number(s.dither)}`;

    const copyLink = async () => {
        await navigator.clipboard?.writeText(`${window.location.origin}/?${query(s)}`);
        setCopied(true);
        setTimeout(() => setCopied(false), 1500);
    };

    return (
        <Layout title="Tree Gen: pixel tree art generator">
            <section className="hero" aria-labelledby="h1">
                <img
                    className="pixel hero-img"
                    src={heroUrl}
                    width={hero.css}
                    height={hero.h * hero.scale}
                    alt={`A grove of pixel trees in the ${pal.label} palette: oak, pine, palm, birch, willow, acacia, snag, bush and saguaro`}
                    fetchPriority="high"
                />
                <div className="hero-text">
                    <h1 id="h1">Grow a pixel tree from a seed.</h1>
                    <p>
                        Nine species and eight palettes, drawn by a Rust server in a few milliseconds. Download PNG, SVG
                        or a plain JSON grid for your game.
                    </p>
                    <div className="hero-links" role="list">
                        {catalog.species.map((sp) => (
                            <button
                                key={sp.id}
                                role="listitem"
                                className="dot"
                                style={{ ['--hue' as string]: SPECIES_HUE[sp.id] }}
                                onClick={() => {
                                    set({ species: sp.id });
                                    document.getElementById('studio')?.scrollIntoView({ behavior: 'smooth' });
                                }}
                            >
                                {sp.label}
                            </button>
                        ))}
                    </div>
                </div>
            </section>

            <main id="studio" className="studio">
                <div className="stage">
                    <div className="preview" style={{ width: px + 32 }}>
                        <img
                            className="pixel"
                            src={api('tree.png', s, { scale: zoom })}
                            width={px}
                            height={px}
                            alt={`${s.species} tree, seed ${s.seed}, ${pal.label} palette`}
                        />
                    </div>
                    <div className="row">
                        <button className="btn primary" onClick={roll}>
                            Roll seed
                        </button>
                        <button
                            className="btn"
                            aria-label="Previous seed"
                            onClick={() => set({ seed: Math.max(0, s.seed - 1) })}
                        >
                            ‹
                        </button>
                        <label className="seed">
                            <span>Seed</span>
                            <input
                                type="number"
                                inputMode="numeric"
                                min={0}
                                value={s.seed}
                                onChange={(e) => set({ seed: Math.max(0, Math.floor(Number(e.target.value) || 0)) })}
                            />
                        </label>
                        <button className="btn" aria-label="Next seed" onClick={() => set({ seed: s.seed + 1 })}>
                            ›
                        </button>
                    </div>
                    <p className="hint">Space rolls a new seed. Left and right arrows step through seeds.</p>
                    <div className="downloads">
                        <a
                            className="btn"
                            href={api('tree.png', s, { scale: 1 })}
                            download={`${s.species}-${s.seed}.png`}
                        >
                            PNG {s.size}px
                        </a>
                        <a
                            className="btn"
                            href={api('tree.png', s, { scale: 8 })}
                            download={`${s.species}-${s.seed}@8x.png`}
                        >
                            PNG 8×
                        </a>
                        <a className="btn" href={api('tree.svg', s)} download={`${s.species}-${s.seed}.svg`}>
                            SVG
                        </a>
                        <a className="btn" href={api('tree.json', s)} target="_blank" rel="noreferrer">
                            JSON
                        </a>
                        <a
                            className="btn"
                            href={api('sheet.png', s, { species: s.species, cols: 6, rows: 4, scale: 4 })}
                            download={`${s.species}-sheet.png`}
                        >
                            Sheet
                        </a>
                        <button className="btn" onClick={copyLink}>
                            {copied ? 'Copied' : 'Copy link'}
                        </button>
                    </div>
                </div>

                <div className="controls">
                    <fieldset>
                        <legend>Species</legend>
                        <div className="species">
                            {catalog.species.map((sp) => (
                                <button
                                    key={sp.id}
                                    className="chip"
                                    aria-pressed={s.species === sp.id}
                                    style={{ ['--hue' as string]: SPECIES_HUE[sp.id] }}
                                    onClick={() => set({ species: sp.id })}
                                >
                                    <img
                                        className="pixel"
                                        loading="lazy"
                                        src={`/api/tree.png?species=${sp.id}&seed=${s.seed}&palette=${s.palette}&size=32&scale=2&shadow=0&outline=${Number(s.outline)}&dither=${Number(s.dither)}`}
                                        width={64}
                                        height={64}
                                        alt=""
                                    />
                                    <span>{sp.label}</span>
                                </button>
                            ))}
                        </div>
                    </fieldset>

                    <fieldset>
                        <legend>Palette</legend>
                        <div className="palettes">
                            {catalog.palettes.map((p) => (
                                <button
                                    key={p.id}
                                    className="swatch"
                                    aria-pressed={s.palette === p.id}
                                    onClick={() => set({ palette: p.id })}
                                >
                                    <span className="bars" aria-hidden="true">
                                        {[...p.leaf, ...p.trunk.slice(1), p.accent].map((c, i) => (
                                            <i key={i} style={{ background: c }} />
                                        ))}
                                    </span>
                                    <span>{p.label}</span>
                                </button>
                            ))}
                        </div>
                    </fieldset>

                    <fieldset>
                        <legend>Size (pixels)</legend>
                        <div className="seg">
                            {catalog.sizes.map((n) => (
                                <button key={n} aria-pressed={s.size === n} onClick={() => set({ size: n })}>
                                    {n}
                                </button>
                            ))}
                        </div>
                    </fieldset>

                    <fieldset>
                        <legend>Look</legend>
                        <div className="toggles">
                            {(['outline', 'shadow', 'dither'] as const).map((k) => (
                                <label key={k} className="toggle">
                                    <input
                                        type="checkbox"
                                        checked={s[k]}
                                        onChange={(e) => set({ [k]: e.target.checked })}
                                    />
                                    <span>{k[0].toUpperCase() + k.slice(1)}</span>
                                </label>
                            ))}
                        </div>
                        <label className="slider">
                            <span>
                                Blossom <b>{s.bloom}%</b>
                            </span>
                            <input
                                type="range"
                                min={0}
                                max={100}
                                step={5}
                                value={s.bloom}
                                onChange={(e) => set({ bloom: Number(e.target.value) })}
                            />
                        </label>
                        <div className="seg" role="group" aria-label="Background">
                            {BACKGROUNDS.map((b) => (
                                <button key={b.id} aria-pressed={s.bg === b.id} onClick={() => set({ bg: b.id })}>
                                    {b.label}
                                </button>
                            ))}
                        </div>
                    </fieldset>
                </div>

                <section className="variants" aria-label="Neighbouring seeds">
                    <h2>Nearby seeds</h2>
                    <div className="vgrid">
                        {Array.from({ length: 8 }, (_, i) => s.seed + i + 1).map((seed) => (
                            <button
                                key={seed}
                                className="vtile"
                                onClick={() => set({ seed })}
                                aria-label={`Use seed ${seed}`}
                            >
                                <img
                                    className="pixel"
                                    loading="lazy"
                                    src={api(
                                        'tree.png',
                                        { ...s, seed, bg: s.bg },
                                        { scale: Math.max(1, Math.floor(96 / s.size)) },
                                    )}
                                    width={s.size * Math.max(1, Math.floor(96 / s.size))}
                                    height={s.size * Math.max(1, Math.floor(96 / s.size))}
                                    alt=""
                                />
                                <span>{seed}</span>
                            </button>
                        ))}
                    </div>
                </section>
            </main>
        </Layout>
    );
}
