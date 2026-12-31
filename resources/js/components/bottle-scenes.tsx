import type { ReactNode } from 'react';

import type { BottleLook, Scene } from '@/lib/bottles/look';

type Colors = Pick<BottleLook, 'paper' | 'ink'>;

/** At a gallop, about 47 by 26. */
export function RunningHorse({ color, rider = true }: { color: string; rider?: boolean }) {
    return (
        <g fill={color} stroke={color}>
            <path
                d="M19 15Q12 9 5 13M21 19l-7 4-7 6M23 20l-5 7-7 4M39 19l8 3 7-3M37 20l7 6 7 1M28 11l5 4-3 4M35 6l7 3"
                strokeWidth="2.600"
                fill="none"
                strokeLinecap="round"
            />
            {rider && <path d="M27 11l8-6" strokeWidth="5" strokeLinecap="round" />}
            <path
                d="M17 16q3-6 12-5 8 1 12-2 4-5 8-6l2 3 6 5-2 3-6-2q-3 3-5 8-3 4-10 3-7 1-12 0-5-2-5-7z"
                stroke="none"
            />
            {rider && <circle cx="38.500" cy="2.500" r="2.900" stroke="none" />}
        </g>
    );
}

/** A star with five points, or a nine-pointed one that skips over more of them. */
function star(x: number, y: number, r: number, points = 5, step = 2) {
    const at = (index: number) => {
        const angle = (index * step * 2 * Math.PI) / points - Math.PI / 2;

        return `${(x + r * Math.cos(angle)).toFixed(2)} ${(y + r * Math.sin(angle)).toFixed(2)}`;
    };

    return `M${Array.from({ length: points }, (_, index) => at(index)).join('L')}z`;
}

const Pine = ({ x, y, size, color }: { x: number; y: number; size: number; color: string }) => (
    <path d="M0-20L6-11H3L9-3H2V0H-2V-3H-9L-3-11H-6z" transform={`translate(${x} ${y}) scale(${size})`} fill={color} />
);

const Rose = ({ x }: { x: number }) => (
    <>
        <path d={`M${x - 5} 39q5-5 10 0z`} fill="#2f6a43" />
        <circle cx={x} cy="36" r="3.300" fill="#b3202a" />
        <path d={`M${x - 1.5} 36q1.500-2.500 3 0`} fill="none" stroke="#f3a9a9" strokeWidth="0.800" />
    </>
);

const Holly = ({ x, turn }: { x: number; turn: number }) => (
    <g transform={`translate(${x} 20) rotate(${turn})`}>
        <path
            d="M0 0q4-8 9-6 1-5 7-4 1-4 8-3-2 6-7 7 0 5-6 6-2 4-11 0z"
            fill="#2f6a43"
            stroke="#1b4029"
            strokeWidth="0.700"
        />
        <path d="M2-1L20-10" stroke="#1b4029" strokeWidth="0.800" />
    </g>
);

const snow = [
    [8, 6], [20, 14], [33, 5], [47, 11], [60, 4], [73, 13], [84, 6], [14, 23], [68, 22],
] as const; // prettier-ignore

const Snow = () => (
    <g fill="#fff">
        {snow.map(([x, y]) => (
            <circle key={x} cx={x} cy={y} r="1.200" />
        ))}
    </g>
);

const Burst = ({ x, y, r, color }: { x: number; y: number; r: number; color: string }) => (
    <g stroke={color} strokeWidth="1.400" strokeLinecap="round">
        {Array.from({ length: 12 }, (_, index) => (
            <path key={index} d={`M0 ${-r * 0.35}V${-r}`} transform={`translate(${x} ${y}) rotate(${index * 30})`} />
        ))}
    </g>
);

/** These reach every edge, so they can lose some of it. The others have to be seen whole. */
export const edgeToEdge: ReadonlySet<Scene> = new Set<Scene>([
    'race',
    'racehorse',
    'galloping',
    'winter',
    'berries',
    'cornfield',
    'stripes',
    'walker',
    'frost',
    'flag',
    'mountains',
    'checkers',
    'camo',
    'golf',
]);

/** Each fills 90 by 40. They're our own, in the spirit of the real label. */
export const scenes: Record<Scene, (colors: Colors) => ReactNode> = {
    /** Three horses, the twin spires and a row of roses. */
    race: () => (
        <>
            <path d="M0 0h90v40H0z" fill="#dce8f4" />
            <path d="M8 20h74v7H8zM22 20l4-17 4 17zM60 20l4-17 4 17z" fill="#8ea9cc" />
            <path d="M0 26h90v14H0z" fill="#c8a067" />
            {(
                [
                    [-6, 12, '#7f9bc4'],
                    [38, 12, '#a5302c'],
                    [14, 15, '#1f3f77'],
                ] as const
            ).map(([x, y, color]) => (
                <g key={x} transform={`translate(${x} ${y}) scale(0.780)`}>
                    <RunningHorse color={color} />
                </g>
            ))}
            {[5, 15, 25, 35, 45, 55, 65, 75, 85].map((x) => (
                <Rose key={x} x={x} />
            ))}
        </>
    ),
    /** One horse, ahead of the rest. */
    racehorse: ({ ink }) => (
        <>
            <path d="M0 0h90v40H0z" fill="#e6efe0" />
            <path d="M0 14q12-9 24-2t26-3 20 2 20-1v20H0z" fill="#a9c4a0" />
            <path d="M0 29h90v11H0z" fill="#4f8a54" />
            <path d="M0 24h90M8 24v8M28 24v8M48 24v8M68 24v8M86 24v8" stroke="#fff" strokeWidth="1.500" />
            <g transform="translate(9 3) scale(1.150)">
                <RunningHorse color={ink} />
            </g>
        </>
    ),
    /** A horse among clouds, for its lunar year. */
    galloping: ({ paper, ink }) => (
        <>
            <path d="M0 0h90v40H0z" fill={paper} />
            <circle cx="66" cy="13" r="10" fill={ink} opacity="0.350" />
            <g transform="translate(9 3) scale(1.150)">
                <RunningHorse color={ink} rider={false} />
            </g>
            <path
                d="M0 36q6-7 12-1 7-7 13 0 6-6 12 0M52 36q6-7 12-1 7-7 13 0 6-6 13 0M4 9q5-5 9 0 5-4 9 0"
                fill="none"
                stroke={ink}
                strokeWidth="1.500"
                strokeLinecap="round"
            />
        </>
    ),
    /** A stone warehouse in the snow. */
    winter: () => (
        <>
            <path d="M0 0h90v40H0z" fill="#8fb0c9" />
            <Snow />
            <path d="M0 26q24-9 46-3t44-4v21H0z" fill="#d9e6ee" />
            <path d="M30 20h34v14H30z" fill="#a9967e" />
            <path d="M26 21l8-10h26l8 10z" fill="#fff" />
            <path d="M35 24h5v5h-5zM54 24h5v5h-5z" fill="#f2c14e" />
            <path d="M44 24h6v10h-6z" fill="#5a3a28" />
            <Pine x={14} y={34} size={1.05} color="#2f5a45" />
            <Pine x={78} y={35} size={1.2} color="#2f5a45" />
            <Pine x={4} y={36} size={0.7} color="#3f6f57" />
            <path d="M0 34q30-4 90 0v6H0z" fill="#fff" />
        </>
    ),
    holly: () => (
        <>
            <Holly x={47} turn={0} />
            <Holly x={43} turn={-138} />
            <Holly x={45} turn={48} />
            <g fill="#c4271f" stroke="#7a1512" strokeWidth="0.600">
                <circle cx="42" cy="19" r="4" />
                <circle cx="49" cy="20" r="4" />
                <circle cx="45" cy="25.500" r="4" />
            </g>
        </>
    ),
    /** Stripes of winter berries and stars. */
    berries: ({ ink }) => (
        <>
            <path d="M0 0h90v40H0z" fill="#b9c4a8" />
            <path d="M7 0v40M27 0v40M47 0v40M67 0v40M87 0v40" stroke="#cdd6bf" strokeWidth="7" />
            {[17, 57].map((x) => (
                <g key={x}>
                    <path d={`M${x} 0q6 10 0 20t0 20`} fill="none" stroke="#3f6a45" strokeWidth="1.500" />
                    {[4, 13, 22, 31].map((y) => (
                        <g key={y} fill="#b3202a">
                            <circle cx={x - 3} cy={y} r="2.300" />
                            <circle cx={x + 6} cy={y + 4} r="2.300" />
                        </g>
                    ))}
                </g>
            ))}
            <path d={[8, 22, 35].map((y) => star(37, y, 4) + star(77, y, 4)).join('')} fill={ink} />
        </>
    ),
    /** The infield, seen from above. */
    baseball: ({ ink }) => (
        <>
            <path d="M45 1L84 38Q45 54 6 38z" fill="none" stroke={ink} strokeWidth="1.500" />
            <path d="M45 9L62 24L45 39L28 24z" fill="none" stroke={ink} strokeWidth="1.500" />
            <path
                d="M45 5.500l3.500 3.500-3.500 3.500-3.500-3.500zM62 20.500l3.500 3.500-3.500 3.500-3.500-3.500zM28 20.500l3.500 3.500-3.500 3.500-3.500-3.500z"
                fill={ink}
            />
            <circle cx="45" cy="25" r="7" fill="#fff" stroke={ink} strokeWidth="1" />
            <path
                d="M40.500 20q3.500 5 0 10M49.500 20q-3.500 5 0 10"
                fill="none"
                stroke="#c4271f"
                strokeWidth="1.200"
            />
        </>
    ),
    /** A ballpark in the corn. */
    cornfield: () => (
        <>
            <path d="M0 0h90v40H0z" fill="#f0c987" />
            <circle cx="45" cy="17" r="10" fill="#e8864a" />
            <path d="M0 17h90v9H0z" fill="#5f8a3f" />
            <path
                d={Array.from(
                    { length: 16 },
                    (_, index) => `M${index * 6} 24V11M${index * 6} 18l-3-4M${index * 6} 20l3-5`,
                ).join('')}
                stroke="#3f6a2a"
                strokeWidth="1.500"
            />
            <path d="M0 24h90v16H0z" fill="#7cab55" />
            <path d="M45 24L72 40H18z" fill="#c79a62" />
            <path d="M45 29L58 38H32z" fill="#7cab55" />
            <circle cx="45" cy="35" r="2" fill="#fff" />
        </>
    ),
    /** Speed stripes. */
    stripes: ({ paper, ink }) => (
        <>
            <path d="M0 0h90v40H0z" fill={ink} />
            <path d="M-6 40L30 0h9L3 40zM10 40L46 0h16L26 40zM36 40L72 0h5L41 40zM50 40L86 0h12L62 40z" fill={paper} />
        </>
    ),
    /** Someone in a green tracksuit, walking on. */
    walker: () => (
        <>
            <path d="M0 0h90v40H0z" fill="#d8477b" />
            <g fill="none" stroke="#f6f2ea" strokeWidth="2">
                <circle cx="14" cy="20" r="7" />
                <path d="M69 26l7-13 7 13z" />
            </g>
            <circle cx="46" cy="6" r="4.300" fill="#2a1c17" />
            <path d="M42 12h8l1 13h-9z" fill="#137a5b" stroke="#137a5b" strokeWidth="2" strokeLinejoin="round" />
            <path
                d="M44 25l-7 12M48 25l7 11M43 13l-7 9M50 13l7 7"
                stroke="#137a5b"
                strokeWidth="4"
                strokeLinecap="round"
            />
            <path d="M34 38h5M54 37h5" stroke="#fff" strokeWidth="3" strokeLinecap="round" />
            <path d="M46 12v13" stroke="#fff" strokeWidth="1" />
        </>
    ),
    /** Ice that has cracked. */
    frost: ({ ink }) => (
        <>
            <path d="M0 0h90v40H0z" fill="#c5dcea" />
            <path
                d="M0 0l22 14L14 40H0zM40 0l10 18-20 22H14l8-26zM90 0L70 16l8 24h12zM50 18l20-2 8 24H30z"
                fill="#e6f1f7"
            />
            <path
                d="M0 0l22 14L14 40M40 0l10 18-20 22M22 14l28 4 20-2L90 0M70 16l8 24"
                fill="none"
                stroke={ink}
                strokeWidth="1"
            />
            <path
                d="M45 6v28M33 13l24 14M57 13L33 27M41 9l4 4 4-4M41 31l4-4 4 4"
                stroke={ink}
                strokeWidth="1.800"
                fill="none"
            />
        </>
    ),
    /** For the 250th birthday of the United States. */
    flag: () => (
        <>
            <path d="M0 0h90v40H0z" fill="#f6f2ea" />
            <path d="M0 3h90M0 14.300h90M0 25.600h90M0 37h90" stroke="#a92022" strokeWidth="5.700" />
            <path d="M0 0h40v23H0z" fill="#1f3063" />
            <path d={[6, 17].flatMap((y) => [6, 15.3, 24.6, 34].map((x) => star(x, y, 3.6))).join('')} fill="#fff" />
        </>
    ),
    pumpkin: () => (
        <>
            <circle cx="70" cy="11" r="8" fill="#f2e6b8" />
            <path d="M12 12q4-6 8-1 4-5 8 1-4-1-6 2-2-3-4 0-2-3-6-2z" fill="#6b5a86" />
            <g fill="#e0701c" stroke="#8a3f0c">
                <ellipse cx="34" cy="25" rx="11" ry="13" />
                <ellipse cx="56" cy="25" rx="11" ry="13" />
                <ellipse cx="45" cy="25" rx="12" ry="14" />
            </g>
            <path d="M44 12q-1-6 4-8l2 2q-3 2-2 6z" fill="#4f7a3a" />
            <path d="M33 23l5-6 4 6zM48 23l4-6 5 6zM32 28l5 2 3-2 4 3 4-3 4 2 6-2q-4 9-13 9t-13-9z" fill="#2a1208" />
        </>
    ),
    fireworks: ({ ink }) => (
        <>
            <Burst x={22} y={18} r={14} color={ink} />
            <Burst x={68} y={15} r={12} color="#f08a3c" />
            <Burst x={45} y={25} r={12} color="#ef6fa0" />
        </>
    ),
    mountains: ({ ink }) => (
        <>
            <path d="M0 0h90v40H0z" fill="#cfe0ea" />
            <circle cx="72" cy="9" r="5" fill="#f4d27a" />
            <path d="M-4 34L22 7l15 16L52 9l18 17 8-7 18 15z" fill="#7b93a8" />
            <path d="M22 7l-8 8 5-1 3 4 4-4 4 2zM52 9l-7 7 4 0 3 3 4-3 4 1z" fill="#fff" />
            <path d="M0 32q24-7 46-1t44-2v11H0z" fill="#58805a" />
            {[6, 15, 74, 84].map((x) => (
                <Pine key={x} x={x} y={38} size={0.7} color={ink} />
            ))}
        </>
    ),
    /** A star with nine points. */
    nine: ({ ink }) => (
        <>
            <circle cx="45" cy="20" r="18.500" fill="none" stroke={ink} strokeWidth="1.300" />
            <path d={star(45, 20, 18, 9, 2)} fill="none" stroke={ink} strokeWidth="1.300" />
            <path d={star(45, 20, 18, 9, 4)} fill="none" stroke={ink} strokeWidth="0.900" />
        </>
    ),
    /** The flag at the end of a race. */
    checkers: ({ paper, ink }) => (
        <>
            <path d="M0 0h90v40H0z" fill={paper} />
            <path
                d={[0, 1, 2, 3]
                    .flatMap((row) =>
                        [0, 1, 2, 3, 4].map((column) => `M${column * 20 + (row % 2) * 10 - 5} ${row * 10}h10v10h-10z`),
                    )
                    .join('')}
                fill={ink}
            />
        </>
    ),
    camo: () => (
        <>
            <path d="M0 0h90v40H0z" fill="#7a7a4c" />
            <path
                d="M4 6q10-8 20 0t16 2-6 10-18 2-12-14zM52 2q14-4 20 4t18 0v14q-12 4-20-2t-18-16zM20 28q12-6 22 0t14 8H16z"
                fill="#4a5230"
            />
            <path d="M36 14q10-6 14 4t-8 8-6-12zM70 26q10-6 18 2v12H66zM0 24q8 2 8 9t-8 7z" fill="#a78a5e" />
            <path
                d="M12 40q2-18 12-26M62 40q-2-20-14-30M20 24l8-3M54 18l6-6"
                fill="none"
                stroke="#33291c"
                strokeWidth="2"
            />
        </>
    ),
    golf: ({ ink }) => (
        <>
            <path d="M0 0h90v40H0z" fill="#cfe3ee" />
            <path d="M0 24q20-9 44-3t46-4v23H0z" fill="#7fb069" />
            <ellipse cx="50" cy="32" rx="30" ry="6" fill="#a4cf86" />
            <path d="M58 32V4" stroke={ink} strokeWidth="1.600" />
            <path d="M58 4l-17 5 17 6z" fill="#c4271f" />
            <ellipse cx="58" cy="32" rx="3.500" ry="1.200" fill="#23422d" />
            <circle cx="38" cy="31" r="2.600" fill="#fff" stroke={ink} strokeWidth="0.500" />
        </>
    ),
    /** Two swords behind a shield. */
    shield: ({ paper, ink }) => (
        <>
            <path d="M22 5l46 32M68 5L22 37" stroke={ink} strokeWidth="2.200" />
            <path d="M26 13l8-8M64 13l-8-8" stroke={ink} strokeWidth="2" />
            <path d="M31 5q14 4 28 0v15q0 13-14 19-14-6-14-19z" fill={paper} stroke={ink} strokeWidth="1.800" />
            <path d="M36 12l5 5 4-8 4 8 5-5-2 13H38z" fill={ink} />
        </>
    ),
    dragon: ({ ink }) => (
        <>
            <path
                d="M12 34q14 5 24-4 5-5 12-3 12 3 16-6 2-5-2-9l6 1 4-5 3 5 9 4-3 4-8 0q3 12-7 18-10 5-22 1-14-3-32-6z"
                fill={ink}
            />
            <path
                d="M44 28Q36 10 14 5q5 5 4 10 7-1 8 5 6-1 8 6zM52 28Q50 12 40 3q14 3 20 17z"
                fill={ink}
                opacity="0.750"
            />
            <path d="M83 17q7 1 7 7-4-2-7-3z" fill="#e8762a" />
            <circle cx="74" cy="11.500" r="1" fill="#fff" />
        </>
    ),
    raven: ({ ink }) => (
        <>
            <circle cx="60" cy="16" r="12" fill={ink} opacity="0.300" />
            <path d="M6 34q14-16 32-19 4-8 12-7 5 0 6 4l9 3-9 2q-3 14-18 17-8 2-12-1-9 4-20 1z" fill={ink} />
            <path d="M34 32l-3 7M40 32l1 7" stroke={ink} strokeWidth="1.500" />
        </>
    ),
    /** A pirate's flag. */
    skull: ({ ink }) => (
        <>
            <path d="M22 8l46 26M68 8L22 34" stroke={ink} strokeWidth="4" strokeLinecap="round" />
            <path
                d="M45 3q14 0 14 13 0 7-5 10v7H36v-7q-5-3-5-10Q31 3 45 3z"
                fill={ink}
                stroke="#1b1c1b"
                strokeWidth="1.300"
            />
            <path
                d="M36 14h7v6q-7 1-7-6zM54 14h-7v6q7 1 7-6zM45 21l2 4h-4zM41 28v5M45 28v5M49 28v5"
                fill="#1b1c1b"
                stroke="#1b1c1b"
            />
        </>
    ),
    sheep: ({ ink }) => (
        <>
            <path d="M32 28v10M39 29v9M54 29v9M61 28v10" stroke={ink} strokeWidth="3" />
            <path
                d="M28 24q-6-3-3-9 2-5 8-4 3-6 10-4 6-4 11 1 8-2 9 5 6 3 2 10-2 7-9 5-6 5-12 1-8 4-16-5z"
                fill="#2a2726"
                stroke={ink}
                strokeWidth="1.300"
            />
            <path d="M62 8q8-3 12 3l3 8q-6 5-12 0z" fill={ink} />
            <path d="M63 9l-6-1 5 5z" fill={ink} />
            <circle cx="71" cy="13" r="1.200" fill="#2a2726" />
        </>
    ),
    bubbles: ({ ink }) => (
        <g fill="none" stroke={ink} strokeWidth="1.500">
            {(
                [
                    [16, 28, 8],
                    [34, 18, 6],
                    [48, 29, 9],
                    [66, 16, 8],
                    [77, 31, 6],
                    [24, 9, 4],
                    [50, 8, 4],
                ] as const
            ).map(([x, y, r]) => (
                <g key={x}>
                    <circle cx={x} cy={y} r={r} />
                    <path d={`M${x - r * 0.5} ${y - r * 0.2}q${r * 0.1} ${-r * 0.4} ${r * 0.5} ${-r * 0.4}`} />
                </g>
            ))}
        </g>
    ),
    vapor: ({ ink }) => (
        <g fill="none" stroke={ink} strokeWidth="2.600" strokeLinecap="round">
            <path d="M14 38q-9-9 0-18t0-18M34 38q-9-9 0-18t0-18M56 38q9-9 0-18t0-18M76 38q9-9 0-18t0-18M45 32q-6-6 0-12t0-12" />
        </g>
    ),
    tornado: ({ ink }) => (
        <>
            <path d="M4 32h30v8H4zM2 32l8-7h18l8 7z" fill={ink} />
            <path d="M31 21l8-5 2 4-8 4zM24 14l6-6 3 3-6 5z" fill={ink} />
            <path
                d="M42 5q22-6 42 0M46 11q17 5 34 0M50 17q13 5 27 0M55 23q9 4 19 0M59 29q6 3 12 0M63 35q3 2 6 0"
                fill="none"
                stroke={ink}
                strokeWidth="3"
                strokeLinecap="round"
            />
        </>
    ),
    grain: ({ ink }) => (
        <>
            {[25, 45, 65].map((x) => (
                <g key={x}>
                    <path d={`M${x} 40V10`} stroke={ink} strokeWidth="1.300" />
                    {[8, 14, 20, 26].map((y) => (
                        <path key={y} d={`M${x} ${y + 5}q-8-1-7-8 6 1 7 8 1-7 7-8 1 7-7 8z`} fill={ink} />
                    ))}
                </g>
            ))}
        </>
    ),
    /** From an oak. */
    leaf: ({ ink, paper }) => (
        <g transform="rotate(62 45 20)">
            <path
                d="M45-6q7 2 6 8 7-1 7 5t-6 6q8 0 8 6t-8 6q5 2 3 7t-10 4v8h-1v-8q-8 1-9-4t3-7q-8 0-8-6t8-6q-6 0-6-6t7-5q-1-6 6-8z"
                fill={ink}
            />
            <path d="M45 0v34M45 12l6-5M45 12l-6-5M45 23l8-4M45 23l-8-4" stroke={paper} strokeWidth="1" />
        </g>
    ),
    /** The rings of a cut log. */
    log: ({ ink }) => (
        <g fill="none" stroke={ink} strokeWidth="1.400">
            <path d="M30 4h44q9 6 9 16t-9 16H30" />
            <ellipse cx="30" cy="20" rx="13" ry="16" />
            <ellipse cx="30" cy="20" rx="8.500" ry="11" />
            <ellipse cx="30" cy="20" rx="4" ry="5.500" />
            <path d="M50 11h22M54 20h26M49 29h20" />
        </g>
    ),
    /** Mash in a wooden tub. */
    tub: ({ ink }) => (
        <>
            <path d="M20 16h50l-5 22H25z" fill="none" stroke={ink} strokeWidth="1.600" />
            <path d="M33 16l2 22M45 16v22M57 16l-2 22M21 22h48M24 33h42" stroke={ink} strokeWidth="1.300" />
            <path d="M20 16q6-9 12-3 5-8 12-1 6-7 12 1 8-6 14 3z" fill={ink} />
        </>
    ),
    /** An old man and his cigar. */
    portrait: ({ ink }) => (
        <>
            <circle cx="45" cy="20" r="19" fill={ink} opacity="0.200" />
            <path d="M24 40q2-10 14-12v-5q-6-5-5-13Q35 1 45 1q11 0 12 9l3 6-3 1q1 7-5 8l-2 3q14 2 16 12z" fill={ink} />
            <path d="M57 20l11-1v2.500l-11 1z" fill="#7a4a22" />
            <circle cx="69" cy="20" r="1.600" fill="#e0531f" />
            <path d="M70 16q4-4 0-7t2-6" fill="none" stroke={ink} strokeWidth="1.200" />
        </>
    ),
    hare: ({ ink }) => (
        <>
            <path d="M40 18Q31 6 34 0q8 4 9 16zM50 18Q59 6 56 0q-8 4-9 16z" fill={ink} />
            <path d="M45 14q13 0 13 12 0 11-13 13-13-2-13-13 0-12 13-12z" fill={ink} />
            <path
                d="M45 28v5M41 35q4 1 4-2 0 3 4 2M30 28l-9-2M30 32l-9 2M60 28l9-2M60 32l9 2"
                stroke="#6f2b0f"
                strokeWidth="1.300"
                fill="none"
            />
            <circle cx="39.500" cy="23" r="1.800" fill="#6f2b0f" />
            <circle cx="50.500" cy="23" r="1.800" fill="#6f2b0f" />
        </>
    ),
    /** The dab of paint a merchant put on the cask. */
    spot: ({ ink }) => (
        <>
            <circle cx="45" cy="20" r="16" fill="#d4a63a" stroke={ink} strokeWidth="1.300" />
            <path
                d="M36 14q4-6 11-6"
                fill="none"
                stroke="#fff"
                strokeWidth="2.500"
                strokeLinecap="round"
                opacity="0.700"
            />
        </>
    ),
    rose: ({ ink }) => (
        <>
            <path
                d="M45 26v14M45 35q-12 3-16-6 11-3 16 6zM45 36q12 2 16-7-11-2-16 7z"
                fill="#2f6a43"
                stroke="#2f6a43"
                strokeWidth="1.500"
            />
            <path d="M31 13q0-9 14-12 14 3 14 12 0 14-14 15-14-1-14-15z" fill={ink} />
            <path
                d="M37 11q8-8 15 0-1 8-8 8-6-1-4-6 4-4 7 0M33 16q2 9 12 10M57 16q-2 9-12 10"
                fill="none"
                stroke="#f3cfc9"
                strokeWidth="1.300"
            />
        </>
    ),
    /** A slice, with a cherry. */
    cake: ({ ink }) => (
        <>
            <path d="M22 18l40-8q8 4 8 10v16H22z" fill="#f6dfae" stroke={ink} strokeWidth="1.300" />
            <path d="M22 18l40-8q8 4 8 10v2H22zM22 27h48v3H22z" fill={ink} />
            <circle cx="52" cy="8" r="4.500" fill="#d3222a" />
            <path d="M52 4q1-3 5-4" fill="none" stroke={ink} strokeWidth="1.200" />
        </>
    ),
    /** Knitted into a sweater. */
    snowflakes: ({ ink }) => (
        <>
            <path
                d="M0 3l5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4M0 37l5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4 5-4 5 4"
                fill="none"
                stroke={ink}
                strokeWidth="2"
            />
            {[17, 45, 73].map((x) => (
                <path
                    key={x}
                    d={`M${x} 11v18M${x - 8} 15.500l16 9M${x + 8} 15.500l-16 9M${x - 3} 12l3 3 3-3M${x - 3} 28l3-3 3 3`}
                    fill="none"
                    stroke={ink}
                    strokeWidth="1.700"
                />
            ))}
        </>
    ),
    /** A turkey's, fanned out. */
    feathers: ({ ink, paper }) => (
        <>
            {[-72, -48, -24, 0, 24, 48, 72].map((turn) => (
                <g key={turn} transform={`rotate(${turn} 45 39)`}>
                    <path d="M45 39L38 10q7-12 14 0z" fill={ink} />
                    <path d="M40 13q5-8 10 0l-1 4q-4-6-8 0z" fill={paper} />
                </g>
            ))}
        </>
    ),
    shop: ({ ink }) => (
        <>
            <path d="M20 14h50v25H20z" fill="none" stroke={ink} strokeWidth="1.600" />
            <path d="M16 14l5-10h48l5 10zM40 22h10v17H40zM24 20h12v11H24zM54 20h12v11H54z" fill={ink} />
        </>
    ),
    /** On a birthday cake. */
    candles: ({ ink }) => (
        <>
            <path d="M18 26h54v14H18z" fill={ink} opacity="0.300" />
            <path d="M18 27q5 6 9 0t9 0 9 0 9 0 9 0 9 0" fill="none" stroke={ink} strokeWidth="2" />
            <path d="M27 26V13M36 26V11M45 26V10M54 26V11M63 26V13" stroke={ink} strokeWidth="3" />
            {[27, 36, 45, 54, 63].map((x, index) => (
                <path key={x} d={`M${x} ${[10, 8, 7, 8, 10][index]}q-3-3 0-7 3 4 0 7z`} fill="#f2b33d" />
            ))}
        </>
    ),
};
