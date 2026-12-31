import type { ReactNode } from 'react';

import type { BottleLook, Figure } from '@/lib/bottles/look';

export interface Area {
    x: number;
    y: number;
    width: number;
    height: number;
}

/** Everything in an outline turns clockwise, so where two parts overlap they join. */
const oval = (x: number, y: number, rx: number, ry: number) =>
    `M${x - rx} ${y}a${rx} ${ry} 0 1 1 ${rx * 2} 0a${rx} ${ry} 0 1 1 ${-rx * 2} 0z`;
const box = (x: number, y: number, width: number, height: number) => `M${x} ${y}h${width}v${height}h${-width}z`;

interface Drawn {
    /** The edge of the whole body. */
    outline: string;
    /** Behind the body, such as antlers. */
    behind?: (look: BottleLook) => ReactNode;
    details: (look: BottleLook) => ReactNode;
    /** The middle of the stopper's foot, and which way it leans. */
    stopper: [x: number, y: number, turn?: number];
    words: Area;
}

const Eye = ({ x, y, r = 2.6 }: { x: number; y: number; r?: number }) => (
    <>
        <circle cx={x} cy={y} r={r + 1.4} fill="#e9c46a" />
        <circle cx={x} cy={y} r={r} fill="#17120f" />
        <circle cx={x - r * 0.3} cy={y - r * 0.4} r={r * 0.35} fill="#fff" />
    </>
);

const TROUT =
    'M50 26C40 40 30 62 30 92c0 24 8 42 20 56-6 6-16 11-24 22q20 1 34-6 16 7 36 6c-8-11-18-16-24-22 12-14 18-34 18-56 0-28-12-52-22-66q-9-5-18 0z';
const PLAQUE = box(10, 172, 100, 24);

/** The plate under a figure that has no room for its name. */
const Plaque = ({ color, edge }: { color: string; edge: string }) => (
    <>
        <path d={PLAQUE} fill={color} />
        <path d="M13 175h94v18H13z" fill="none" stroke={edge} strokeWidth="1" />
    </>
);
const onPlaque: Area = { x: 16, y: 175, width: 88, height: 18 };

const spots = [
    [74, 58], [80, 72], [70, 74], [84, 88], [75, 90], [82, 104], [71, 106], [80, 120], [72, 126], [74, 140], [66, 50], [66, 142],
] as const; // prettier-ignore

const shingles = [80, 90, 100].map((y) => `M${26 - (y - 70) * 0.33} ${y}H${94 + (y - 70) * 0.33}`).join('');

export const figures: Record<Figure, Drawn> = {
    /** Leaping, with its mouth as the spout. */
    trout: {
        outline: TROUT + PLAQUE,
        stopper: [59, 26],
        words: onPlaque,
        behind: ({ whiskey }) => (
            <g fill={whiskey} strokeLinejoin="round">
                <path d="M86 74q18 4 20 22-10 2-17 10z" />
                <path d="M34 118q-16 4-18 18 12-2 22-4z" />
                <path d="M82 128q12 2 12 14-10-2-16-4z" />
            </g>
        ),
        details: ({ whiskey, paper, ink, topColor }) => (
            <>
                <path d="M50 26C40 40 30 62 30 92c0 24 8 42 20 56 0-18-8-36-8-56 0-26 6-48 14-68z" fill="#f3e7cf" />
                <path
                    d="M55 40c-6 16-9 34-9 52 0 22 5 42 12 60 6-18 6-38 5-60 0-20-1-36-8-52z"
                    fill={paper}
                    opacity="0.850"
                />
                <path d="M42 58q12 8 24 1" fill="none" stroke={ink} strokeWidth="1.600" />
                <Eye x={51} y={43} />
                <g fill="#2b2118">
                    {spots.map(([x, y]) => (
                        <circle key={`${x} ${y}`} cx={x} cy={y} r="2" />
                    ))}
                </g>
                <path d="M44 76q-14 8-13 22 10-3 17-13z" fill={whiskey} stroke={ink} strokeWidth="0.800" />
                <path d="M36 167l16-13M49 166l7-13M86 167l-17-13M72 166l-7-13" stroke={ink} strokeWidth="1" />
                <Plaque color={topColor} edge={paper} />
            </>
        ),
    },
    /** Standing, with the spout at its back end. */
    pig: {
        outline:
            oval(66, 116, 44, 33) +
            oval(28, 108, 21, 21) +
            box(3, 104, 14, 17) +
            box(34, 134, 15, 34) +
            box(82, 134, 15, 34) +
            'M20 92L18 70L38 84L38 96z',
        stopper: [103, 92, 38],
        words: { x: 40, y: 97, width: 58, height: 36 },
        details: ({ paper, whiskey }) => (
            <>
                <path d="M22 90l-2-15 14 10z" fill={paper} opacity="0.500" />
                <path d="M34 86q16-2 14 16-10-2-14-16z" fill={whiskey} stroke="#3a1a08" strokeWidth="1" />
                <path d="M4 108v9M8 110v5M12 110v5" stroke="#3a1a08" strokeWidth="1.800" strokeLinecap="round" />
                <path d="M12 124q8 5 14 0" fill="none" stroke="#3a1a08" strokeWidth="1.300" strokeLinecap="round" />
                <Eye x={24} y={103} r={2.2} />
                <path d="M34 162h15v6H34zM82 162h15v6H82z" fill="#3a1a08" opacity="0.750" />
                <path d="M109 118q8-1 6-8t-7 1" fill="none" stroke="#3a1a08" strokeWidth="2" strokeLinecap="round" />
                <path d="M38 95q28-9 60 1v40q-30 9-60 0z" fill={paper} />
                <path
                    d="M34 90q26-12 58-3"
                    fill="none"
                    stroke="#fff"
                    strokeWidth="3"
                    opacity="0.450"
                    strokeLinecap="round"
                />
            </>
        ),
    },
    /** A mallard. */
    duck: {
        outline:
            'M28 128C34 106 64 102 90 116L114 100C116 140 98 168 64 168C38 168 24 150 28 128z' +
            oval(38, 70, 21, 19) +
            'M20 74H54L62 120H24z' +
            'M22 82L7 82Q0 80 3 74L20 66z' +
            PLAQUE,
        stopper: [40, 52],
        words: onPlaque,
        details: ({ paper, ink, topColor }) => (
            <>
                <path d={`${oval(38, 70, 21, 19)}M20 74H54L57 98Q40 106 22 98z`} fill="#1f5c3d" />
                <path
                    d="M26 58q12-8 24 2"
                    fill="none"
                    stroke="#6fbf8f"
                    strokeWidth="3"
                    opacity="0.600"
                    strokeLinecap="round"
                />
                <path d="M22 97Q40 106 57 97L58 103Q40 112 23 103z" fill="#f6f2ea" />
                <path d="M23 103Q40 112 58 103Q66 130 48 158Q22 146 28 122z" fill="#6b3420" />
                <path d="M22 82L7 82Q0 80 3 74L20 66z" fill="#e3b43c" />
                <path d="M4 77l17-2" stroke="#8a6414" strokeWidth="1" />
                <Eye x={31} y={67} r={2.2} />
                <path d="M54 122Q80 108 102 124Q90 150 62 146Q52 136 54 122z" fill={paper} />
                <path d="M76 134L99 129L94 139L74 144z" fill="#24508f" stroke="#f6f2ea" strokeWidth="1.600" />
                <path d="M58 126q18-9 34-3M60 134q8-4 14-4" fill="none" stroke={ink} strokeWidth="1.200" />
                <path d="M92 117L114 100Q115 116 109 134z" fill="#1d1b1a" />
                <Plaque color={topColor} edge={paper} />
            </>
        ),
    },
    /** Its tail is spread, over pumpkins and leaves. */
    turkey: {
        outline: oval(60, 92, 54, 52) + oval(60, 126, 34, 42) + oval(24, 163, 13, 10) + oval(97, 163, 13, 10) + PLAQUE,
        stopper: [60, 41],
        words: onPlaque,
        details: ({ whiskey, paper, ink, topColor }) => (
            <>
                {[-80, -60, -40, -20, 0, 20, 40, 60, 80].map((turn) => (
                    <g key={turn} transform={`rotate(${turn} 60 100)`}>
                        <path d="M60 100L50 54Q60 40 70 54z" fill={whiskey} stroke={ink} strokeWidth="0.800" />
                        <path d="M50.500 56Q60 42 69.500 56L68 63Q60 52 52 63z" fill={paper} />
                        <path d="M52.500 65Q60 55 67.500 65L66.500 70Q60 62 53.500 70z" fill="#a5371f" />
                    </g>
                ))}
                <path d={oval(60, 130, 31, 38)} fill="#5a2f1a" />
                <path d="M34 122q-4 24 12 38 6-22-2-42zM86 122q4 24-12 38-6-22 2-42z" fill="#8a5226" />
                <path
                    d="M50 134q5 5 10 0t10 0M48 144q6 5 12 0t12 0M52 154q4 4 8 0t8 0"
                    fill="none"
                    stroke="#c98a4b"
                    strokeWidth="1.600"
                />
                <path d="M53 118q-2-26 7-34 9 8 7 34z" fill="#7d93a3" />
                <circle cx="60" cy="84" r="9" fill="#7d93a3" />
                <circle cx="56.500" cy="82" r="1.700" fill="#17120f" />
                <circle cx="63.500" cy="82" r="1.700" fill="#17120f" />
                <path d="M56 86h8l-4 7z" fill="#e3b43c" />
                <path d="M61 90q7 4 4 18-6-1-6-10z" fill="#c4271f" />
                <g fill="#d9731f" stroke="#8a3f0c" strokeWidth="0.800">
                    <path d={oval(24, 163, 13, 10)} />
                    <path d={oval(97, 163, 13, 10)} />
                    <path
                        d="M24 153v20M18 155q-3 8 0 16M30 155q3 8 0 16M97 153v20M91 155q-3 8 0 16M103 155q3 8 0 16"
                        fill="none"
                    />
                </g>
                <Plaque color={topColor} edge={paper} />
            </>
        ),
    },
    /** Landing, with its wings up. */
    eagle: {
        outline:
            oval(60, 116, 21, 38) +
            oval(58, 66, 16, 17) +
            'M47 61Q32 61 32 75Q38 71 47 74z' +
            'M44 142C10 126 0 82 3 36C16 50 34 62 48 90z' +
            'M72 90C86 62 104 50 117 36C120 82 110 126 76 142z' +
            'M48 144H72L80 172H40z' +
            PLAQUE,
        stopper: [59, 50],
        words: onPlaque,
        details: ({ paper, ink, topColor }) => (
            <>
                <path
                    d="M8 58q10 24 34 40M7 78q12 22 36 34M12 98q12 16 32 26M112 58q-10 24-34 40M113 78q-12 22-36 34M108 98q-12 16-32 26"
                    fill="none"
                    stroke={ink}
                    strokeWidth="1.500"
                />
                <path
                    d="M3 36q0 18 3 34l8-6 4 10 8-6 5 9 8-4"
                    fill="none"
                    stroke={paper}
                    strokeWidth="1.200"
                    opacity="0.600"
                />
                <path
                    d="M117 36q0 18-3 34l-8-6-4 10-8-6-5 9-8-4"
                    fill="none"
                    stroke={paper}
                    strokeWidth="1.200"
                    opacity="0.600"
                />
                <path d="M42 66q0-17 16-17t16 17q2 14 5 22l-7-3-5 7-7-6-7 6-5-7-7 3q1-10 1-22z" fill={paper} />
                <path d="M48 144h24l8 28H40z" fill={paper} />
                <path d="M54 146l-4 26M60 146v26M66 146l4 26" stroke={ink} strokeWidth="0.900" />
                <path
                    d="M50 104q5 5 10 0t10 0M48 116q6 5 12 0t12 0M50 128q5 5 10 0t10 0"
                    fill="none"
                    stroke={ink}
                    strokeWidth="1.300"
                />
                <path d="M47 61Q32 61 32 75Q38 71 47 74z" fill="#e3b43c" stroke="#9a7015" strokeWidth="0.700" />
                <path d="M46 58l9 3" stroke={ink} strokeWidth="1.800" />
                <circle cx="52" cy="63.500" r="2" fill="#17120f" />
                <path
                    d="M50 152v10M54 154v8M66 154v8M70 152v10"
                    stroke="#e3b43c"
                    strokeWidth="3"
                    strokeLinecap="round"
                />
                <Plaque color={topColor} edge={paper} />
            </>
        ),
    },
    /** A buck's head. */
    deer: {
        outline:
            'M42 78Q60 66 78 78Q80 104 72 126Q88 144 92 172H28Q32 144 48 126Q40 104 42 78z' +
            'M42 92Q20 92 12 76Q30 72 44 82z' +
            'M76 82Q90 72 108 76Q100 92 78 92z' +
            PLAQUE,
        stopper: [60, 72],
        words: onPlaque,
        behind: ({ paper }) => (
            <g fill="none" strokeLinecap="round" strokeLinejoin="round">
                {['var(--bottle-edge)', paper].map((color, index) => (
                    <path
                        key={color}
                        d="M50 76Q34 66 24 50T22 14M28 56Q16 50 8 34M23 40Q30 28 34 14M70 76Q86 66 96 50T98 14M92 56Q104 50 112 34M97 40Q90 28 86 14"
                        stroke={color}
                        strokeWidth={index ? 5 : 7}
                    />
                ))}
            </g>
        ),
        details: ({ paper, ink, topColor }) => (
            <>
                <path d="M40 88q-14-2-21-9 12-1 23 5zM80 88q14-2 21-9-12-1-23 5z" fill="#c9a387" />
                <path d="M50 126q10 12 20 0 6 22 0 46H50q-6-24 0-46z" fill="#f0e3cc" />
                <path d="M48 104q12-8 24 0l-3 20q-9 8-18 0z" fill="#e3cfae" />
                <path d="M52 113q8-6 16 0-2 8-8 8t-8-8z" fill={ink} />
                <path d="M60 121v5M54 128q6 3 12 0" fill="none" stroke={ink} strokeWidth="1.300" />
                <ellipse cx="48" cy="95" rx="3.400" ry="4" fill="#17120f" />
                <ellipse cx="72" cy="95" rx="3.400" ry="4" fill="#17120f" />
                <circle cx="47" cy="93.500" r="1" fill="#fff" />
                <circle cx="71" cy="93.500" r="1" fill="#fff" />
                <path d="M43 89q5-4 9 0M77 89q-5-4-9 0" fill="none" stroke="#f0e3cc" strokeWidth="2" />
                <Plaque color={topColor} edge={paper} />
            </>
        ),
    },
    /** Glass, as in the 1860s, with the name on its roof. */
    cabin: {
        outline: box(50, 28, 20, 48) + 'M26 70H94L110 116H10z' + box(16, 112, 88, 80),
        stopper: [60, 30],
        words: { x: 27, y: 75, width: 66, height: 36 },
        details: ({ ink, paper }) => (
            <>
                <path d={shingles} stroke={ink} strokeWidth="0.800" opacity="0.350" />
                <path d="M10 116h100" stroke={ink} strokeWidth="2.500" opacity="0.700" />
                <path
                    d="M16 126h88M16 138h88M16 150h88M16 162h88M16 174h88"
                    stroke={ink}
                    strokeWidth="1.300"
                    opacity="0.450"
                />
                <path d="M50 192v-46h20v46z" fill={paper} opacity="0.300" stroke={ink} strokeWidth="1.300" />
                <circle cx="66" cy="170" r="1.500" fill={ink} />
                <g fill={paper} fillOpacity="0.550" stroke={ink} strokeWidth="1.300">
                    <path d="M24 136h18v20H24zM78 136h18v20H78z" />
                    <path d="M33 136v20M24 146h18M87 136v20M78 146h18" />
                </g>
                <path d="M54 34v34M22 120v66" stroke="#fff" strokeWidth="3" opacity="0.300" strokeLinecap="round" />
            </>
        ),
    },
    /** A lucky cat, with one paw up and a gold coin. */
    cat: {
        outline:
            oval(58, 144, 42, 48) +
            oval(58, 80, 38, 32) +
            'M22 74L20 40L46 54z' +
            'M70 54L96 40L94 74z' +
            'M92 58Q100 46 110 56Q114 62 110 72Q110 104 92 124L78 112Q92 96 92 58z',
        stopper: [58, 50],
        words: { x: 37, y: 131, width: 42, height: 40 },
        details: ({ paper, ink, topColor }) => (
            <>
                <path d="M26 66l-1-18 15 9zM76 57l15-9-1 18z" fill="#e79a8f" />
                <path
                    d="M34 78q7-8 14 0M68 78q7-8 14 0"
                    fill="none"
                    stroke={ink}
                    strokeWidth="2.400"
                    strokeLinecap="round"
                />
                <path d="M54 87h8l-4 5z" fill="#d8655c" />
                <path
                    d="M58 92q-5 7-11 3M58 92q5 7 11 3"
                    fill="none"
                    stroke={ink}
                    strokeWidth="1.500"
                    strokeLinecap="round"
                />
                <path
                    d="M34 88l-13-3M34 93l-13 2M82 88l9-2M82 93l9 2"
                    stroke={ink}
                    strokeWidth="1.200"
                    strokeLinecap="round"
                />
                <path d="M26 104q32 17 64 0l-2 9q-30 15-60 0z" fill={topColor} />
                <circle cx="58" cy="118" r="6" fill={paper} stroke={ink} strokeWidth="1" />
                <path d="M53 118h10M58 119v4" stroke={ink} strokeWidth="1.200" />
                <path d="M97 58v7M102 57v7M106 60v6" stroke={ink} strokeWidth="1.300" strokeLinecap="round" />
                <ellipse cx="58" cy="151" rx="25" ry="28" fill={paper} stroke={ink} strokeWidth="1.300" />
                <ellipse cx="58" cy="151" rx="22" ry="25" fill="none" stroke={ink} strokeWidth="0.700" />
                <path d="M22 134q-6 14 6 20 10-2 8-14" fill="#fff" stroke={ink} strokeWidth="1.200" />
                <path d="M24 184q8-8 18 0M74 184q10-8 18 0" fill="none" stroke={ink} strokeWidth="1.300" />
            </>
        ),
    },
    /** Dressed in armor, with a helmet over the stopper. */
    samurai: {
        outline:
            oval(60, 56, 30, 28) +
            'M30 58H90L106 90H14z' +
            'M30 84H90L96 142H24z' +
            'M24 138H96L108 192H12z' +
            box(6, 94, 26, 40) +
            box(88, 94, 26, 40),
        stopper: [60, 30],
        words: { x: 35, y: 101, width: 50, height: 34 },
        behind: ({ paper }) => <path d="M54 44Q26 40 20 6Q34 26 58 32Q86 26 100 6Q94 40 66 44z" fill={paper} />,
        details: ({ whiskey, paper, ink, topColor }) => (
            <>
                <path d="M60 28v28M46 32q-8 12-8 24M74 32q8 12 8 24" fill="none" stroke={paper} strokeWidth="1.200" />
                <path d="M30 56h60l4 8H26z" fill={paper} />
                <path d="M24 71h72M20 79h80M16 87h88" stroke={topColor} strokeWidth="3" />
                <path d="M42 64h36v14q-6 13-18 13T42 78z" fill="#1b1514" />
                <path d="M47 71l9 2M73 71l-9 2" stroke="#f6f2ea" strokeWidth="2" strokeLinecap="round" />
                <path d="M46 79q14 8 28 0-3 9-14 9t-14-9z" fill={topColor} />
                <circle cx="60" cy="46" r="6" fill={paper} stroke={ink} strokeWidth="1" />
                <path
                    d="M8 102h22M8 111h22M8 120h22M8 129h22M90 102h22M90 111h22M90 120h22M90 129h22"
                    stroke={topColor}
                    strokeWidth="4"
                />
                <path d="M34 100h52v36H34z" fill={whiskey} stroke={paper} strokeWidth="1.200" />
                <path d="M24 142h72" stroke={paper} strokeWidth="5" />
                <path d="M21 154h78M18 166h84M16 178h88" stroke={topColor} strokeWidth="5" />
                <path d="M40 146l-6 46M60 146v46M80 146l6 46" stroke={ink} strokeWidth="1.300" />
                <path d="M52 142l8 6 8-6 2 14-10-6-10 6z" fill={paper} />
            </>
        ),
    },
};

/** A cork in the figure's spout. */
export function FigureStopper({ at: [x, y, turn = 0], color }: { at: Drawn['stopper']; color: string }) {
    return (
        <g transform={`rotate(${turn} ${x} ${y})`}>
            <path d={`M${x - 7} ${y + 4}l1-13h12l1 13z`} fill="#d8b98b" />
            <rect x={x - 10} y={y - 19} width="20" height="11" rx="3" fill={color} />
        </g>
    );
}
