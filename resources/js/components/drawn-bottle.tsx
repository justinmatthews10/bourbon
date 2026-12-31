import { useId, type ReactNode } from 'react';

import { figures, FigureStopper, type Area } from '@/components/bottle-figures';
import { edgeToEdge, RunningHorse, scenes } from '@/components/bottle-scenes';
import type { BottleLook, Figure, Shape } from '@/lib/bottles/look';
import { gold } from '@/lib/bottles/look';
import { bottleWords, fitLines } from '@/lib/bottles/words';
import type { Product } from '@/types';

/** `neck` is where the glass starts: how far down, and how wide. `label` is x, y, width and height. */
const shapes: Record<Shape, { glass: string; neck: [number, number]; label: [number, number, number, number] }> = {
    tall: {
        glass: 'M49 28h22v26c2 11 34 13 34 38v92q0 12-12 12H27q-12 0-12-12V92c0-25 32-27 34-38z',
        neck: [28, 22],
        label: [15, 98, 90, 78],
    },
    round: {
        glass: 'M47 40h26v28c25 7 39 32 39 58 0 28-13 52-20 70H28c-7-18-20-42-20-70 0-26 14-51 39-58z',
        neck: [40, 26],
        label: [8, 116, 104, 42],
    },
    squat: {
        glass: 'M49 28h22v36c4 12 37 12 37 38v80q0 14-14 14H26q-14 0-14-14v-80c0-26 33-26 37-38z',
        neck: [28, 22],
        label: [12, 118, 96, 56],
    },
    flask: {
        glass: 'M50 28h20v28c4 9 44 7 44 41v84q0 15-16 15H22q-16 0-16-15V97c0-34 40-32 44-41z',
        neck: [28, 20],
        label: [6, 98, 108, 72],
    },
    slim: {
        glass: 'M50 30h20v24c3 9 28 9 30 32v98q0 12-12 12H32q-12 0-12-12V86c2-23 27-23 30-32z',
        neck: [30, 20],
        label: [20, 92, 80, 82],
    },
    square: {
        glass: 'M48 28h24v30c1 8 6 10 14 12 14 3 20 6 20 16v98q0 12-12 12H26q-12 0-12-12V86c0-10 6-13 20-16 8-2 13-4 14-12z',
        neck: [28, 24],
        label: [14, 90, 92, 88],
    },
    decanter: {
        glass: 'M47 60h26v38c0 14 3 22 12 27 13 6 29 5 31 22v31c0 8-4 9-5 14q-1 4-9 4H18q-8 0-9-4c-1-5-5-6-5-14v-31c2-17 18-16 31-22 9-5 12-13 12-27z',
        neck: [60, 26],
        label: [4, 134, 112, 52],
    },
    cylinder: {
        glass: 'M50 28h20v26c1 12 22 12 22 34v98q0 10-10 10H38q-10 0-10-10V88c0-22 21-22 22-34z',
        neck: [28, 20],
        label: [28, 96, 64, 80],
    },
    long: {
        glass: 'M51 28h18v40c1 14 19 14 19 36v82q0 10-10 10H42q-10 0-10-10v-82c0-22 18-22 19-36z',
        neck: [28, 18],
        label: [32, 110, 56, 70],
    },
    'pot-still': {
        glass: 'M52 28h16v62c2 22 42 34 44 68 1 20-2 38-14 38H22c-12 0-15-18-14-38 2-34 42-46 44-68z',
        neck: [28, 16],
        label: [10, 138, 100, 44],
    },
    dumpy: {
        glass: 'M49 40h22v24c2 12 37 10 37 36v82q0 14-14 14H26q-14 0-14-14v-82c0-26 35-24 37-36z',
        neck: [40, 22],
        label: [12, 106, 96, 70],
    },
    apothecary: {
        glass: 'M45 46h30v20c3 7 25 7 25 24v94q0 12-12 12H32q-12 0-12-12V90c0-17 22-17 25-24z',
        neck: [46, 30],
        label: [20, 102, 80, 74],
    },
    faceted: {
        glass: 'M47 46h26v20c8 6 37 12 38 40l-3 74q-1 16-14 16H26q-13 0-14-16l-3-74c1-28 30-34 38-40z',
        neck: [46, 26],
        label: [10, 108, 100, 58],
    },
    column: {
        glass: 'M50 28h20v28c1 6 24 4 24 16v118q0 6-6 6H32q-6 0-6-6V72c0-12 23-10 24-16z',
        neck: [28, 20],
        label: [26, 88, 68, 90],
    },
    tapered: {
        glass: 'M49 28h22v28c4 10 37 8 37 30l-9 98q-1 12-12 12H33q-11 0-12-12l-9-98c0-22 33-20 37-30z',
        neck: [28, 22],
        label: [14, 96, 92, 74],
    },
    pin: {
        glass: 'M51 28h18c0 14 4 20 4 32 0 16-4 20-2 30 3 16 21 26 21 56 0 20-6 34-12 46H40c-6-12-12-26-12-46 0-30 18-40 21-56 2-10-2-14-2-30 0-12 4-18 4-32z',
        neck: [28, 18],
        label: [26, 116, 68, 58],
    },
};

const WAX =
    'M45.500 8q0-5 5-5h19q5 0 5 5v52c1 6 8 8 9 15 1 5-5 5-6 0-1-4-4-5-5-2v18c0 5-6 5-6 0V80c0-3-4-3-4 0v26c0 5-7 5-7 0V80c-1-3-4-2-4 1v8c0 5-6 5-6 0v-9c-1-3-4-1-5 3-2 5-7 3-5-2 2-7 10-10 11-19z';

interface HorseProps {
    y: number;
    width: number;
    color: string;
    paper: string;
    ink: string;
}

/** A rider on black wax, with paper round the neck and a tag. Never a copy of the real stopper. */
function Horse({ y, width, color, paper, ink }: HorseProps) {
    const x = 60 - width / 2;

    return (
        <>
            <rect x={x} y={y - 2} width={width} height="28" fill={paper} />
            <path d={`M${x} ${y + 22}L34 ${y + 40}`} stroke={ink} />
            <g transform={`rotate(-32 26 ${y + 48})`} stroke={ink}>
                <path d={`M11 ${y + 43}l5-5h22v22H16l-5-5z`} fill={paper} strokeWidth="0.500" />
                <path d={`M18 ${y + 46}h15M18 ${y + 52}h10`} strokeWidth="1.500" />
            </g>
            <path d={`M${x + 5} ${y + 10}h${width - 10}M${x + 8} ${y + 16}h${width - 16}`} stroke={ink} />
            <path d={`M40 ${y - 10}q20-6 40 0l2 9q-5 6-10 3-6 5-12 1-6 4-12 0-6 2-10-4z`} fill="#1d1715" />
            <g transform={`translate(32 ${y - 39}) scale(0.940)`}>
                <RunningHorse color={color} />
            </g>
        </>
    );
}

/** A standing caribou with wide antlers, on a round base. */
function Caribou({ y, width, color }: Pick<HorseProps, 'y' | 'width' | 'color'>) {
    return (
        <>
            <rect x={58 - width / 2} y={y - 7} width={width + 4} height="12" rx="3" fill={color} />
            <g transform={`translate(60 ${y - 6}) scale(0.920)`} fill={color} stroke={color}>
                <path
                    d="M-12-13l-2 13M-7-12l0 12M6-12l0 12M10-13l2 13"
                    strokeWidth="2.800"
                    strokeLinecap="round"
                    fill="none"
                />
                <path
                    d="M-15-20q1-4 7-4 7 1 12-1 3-2 5-8l3-4 4 0 7 4-1 3-6 0q0 8-3 14-1 5-5 5-9 1-17 0-5 0-6-4l-2-1z"
                    stroke="none"
                />
                <path
                    d="M13-36q-4-3-10-4-7-2-7-12M2-40q-6 1-10-3M-3-45l-6-2M14-37q0-6 4-9 5-4 3-11M18-46q5 0 7-5M15-41l-3-6"
                    strokeWidth="1.900"
                    strokeLinecap="round"
                    fill="none"
                />
            </g>
        </>
    );
}

function Stopper({ look: { shape, top, topColor, paper, ink } }: { look: BottleLook }) {
    const [y, width] = shapes[shape].neck;
    const x = 60 - width / 2;

    switch (top) {
        case 'cap':
            return <rect x={x - 2} y={y - 24} width={width + 4} height="30" rx="3" fill={topColor} />;
        case 'foil':
            return <rect x={x - 1.5} y={y - 22} width={width + 3} height="46" rx="3" fill={topColor} />;
        case 'cork':
            return (
                <>
                    <rect x={x - 5} y={y - 22} width={width + 10} height="17" rx="3" fill={topColor} />
                    <rect x={x + 1} y={y - 5} width={width - 2} height="6" fill="#d8b98b" />
                </>
            );
        case 'ball':
            return (
                <>
                    <circle cx="60" cy={y - 13} r={width / 2 + 2} fill={topColor} />
                    <rect x={x - 2} y={y - 4} width={width + 4} height="8" rx="2" fill={topColor} />
                </>
            );
        case 'wax':
            return <path d={WAX} transform={`translate(0 ${y - 28})`} fill={topColor} />;
        case 'dip': {
            const [left, wide] = [x - 2, width + 4];
            const third = wide / 3;

            return (
                <path
                    d={`M${left} ${y - 16}q0-5 5-5h${wide - 10}q5 0 5 5v44q-${third / 2} 9-${third} 0-${third / 2} 14-${third} 2-${third / 2} 6-${third}-2z`}
                    fill={topColor}
                />
            );
        }
        case 'ribbon':
            return (
                <>
                    <rect x={x - 5} y={y - 22} width={width + 10} height="20" rx="5" fill={topColor} />
                    <rect x={x - 5} y={y - 2} width={width + 10} height="6" rx="2" fill="#e3d8c6" />
                    <path d={`M52 ${y - 22}h16v72l-4-3-4 3-4-3-4 3z`} fill={paper} />
                    <circle cx="60" cy={y + 34} r="11" fill="#17171b" stroke={paper} strokeWidth="2.500" />
                    <circle cx="60" cy={y + 34} r="6" fill="none" stroke={gold} />
                </>
            );
        case 'hog':
            return (
                <g fill={topColor}>
                    <rect x={x - 4} y={y - 8} width={width + 8} height="10" rx="2" />
                    <path
                        d={`M42 ${y - 17}l-5 1v-6l4-2 2-5 5 3q12-5 22 1 6 0 6 7-1 5-4 6v5h-5v-4H54v4h-5v-6z`}
                        strokeLinejoin="round"
                    />
                </g>
            );
        case 'eagle':
            return (
                <g fill={topColor} strokeLinejoin="round">
                    <rect x={x - 3} y={y - 7} width={width + 6} height="10" rx="2" />
                    <path
                        d={`M56 ${y - 7}l-2-12Q40 ${y - 24} 34 ${y - 46}q14 5 20 17 1-9 9-9l5 4-4 2q10-10 22-14-4 22-20 27l-2 12z`}
                    />
                </g>
            );
        case 'caribou':
            return <Caribou y={y} width={width} color={topColor} />;
        case 'horse':
            return <Horse y={y} width={width} color={topColor} paper={paper} ink={ink} />;
    }
}

interface Paper {
    drawn: ReactNode;
    words: Area;
}

/** `over` is how far the top bends up. */
function framed({ x, y, width, height }: Area, over: number, paper: string, ink: string): Paper {
    const around = width < 85 ? 2 : 6;
    const [left, right, bottom] = [x + around, x + width - around, y + height];
    const frame = (gap: number) =>
        `M${left + gap} ${bottom - gap}V${y + over / 2 + gap}Q60 ${y - over / 2 + gap} ${right - gap} ${y + over / 2 + gap}V${bottom - gap}z`;

    return {
        drawn: (
            <>
                <path d={frame(0)} fill={paper} />
                <path d={frame(3)} fill="none" stroke={ink} strokeWidth="1.300" />
            </>
        ),
        words: { x: left + 5, y: y + 8, width: right - left - 10, height: height - 14 },
    };
}

function oval({ y, width, height }: Area, paper: string, ink: string): Paper {
    const [rx, ry, middle] = [width / 2 - 5, Math.min(height / 2, 34), y + height / 2];

    return {
        drawn: <ellipse cx="60" cy={middle} rx={rx} ry={ry} fill={paper} stroke={ink} strokeWidth="1.300" />,
        words: { x: 60 - rx * 0.75, y: middle - ry * 0.7, width: rx * 1.5, height: ry * 1.4 },
    };
}

/** The label's paper, and the part of it that has room for words. */
function paperOn({ shape, label, paper, ink }: BottleLook): Paper {
    const [x, y, width, height] = shapes[shape].label;
    const all = { x, y, width, height };
    const inset = width < 85 ? 3 : 7;
    const inside = { x: x + inset, y: y + 4, width: width - inset * 2, height: height - 8 };

    switch (label) {
        case 'band':
            return { drawn: <rect {...all} fill={paper} />, words: inside };
        case 'full':
            return {
                drawn: <rect x={x} y={y - 6} width={width} height={height + 14} fill={paper} />,
                words: { ...inside, y: y + 2, height: height - 4 },
            };
        case 'torn': {
            const waves = Math.ceil(width / 14);

            return {
                drawn: (
                    <path
                        d={`M${x} ${y}${'q3.500-3 7 0t7 0'.repeat(waves)}V${y + height}${'q-3.500 3-7 0t-7 0'.repeat(waves)}z`}
                        fill={paper}
                    />
                ),
                words: inside,
            };
        }
        case 'panel':
            return framed(all, 0, paper, ink);
        case 'arch':
            return framed(all, 14, paper, ink);
        case 'oval':
            return oval(all, paper, ink);
        case 'printed':
            return { drawn: null, words: inside };
        case 'strip':
            return {
                drawn: <rect x={x} y={y + height * 0.5} width={width} height={height * 0.5} fill={paper} />,
                words: { ...inside, y: y + height * 0.5 + 3, height: height * 0.5 - 6 },
            };
        case 'slanted':
            return {
                drawn: (
                    <path
                        d={`M${x} ${y + height * 0.38}L${x + width} ${y}V${y + height * 0.62}L${x} ${y + height}z`}
                        fill={paper}
                        stroke={ink}
                    />
                ),
                words: { ...inside, y: y + height * 0.2, height: height * 0.6 },
            };
    }
}

/** The top of the label holds the picture, and the words get what's left. */
function withScene({ words, drawn }: Paper, look: BottleLook): Paper {
    if (!look.scene) return { words, drawn };
    const height = words.height * 0.56;

    return {
        drawn: (
            <>
                {drawn}
                <svg
                    {...words}
                    height={height}
                    viewBox="0 0 90 40"
                    preserveAspectRatio={`xMidYMid ${edgeToEdge.has(look.scene) ? 'slice' : 'meet'}`}
                >
                    {scenes[look.scene](look)}
                </svg>
            </>
        ),
        words: { ...words, y: words.y + height + 2, height: words.height - height - 2 },
    };
}

/** Where words are too small to read, bars stand in for them. */
function Bars({ area: { x, y, width, height }, ink }: { area: Area; ink: string }) {
    const [middle, thick] = [y + height / 2, Math.min(8, height / 4)];

    return (
        <g stroke={ink}>
            <path d={`M${x + width * 0.08} ${middle - thick * 0.7}h${width * 0.84}`} strokeWidth={thick} />
            <path d={`M${x + width * 0.22} ${middle + thick * 0.95}h${width * 0.56}`} strokeWidth={thick * 0.6} />
        </g>
    );
}

function Words({ product, area, ink }: { product: Product; area: Area; ink: string }) {
    const { lines, height } = fitLines(bottleWords(product), area.width, area.height);
    const top = area.y + (area.height - height) / 2;

    return (
        <g fill={ink} textAnchor="middle" className="font-display font-medium">
            {lines.map(({ text, size, bottom }) => (
                <text key={bottom} x={area.x + area.width / 2} y={top + bottom} fontSize={size}>
                    {text}
                </text>
            ))}
        </g>
    );
}

interface DrawnBottleProps {
    product: Product;
    look: BottleLook;
    small: boolean;
    /** Without whiskey in it. */
    empty?: boolean;
    className?: string;
}

/** A bottle in the shape of something else, with its name on it. */
function DrawnFigure({
    product,
    look,
    figure,
    small,
    empty = false,
    className,
}: DrawnBottleProps & { figure: Figure }) {
    const id = useId();
    const ink = empty ? 'var(--bottle-ink)' : look.ink;
    const { outline, behind, details, stopper, words } = figures[figure];

    return (
        <svg
            aria-hidden="true"
            data-testid="bottle-illustration"
            data-look={figure}
            viewBox="0 0 120 200"
            className={className}
        >
            <clipPath id={id}>
                <path d={outline} />
            </clipPath>
            <linearGradient id={`${id}-round`}>
                <stop offset="0" stopOpacity="0.280" />
                <stop offset="0.300" stopOpacity="0" />
                <stop offset="0.750" stopOpacity="0" />
                <stop offset="1" stopOpacity="0.320" />
            </linearGradient>
            <g className="stroke-(--bottle-edge)" strokeWidth={small ? 2 : 1} strokeLinejoin="round">
                {behind?.(look)}
                <FigureStopper at={stopper} color={look.topColor} />
                <path d={outline} strokeWidth={small ? 5 : 2.4} />
            </g>
            <path d={outline} fill={empty ? 'var(--bottle-empty)' : look.whiskey} />
            <g clipPath={`url(#${id})`}>
                {/* Clear glass, with only a trace of what's painted on it. */}
                <g opacity={empty ? 0.35 : undefined}>{details(look)}</g>
                <rect width="120" height="200" fill={`url(#${id}-round)`} />
            </g>
            {small ? <Bars area={words} ink={ink} /> : <Words product={product} area={words} ink={ink} />}
        </svg>
    );
}

/**
 * Our own drawing of a real bottle: its shape, stopper and colors, with the name in our lettering. Never a copy of a logo
 * or a label's art. Hidden from screen readers: the name is beside it.
 */
export function DrawnBottle(props: DrawnBottleProps) {
    const { figure } = props.look;

    return figure ? <DrawnFigure {...props} figure={figure} /> : <DrawnGlass {...props} />;
}

function DrawnGlass({ product, look, small, empty = false, className }: DrawnBottleProps) {
    const id = useId();
    const { glass } = shapes[look.shape];
    const { drawn, words } = withScene(paperOn(look), look);
    // Pale letters printed on the glass itself would be lost without whiskey behind them.
    const ink = empty && look.label === 'printed' ? 'var(--bottle-ink)' : look.ink;
    const slant = look.label === 'slanted' ? `rotate(-20 60 ${words.y + words.height / 2})` : undefined;

    return (
        <svg
            aria-hidden="true"
            data-testid="bottle-illustration"
            data-look={look.shape}
            viewBox="0 0 120 200"
            className={className}
        >
            <clipPath id={id}>
                <path d={glass} />
            </clipPath>
            <linearGradient id={`${id}-round`}>
                <stop offset="0.050" stopOpacity="0.450" />
                <stop offset="0.300" stopOpacity="0.050" />
                <stop offset="0.420" stopColor="#fff" stopOpacity="0.140" />
                <stop offset="0.650" stopOpacity="0" />
                <stop offset="0.950" stopOpacity="0.450" />
            </linearGradient>
            <g className="stroke-(--bottle-edge)" strokeWidth={small ? 2.5 : 1.2} strokeLinejoin="round">
                <path d={glass} fill={empty ? 'var(--bottle-empty)' : look.whiskey} />
            </g>
            <g clipPath={`url(#${id})`}>
                {drawn}
                <rect width="120" height="200" fill={`url(#${id}-round)`} />
                <path d="M0 190h120v10H0z" className="fill-white" opacity="0.220" />
                <path d={glass} className="stroke-white" fill="none" strokeWidth="5" opacity="0.140" />
            </g>
            <g className="stroke-(--bottle-edge)" strokeWidth={small ? 1.5 : 0.8}>
                <Stopper look={look} />
            </g>
            <g transform={slant}>
                {small ? <Bars area={words} ink={ink} /> : <Words product={product} area={words} ink={ink} />}
            </g>
        </svg>
    );
}
