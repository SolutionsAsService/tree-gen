export interface Species {
    id: string;
    label: string;
}

export interface PaletteInfo {
    id: string;
    label: string;
    leaf: string[];
    trunk: string[];
    accent: string;
    sky: string[];
}

export interface Catalog {
    species: Species[];
    palettes: PaletteInfo[];
    sizes: number[];
}

export interface Settings {
    species: string;
    seed: number;
    palette: string;
    size: number;
    outline: boolean;
    shadow: boolean;
    dither: boolean;
    bloom: number;
    bg: string;
}

/** One hue per species, from the plant's own pigment, so the part is told apart by colour and by name. */
export const SPECIES_HUE: Record<string, string> = {
    oak: '#8bd450',
    pine: '#2bb3b3',
    palm: '#f2c230',
    birch: '#ece7cf',
    willow: '#4f9cff',
    acacia: '#ff9a3c',
    dead: '#c06bff',
    bush: '#ff5d8f',
    cactus: '#ff5a4d',
};

export const BACKGROUNDS = [
    { id: 'none', label: 'Clear' },
    { id: 'sky', label: 'Sky' },
    { id: '0d1712', label: 'Night' },
    { id: 'f4efe2', label: 'Paper' },
];

const flag = (v: boolean) => (v ? 1 : 0);

export function query(s: Settings, extra: Record<string, string | number> = {}): string {
    const p = new URLSearchParams({
        species: s.species,
        seed: String(s.seed),
        palette: s.palette,
        size: String(s.size),
        outline: String(flag(s.outline)),
        shadow: String(flag(s.shadow)),
        dither: String(flag(s.dither)),
        bloom: String(s.bloom),
        bg: s.bg,
    });
    for (const [k, v] of Object.entries(extra)) p.set(k, String(v));
    return p.toString();
}

export const api = (path: string, s: Settings, extra: Record<string, string | number> = {}) =>
    `/api/${path}?${query(s, extra)}`;

/** Largest whole-number zoom that fits the box. */
export const fitScale = (size: number, box: number) => Math.max(1, Math.floor(box / size));
