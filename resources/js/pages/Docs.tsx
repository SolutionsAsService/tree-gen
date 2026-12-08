import Layout from '../components/Layout';
import type { Catalog } from '../lib/trees';

const PARAMS: [string, string, string][] = [
    [
        'species',
        'oak',
        'oak, pine, palm, birch, willow, acacia, dead, bush, cactus. Sheets and forests take a comma list or all.',
    ],
    ['seed', '1', 'Any whole number. The same seed always draws the same tree.'],
    ['palette', 'meadow', 'meadow, autumn, tropical, frost, dusk, gameboy, candy, noir.'],
    ['size', '32', 'Canvas in pixels: 16, 24, 32, 48, 64 or 96.'],
    ['scale', '8', 'Whole-number zoom of the output image. Output is capped at 4096 pixels a side.'],
    ['outline, shadow, dither', '1', '0 turns the one-pixel outline, ground shadow or ordered dithering off.'],
    ['bloom', '0', '0 to 100: flowers or fruit scattered on the canopy.'],
    ['bg', 'none', 'none, sky, or six hex digits such as 0d1712.'],
    ['cols, rows', '6, 3', 'Sheet only. With several species, one column each and rows are variants.'],
    ['w, h', '160, 68', 'Forest only: scene size in pixels before scale.'],
];

const ENDPOINTS: [string, string][] = [
    ['/api/tree.png', 'One tree as a transparent PNG.'],
    ['/api/tree.svg', 'The same tree as run-length SVG paths, crisp at any size.'],
    ['/api/tree.json', 'A hex grid of palette slots plus the palette, for loading in an engine.'],
    ['/api/sheet.png', 'A grid of variants, a species per column or one species in every cell.'],
    ['/api/forest.png', 'A wide scene: sky, ground and three depths of trees.'],
    ['/api/catalog', 'Species, palettes and sizes as JSON.'],
];

export default function Docs({ catalog }: { catalog: Catalog }) {
    return (
        <Layout title="API · Tree Gen">
            <main className="page">
                <h1>API</h1>
                <p className="lede">
                    Plain GET requests, no key, no state. Responses are cached for a day because the same URL always
                    gives the same bytes.
                </p>
                <h2>Endpoints</h2>
                <dl className="defs">
                    {ENDPOINTS.map(([path, what]) => (
                        <div key={path}>
                            <dt>
                                <code>{path}</code>
                            </dt>
                            <dd>{what}</dd>
                        </div>
                    ))}
                </dl>
                <h2>Example</h2>
                <pre className="code">{`curl -o palm.png "https://<host>/api/tree.png?species=palm&seed=12&palette=tropical&size=48&scale=1"`}</pre>
                <img
                    className="pixel ex"
                    src="/api/tree.png?species=palm&seed=12&palette=tropical&size=48&scale=4&bg=sky"
                    width={192}
                    height={192}
                    alt="A palm tree in the tropical palette, seed 12"
                />
                <h2>Parameters</h2>
                <dl className="defs">
                    {PARAMS.map(([name, def, what]) => (
                        <div key={name}>
                            <dt>
                                <code>{name}</code> <small>default {def}</small>
                            </dt>
                            <dd>{what}</dd>
                        </div>
                    ))}
                </dl>
                <h2>JSON grid</h2>
                <p>
                    <code>rows</code> holds one string per pixel row. Each character is a hex slot: 0 empty, 1 outline,
                    2 to 4 trunk (dark to light), 5 to 8 leaf (dark to light), 9 accent, a to c pale bark, d shadow.{' '}
                    <code>slots</code> lists the {catalog.palettes.length > 0 ? 'hex colour of each slot' : 'colours'}{' '}
                    for the chosen palette.
                </p>
            </main>
        </Layout>
    );
}
