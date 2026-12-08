import { Link } from '@inertiajs/react';
import { useState } from 'react';
import Layout from '../components/Layout';
import { SPECIES_HUE, type Catalog } from '../lib/trees';

export default function Atlas({ catalog }: { catalog: Catalog }) {
    const [palette, setPalette] = useState(catalog.palettes[0].id);
    const seeds = [1, 2, 3, 4];
    return (
        <Layout title="Atlas · Tree Gen">
            <main className="page">
                <h1>Atlas</h1>
                <p className="lede">
                    Every species in every palette, four seeds each. Tap a tree to open it in the studio.
                </p>
                <div className="palettes" role="group" aria-label="Palette">
                    {catalog.palettes.map((p) => (
                        <button
                            key={p.id}
                            className="swatch"
                            aria-pressed={palette === p.id}
                            onClick={() => setPalette(p.id)}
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
                {catalog.species.map((sp) => (
                    <section key={sp.id} className="atlas-row" style={{ ['--hue' as string]: SPECIES_HUE[sp.id] }}>
                        <h2>{sp.label}</h2>
                        <div className="agrid">
                            {seeds.map((seed) => (
                                <Link
                                    key={seed}
                                    href={`/?species=${sp.id}&seed=${seed}&palette=${palette}`}
                                    className="atile"
                                >
                                    <img
                                        className="pixel"
                                        loading="lazy"
                                        src={`/api/tree.png?species=${sp.id}&seed=${seed}&palette=${palette}&size=32&scale=4&bg=sky`}
                                        width={128}
                                        height={128}
                                        alt={`${sp.label}, seed ${seed}, ${palette}`}
                                    />
                                </Link>
                            ))}
                        </div>
                    </section>
                ))}
            </main>
        </Layout>
    );
}
