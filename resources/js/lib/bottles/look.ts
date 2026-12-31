/** A drawn bottle is put together from these. What each one looks like: `components/drawn-bottle.tsx`. */
export type Shape =
    | 'tall'
    | 'round'
    | 'squat'
    | 'flask'
    | 'slim'
    | 'square'
    | 'decanter'
    | 'cylinder'
    | 'long'
    | 'pot-still'
    | 'dumpy'
    | 'apothecary'
    | 'faceted'
    | 'column'
    | 'tapered'
    | 'pin';

export type Top = 'cap' | 'cork' | 'foil' | 'wax' | 'dip' | 'horse' | 'caribou' | 'ribbon' | 'ball' | 'hog' | 'eagle';

export type Label = 'band' | 'torn' | 'panel' | 'arch' | 'oval' | 'printed' | 'strip' | 'full' | 'slanted';

/** A bottle made to look like something else. It takes the place of the glass, the top and the label. */
export type Figure = 'trout' | 'pig' | 'duck' | 'turkey' | 'eagle' | 'deer' | 'cabin' | 'cat' | 'samurai';

/** A picture on the label, above the words. */
export type Scene =
    | 'race'
    | 'racehorse'
    | 'galloping'
    | 'winter'
    | 'holly'
    | 'berries'
    | 'baseball'
    | 'cornfield'
    | 'stripes'
    | 'walker'
    | 'frost'
    | 'flag'
    | 'pumpkin'
    | 'fireworks'
    | 'mountains'
    | 'nine'
    | 'checkers'
    | 'camo'
    | 'golf'
    | 'shield'
    | 'dragon'
    | 'raven'
    | 'skull'
    | 'sheep'
    | 'bubbles'
    | 'vapor'
    | 'tornado'
    | 'grain'
    | 'leaf'
    | 'log'
    | 'tub'
    | 'portrait'
    | 'hare'
    | 'spot'
    | 'rose'
    | 'cake'
    | 'snowflakes'
    | 'feathers'
    | 'shop'
    | 'candles';

export interface BottleLook {
    shape: Shape;
    top: Top;
    topColor: string;
    label: Label;
    /** The label's paper. A printed label has none, so there it's only the ribbon or stripe. */
    paper: string;
    ink: string;
    whiskey: string;
    /** Its colors are then the whiskey for the body, the paper for what stands out on it, and the top's for the stopper. */
    figure?: Figure;
    scene?: Scene;
}

export const amber = '#b4601f';

/** In the order of the bottle, from its shape to the whiskey in it. */
export const look = (
    shape: Shape,
    top: Top,
    topColor: string,
    label: Label,
    paper: string,
    ink: string,
    whiskey = amber,
): BottleLook => ({ shape, top, topColor, label, paper, ink, whiskey });

/** The colors most labels share. A brand's own are written out where they're used. */
export const black = '#191716';
export const white = '#f6f2ea';
export const cream = '#efe2c4';
export const tan = '#d9bd8b';
export const gold = '#b8923f';
export const silver = '#b9bbbd';
export const wood = '#c79f6d';
export const brown = '#4a2c1a';
export const red = '#a92022';
export const wine = '#6d1a2b';
export const orange = '#cf5a1f';
export const green = '#1f5c3d';
export const blue = '#1f3f77';
export const navy = '#16233f';
export const teal = '#2d7f83';
export const purple = '#4d2a6d';
export const gray = '#6b6b6a';
export const yellow = '#e3b43c';
export const dark = '#6f2b0f';
export const pale = '#d99a34';
/** Through green glass, whatever the whiskey's own color. */
export const greenGlass = '#23422d';

/** By brand: how its bottles usually look, then what differs on the ones that don't, by the whiskey's full name. */
export type Looks = Record<string, [usual: BottleLook, others?: Record<string, Partial<BottleLook>>]>;
